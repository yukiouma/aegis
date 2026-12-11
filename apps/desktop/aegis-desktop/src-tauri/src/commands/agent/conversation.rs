//! Tauri command shims for `http::agent::conversation`.
//!
//! Every shim is triggered by the signed-in user, so each one logs
//! `Caller::User`. The conversations are the caller's own — the server
//! scopes them, and a conversation belonging to somebody else is *not
//! found* rather than forbidden.

use tracing::Instrument;
use uuid::Uuid;

use crate::http::agent::conversation::{
    self, ConversationSummaryViewResponse, ConversationViewResponse,
};
use crate::http::client::TRACE_ID;
use crate::http::dto::ApiError;
use crate::state::{Caller, RequestContext, SharedAppState};

/// `GET /api/agent/conversations` — the caller's conversations.
///
/// The list carries each conversation's **title** — the first thing
/// said in it — which is what the conversation list shows.
#[tauri::command]
pub async fn list_agent_conversations(
    app_state: tauri::State<'_, SharedAppState>,
) -> Result<Vec<ConversationSummaryViewResponse>, ApiError> {
    let req_ctx = RequestContext {
        trace_id: app_state.trace_id_generator().client_side(),
        caller: Caller::User,
    };
    list_agent_conversations_impl(app_state.inner(), &req_ctx).await
}

pub async fn list_agent_conversations_impl(
    app_state: &SharedAppState,
    req_ctx: &RequestContext,
) -> Result<Vec<ConversationSummaryViewResponse>, ApiError> {
    let span = tracing::info_span!(
        "command",
        trace_id = %req_ctx.trace_id,
        caller = %req_ctx.caller,
        command = "list_agent_conversations"
    );
    async move {
        tracing::info!("enter");
        let result = TRACE_ID
            .scope(req_ctx.trace_id.clone(), async {
                conversation::list(app_state.http_client()).await
            })
            .await;
        match &result {
            Ok(_) => tracing::info!("success"),
            Err(e) => tracing::error!(error = %e, "failed"),
        }
        result
    }
    .instrument(span)
    .await
}

/// `GET /api/agent/conversations/{id}` — one conversation and its tree.
///
/// The tree carries every turn; the active path names the turns of the
/// branch the conversation points at.
#[tauri::command]
pub async fn get_agent_conversation(
    app_state: tauri::State<'_, SharedAppState>,
    conversation_id: Uuid,
) -> Result<ConversationViewResponse, ApiError> {
    let req_ctx = RequestContext {
        trace_id: app_state.trace_id_generator().client_side(),
        caller: Caller::User,
    };
    get_agent_conversation_impl(app_state.inner(), &req_ctx, conversation_id).await
}

pub async fn get_agent_conversation_impl(
    app_state: &SharedAppState,
    req_ctx: &RequestContext,
    conversation_id: Uuid,
) -> Result<ConversationViewResponse, ApiError> {
    let span = tracing::info_span!(
        "command",
        trace_id = %req_ctx.trace_id,
        caller = %req_ctx.caller,
        command = "get_agent_conversation"
    );
    async move {
        tracing::info!("enter");
        let result = TRACE_ID
            .scope(req_ctx.trace_id.clone(), async {
                conversation::get_by_id(app_state.http_client(), conversation_id).await
            })
            .await;
        match &result {
            Ok(_) => tracing::info!("success"),
            Err(e) => tracing::error!(error = %e, "failed"),
        }
        result
    }
    .instrument(span)
    .await
}

/// `DELETE /api/agent/conversations/{id}` — remove a conversation.
///
/// The conversation's turns, its parts and its summaries go with it.
#[tauri::command]
pub async fn delete_agent_conversation(
    app_state: tauri::State<'_, SharedAppState>,
    conversation_id: Uuid,
) -> Result<(), ApiError> {
    let req_ctx = RequestContext {
        trace_id: app_state.trace_id_generator().client_side(),
        caller: Caller::User,
    };
    delete_agent_conversation_impl(app_state.inner(), &req_ctx, conversation_id).await
}

pub async fn delete_agent_conversation_impl(
    app_state: &SharedAppState,
    req_ctx: &RequestContext,
    conversation_id: Uuid,
) -> Result<(), ApiError> {
    let span = tracing::info_span!(
        "command",
        trace_id = %req_ctx.trace_id,
        caller = %req_ctx.caller,
        command = "delete_agent_conversation"
    );
    async move {
        tracing::info!("enter");
        let result = TRACE_ID
            .scope(req_ctx.trace_id.clone(), async {
                conversation::delete(app_state.http_client(), conversation_id).await
            })
            .await;
        match &result {
            Ok(_) => tracing::info!("success"),
            Err(e) => tracing::error!(error = %e, "failed"),
        }
        result
    }
    .instrument(span)
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::test_support::assert_invoke_keys;

    /// The invoke payload keys each command expects.
    ///
    /// Tauri v2 derives them from the command's Rust parameter names, so
    /// a wrapper that sends the wrong key is rejected at runtime with
    /// "missing required key conversationId", not at compile time.
    const EXPECTED_INVOKE_KEYS: &[(&str, &[&str])] = &[
        ("list_agent_conversations", &[]),
        ("get_agent_conversation", &["conversationId"]),
        ("delete_agent_conversation", &["conversationId"]),
    ];

    /// This test extracts the parameter names from the command signatures
    /// in this very file and checks them against
    /// [`EXPECTED_INVOKE_KEYS`], so renaming a Rust parameter breaks here
    /// instead of at runtime.
    #[test]
    fn invoke_keys_match_the_documented_shape() {
        assert_invoke_keys(include_str!("conversation.rs"), EXPECTED_INVOKE_KEYS);
    }
}
