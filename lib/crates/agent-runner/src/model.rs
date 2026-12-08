//! The model configuration, and the provider model it becomes.
//!
//! The configuration carries what a credential holds: the base url,
//! the api key, the model id and the context window. Turning it into
//! a provider model honours the base url, so any endpoint speaking
//! the Anthropic **Messages** format works — that format is the only
//! Anthropic wire the framework has, and there is no legacy
//! text-completions provider to opt out of.
//!
//! The api key never leaves the Rust process: the model is built from
//! it here and the provider holds it. The configuration's `Debug`
//! keeps it out of the log.

use rig::DynModel;
use rig::operation::Completion;
use rig::providers::anthropic::AnthropicConfig;

/// What a credential holds, and what a provider model is made of.
#[derive(Clone)]
pub struct ModelConfig {
    /// The API root, without a trailing `/v1`.
    ///
    /// Any endpoint speaking the Anthropic **Messages** format works:
    /// the application's own vendor, or a local one.
    pub base_url: String,
    /// The api key. It never leaves the Rust process.
    pub api_key: String,
    /// The model to ask for.
    pub model_id: String,
    /// The credential's context window; `None` when it has none.
    pub context_window: Option<u32>,
}

impl ModelConfig {
    /// The provider model this configuration describes.
    ///
    /// The model is erased to its operation, so a consumer holds one
    /// model without naming the wire it speaks. It stays inside the
    /// crate — a caller outside it never names a provider type.
    pub(crate) fn model(&self) -> DynModel<Completion> {
        self.provider_config()
            .client()
            .completion(self.model_id.as_str())
            .erase()
    }

    /// The provider's own configuration, with the credential's base url
    /// applied.
    fn provider_config(&self) -> AnthropicConfig {
        AnthropicConfig::new(self.api_key.clone()).with_base_url(self.base_url.as_str())
    }
}

impl std::fmt::Debug for ModelConfig {
    /// The api key is a credential, and a credential is never printed.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ModelConfig")
            .field("base_url", &self.base_url)
            .field("api_key", &"[redacted]")
            .field("model_id", &self.model_id)
            .field("context_window", &self.context_window)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use rig::completion::CompletionRequest;
    use rig::message::Message;
    use rig::wire::{Mode, Wire};

    use super::ModelConfig;

    /// A credential the way the server hands one over.
    fn config() -> ModelConfig {
        ModelConfig {
            base_url: "http://localhost:11434/v1".to_owned(),
            api_key: "sk-secret".to_owned(),
            model_id: "qwen3-coder".to_owned(),
            context_window: Some(32_000),
        }
    }

    #[test]
    fn the_base_url_and_the_key_reach_the_provider() {
        let provider = config().provider_config();

        assert_eq!(provider.base_url, "http://localhost:11434");
        assert_eq!(provider.api_key.expose(), "sk-secret");
    }

    #[test]
    fn the_request_goes_to_the_credentials_base_url() {
        let wire = config().provider_config().completion("qwen3-coder");
        let mut request = CompletionRequest::new(Message::user("hello"));
        request.max_tokens = Some(16);

        let encoded = wire
            .encode(request, Mode::Unary)
            .expect("the request encodes");

        assert_eq!(
            encoded.request.uri().to_string(),
            "http://localhost:11434/v1/messages"
        );
    }

    #[test]
    fn the_model_carries_the_model_id() {
        let model = config().model();

        assert_eq!(model.id(), Some("qwen3-coder"));
    }

    #[test]
    fn the_debug_form_keeps_the_api_key_out() {
        let debug = format!("{:?}", config());

        assert!(!debug.contains("sk-secret"), "{debug}");
        assert!(debug.contains("[redacted]"), "{debug}");
    }
}
