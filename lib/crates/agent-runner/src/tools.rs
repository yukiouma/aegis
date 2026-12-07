//! The tool specification, and its conversion into a provider tool.
//!
//! The tool's trait requires a compile-time constant name, so a
//! generic wrapper cannot implement it. This crate therefore exposes
//! its **own** neutral tool shape — [`ToolSpec`] — and converts it to
//! the provider's dynamic tool internally, so no caller outside the
//! crate ever names a provider type.
//!
//! A tool specification carries the name and the description the
//! model sees, the JSON schema of its arguments, and an async handler
//! that takes the model's JSON arguments and returns the tool's JSON
//! result. A tool failure is a **message** the model can act on, not
//! a transport error's debug form — the full detail stays in the log.
//!
//! The conversion is where the specification is checked against the
//! framework's own rules: a tool whose name the framework rejects is
//! **not** registered, and the rejection is reported rather than
//! swallowed.
//!
//! The framework's *default* error mapping would replace a tool's
//! failure with a kind-level placeholder ("the tool failed"). The
//! conversion does not go through it: the message the model reads is
//! the short one the tool wrote, and the detail underneath it stays in
//! the log.

use std::future::Future;
use std::sync::Arc;

use futures::future::BoxFuture;
use rig::message::ToolName;
use rig::tool::{DynamicTool, ToolExecutionError, ToolOutput};

/// A tool's body: the model's JSON arguments in, the tool's JSON result
/// out — or the failure the model is told about.
pub type ToolHandler = Arc<
    dyn Fn(serde_json::Value) -> BoxFuture<'static, Result<serde_json::Value, ToolFailure>>
        + Send
        + Sync,
>;

/// A tool, in the crate's own neutral shape.
///
/// The name and the description are **model-facing**: the model reads
/// them to decide whether to call the tool. The parameters are the JSON
/// schema of the tool's arguments. The handler is the tool's body.
#[derive(Clone)]
pub struct ToolSpec {
    /// The name the model calls the tool by. It must be one the
    /// framework accepts.
    pub name: String,
    /// The description the model reads to decide whether to call the
    /// tool.
    pub description: String,
    /// The JSON schema of the tool's arguments.
    pub parameters: serde_json::Value,
    /// The tool's body.
    pub handler: ToolHandler,
}

/// A tool's failure, in the form the model sees it.
///
/// It is an ordinary [`std::error::Error`], so the framework can turn
/// it into model-visible feedback — and it is a **message**, so the
/// text the model reads is the short one the tool wrote, not the
/// debug form of whatever went wrong underneath.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct ToolFailure {
    /// The message the model reads.
    pub message: String,
}

impl ToolFailure {
    /// A failure with the message the model is told.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

/// Why a tool specification was not registered.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ToolError {
    /// The framework rejected the tool's name, so the tool was not
    /// registered.
    #[error("the framework rejected the tool's name ({name:?}): {reason}")]
    InvalidName {
        /// The name the framework rejected.
        name: String,
        /// Why the framework rejected it.
        reason: String,
    },
}

impl ToolSpec {
    /// A tool the model calls by `name`, with the `description` it reads
    /// and the JSON schema of its `parameters`.
    ///
    /// The `handler` takes the model's JSON arguments and answers with the
    /// tool's JSON result, or with the [`ToolFailure`] the model is told
    /// about.
    pub fn new<F, Fut>(
        name: impl Into<String>,
        description: impl Into<String>,
        parameters: serde_json::Value,
        handler: F,
    ) -> Self
    where
        F: Fn(serde_json::Value) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<serde_json::Value, ToolFailure>> + Send + 'static,
    {
        let handler: ToolHandler = Arc::new(move |arguments| Box::pin(handler(arguments)));
        Self {
            name: name.into(),
            description: description.into(),
            parameters,
            handler,
        }
    }

    /// The provider's tool for this specification.
    ///
    /// The name must be one the framework accepts; a name it rejects is
    /// reported rather than registered.
    // Crate-internal on purpose: this is the crate's edge onto the
    // framework, and a caller outside the crate never names a provider
    // type. The runner inside this crate is its caller.
    #[allow(dead_code)]
    pub(crate) fn into_dynamic_tool(self) -> Result<DynamicTool, ToolError> {
        let Self {
            name,
            description,
            parameters,
            handler,
        } = self;
        let tool_name = ToolName::new(name.clone()).map_err(|error| ToolError::InvalidName {
            name,
            reason: error.to_string(),
        })?;
        Ok(DynamicTool::new(
            tool_name,
            description,
            parameters,
            move |arguments| {
                let handler = Arc::clone(&handler);
                Box::pin(async move {
                    match handler(arguments).await {
                        Ok(result) => Ok(ToolOutput::json(result)),
                        Err(failure) => {
                            // The failure is built by hand rather than
                            // through the framework's default mapping,
                            // which would redact the message to a
                            // kind-level placeholder. This way the model
                            // reads the tool's own words, and the
                            // failure itself stays the source.
                            Err(ToolExecutionError::other(failure.message.clone())
                                .with_source(failure))
                        }
                    }
                })
            },
        ))
    }
}

impl std::fmt::Debug for ToolSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToolSpec")
            .field("name", &self.name)
            .field("description", &self.description)
            .field("parameters", &self.parameters)
            .finish_non_exhaustive()
    }
}

/// Every specification as a provider tool.
///
/// One specification the framework would not accept fails the whole
/// batch: a tool is either registered or it is not.
// Crate-internal on purpose, like [`ToolSpec::into_dynamic_tool`].
#[allow(dead_code)]
pub(crate) fn into_dynamic_tools(specs: Vec<ToolSpec>) -> Result<Vec<DynamicTool>, ToolError> {
    specs.into_iter().map(ToolSpec::into_dynamic_tool).collect()
}

#[cfg(test)]
mod tests {
    use futures::executor::block_on;
    use serde_json::json;

    use super::{ToolError, ToolFailure, ToolSpec};

    /// A tool that echoes its arguments back.
    fn echo() -> ToolSpec {
        ToolSpec::new(
            "echo",
            "Echo the arguments back.",
            json!({ "type": "object", "properties": {} }),
            |arguments: serde_json::Value| async move { Ok(arguments) },
        )
    }

    /// The tool's name, description and schema reach the framework as they
    /// were written.
    #[test]
    fn a_tool_reaches_the_framework_with_its_own_name_description_and_schema() {
        let tool = echo()
            .into_dynamic_tool()
            .expect("a named tool is accepted");

        assert_eq!(tool.name().as_str(), "echo");
        let definition = tool.definition();
        assert_eq!(definition.description, "Echo the arguments back.");
        assert_eq!(
            definition.parameters,
            json!({ "type": "object", "properties": {} })
        );
    }

    /// The handler's answer reaches the model as JSON.
    #[test]
    fn a_tool_result_reaches_the_model_as_json() {
        let tool = echo()
            .into_dynamic_tool()
            .expect("a named tool is accepted");

        let output = block_on(tool.run(json!({ "text": "hi" }))).expect("the tool succeeds");

        assert_eq!(output.as_json(), Some(&json!({ "text": "hi" })));
    }

    /// A name the framework rejects stops the tool being registered, and the
    /// rejection is reported.
    #[test]
    fn a_tool_whose_name_the_framework_rejects_is_not_registered() {
        let spec = ToolSpec::new(
            "",
            "A tool with no name.",
            json!({ "type": "object" }),
            |_arguments| async { Ok(json!({})) },
        );

        let error = spec
            .into_dynamic_tool()
            .expect_err("an empty name is not a tool name");

        assert!(matches!(error, ToolError::InvalidName { .. }));
    }

    /// One bad specification fails the whole batch: a tool is either
    /// registered or it is not.
    #[test]
    fn a_batch_with_one_rejected_name_registers_nothing() {
        let specs = vec![
            echo(),
            ToolSpec::new(
                "",
                "A tool with no name.",
                json!({ "type": "object" }),
                |_arguments| async { Ok(json!({})) },
            ),
        ];

        let error = super::into_dynamic_tools(specs).expect_err("an empty name is rejected");

        assert!(matches!(error, ToolError::InvalidName { .. }));
    }

    /// The failure the model is told is the tool's own short message — not
    /// the framework's placeholder for an unnamed failure.
    #[test]
    fn a_tool_failure_reaches_the_model_as_its_own_message() {
        let spec = ToolSpec::new(
            "find_project",
            "Find a project by its code.",
            json!({ "type": "object" }),
            |_arguments| async { Err(ToolFailure::new("no project has the code AEGIS-1")) },
        );
        let tool = spec.into_dynamic_tool().expect("a named tool is accepted");

        let error = block_on(tool.run(json!({}))).expect_err("the tool fails");

        assert_eq!(
            error.model_feedback(),
            Some("no project has the code AEGIS-1")
        );
    }

    /// The failure is an ordinary error, so the framework can turn it into
    /// feedback — and the crate's own type says what the model should read.
    #[test]
    fn a_tool_failure_is_an_error_the_framework_can_map() {
        fn is_error<E: std::error::Error>(_: &E) {}

        let failure = ToolFailure::new("the project does not exist");

        is_error(&failure);
        assert_eq!(failure.to_string(), "the project does not exist");
    }
}
