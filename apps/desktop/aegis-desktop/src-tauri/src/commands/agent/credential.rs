//! Tauri command shims for `http::agent::credential`.
//!
//! Every shim is triggered by the signed-in user through the credentials
//! page, so each one logs `Caller::User`.

use tracing::Instrument;
use uuid::Uuid;

use crate::http::agent::credential::{
    self, CreateCredentialRequest, CredentialViewResponse, UpdateCredentialRequest,
};
use crate::http::client::TRACE_ID;
use crate::http::dto::ApiError;
use crate::state::{Caller, RequestContext, SharedAppState};

/// `GET /api/agent/credentials` — every credential the application holds.
#[tauri::command]
pub async fn list_agent_credentials(
    app_state: tauri::State<'_, SharedAppState>,
) -> Result<Vec<CredentialViewResponse>, ApiError> {
    let req_ctx = RequestContext {
        trace_id: app_state.trace_id_generator().client_side(),
        caller: Caller::User,
    };
    list_agent_credentials_impl(app_state.inner(), &req_ctx).await
}

pub async fn list_agent_credentials_impl(
    app_state: &SharedAppState,
    req_ctx: &RequestContext,
) -> Result<Vec<CredentialViewResponse>, ApiError> {
    let span = tracing::info_span!(
        "command",
        trace_id = %req_ctx.trace_id,
        caller = %req_ctx.caller,
        command = "list_agent_credentials"
    );
    async move {
        tracing::info!("enter");
        let result = TRACE_ID
            .scope(req_ctx.trace_id.clone(), async {
                credential::list(app_state.http_client()).await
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

/// `GET /api/agent/credentials/{id}` — one credential, with its API key.
#[tauri::command]
pub async fn get_agent_credential(
    app_state: tauri::State<'_, SharedAppState>,
    credential_id: Uuid,
) -> Result<CredentialViewResponse, ApiError> {
    let req_ctx = RequestContext {
        trace_id: app_state.trace_id_generator().client_side(),
        caller: Caller::User,
    };
    get_agent_credential_impl(app_state.inner(), &req_ctx, credential_id).await
}

pub async fn get_agent_credential_impl(
    app_state: &SharedAppState,
    req_ctx: &RequestContext,
    credential_id: Uuid,
) -> Result<CredentialViewResponse, ApiError> {
    let span = tracing::info_span!(
        "command",
        trace_id = %req_ctx.trace_id,
        caller = %req_ctx.caller,
        command = "get_agent_credential"
    );
    async move {
        tracing::info!("enter");
        let result = TRACE_ID
            .scope(req_ctx.trace_id.clone(), async {
                credential::get_by_id(app_state.http_client(), credential_id).await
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

/// `POST /api/agent/credentials` — add a credential.
#[tauri::command]
pub async fn create_agent_credential(
    app_state: tauri::State<'_, SharedAppState>,
    body: CreateCredentialRequest,
) -> Result<CredentialViewResponse, ApiError> {
    let req_ctx = RequestContext {
        trace_id: app_state.trace_id_generator().client_side(),
        caller: Caller::User,
    };
    create_agent_credential_impl(app_state.inner(), &req_ctx, body).await
}

pub async fn create_agent_credential_impl(
    app_state: &SharedAppState,
    req_ctx: &RequestContext,
    body: CreateCredentialRequest,
) -> Result<CredentialViewResponse, ApiError> {
    let span = tracing::info_span!(
        "command",
        trace_id = %req_ctx.trace_id,
        caller = %req_ctx.caller,
        command = "create_agent_credential"
    );
    async move {
        tracing::info!("enter");
        let result = TRACE_ID
            .scope(req_ctx.trace_id.clone(), async {
                credential::create(app_state.http_client(), body).await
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

/// `PATCH /api/agent/credentials/{id}` — edit a credential.
#[tauri::command]
pub async fn update_agent_credential(
    app_state: tauri::State<'_, SharedAppState>,
    credential_id: Uuid,
    body: UpdateCredentialRequest,
) -> Result<CredentialViewResponse, ApiError> {
    let req_ctx = RequestContext {
        trace_id: app_state.trace_id_generator().client_side(),
        caller: Caller::User,
    };
    update_agent_credential_impl(app_state.inner(), &req_ctx, credential_id, body).await
}

pub async fn update_agent_credential_impl(
    app_state: &SharedAppState,
    req_ctx: &RequestContext,
    credential_id: Uuid,
    body: UpdateCredentialRequest,
) -> Result<CredentialViewResponse, ApiError> {
    let span = tracing::info_span!(
        "command",
        trace_id = %req_ctx.trace_id,
        caller = %req_ctx.caller,
        command = "update_agent_credential"
    );
    async move {
        tracing::info!("enter");
        let result = TRACE_ID
            .scope(req_ctx.trace_id.clone(), async {
                credential::update(app_state.http_client(), credential_id, body).await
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

/// `DELETE /api/agent/credentials/{id}` — remove a credential.
#[tauri::command]
pub async fn delete_agent_credential(
    app_state: tauri::State<'_, SharedAppState>,
    credential_id: Uuid,
) -> Result<(), ApiError> {
    let req_ctx = RequestContext {
        trace_id: app_state.trace_id_generator().client_side(),
        caller: Caller::User,
    };
    delete_agent_credential_impl(app_state.inner(), &req_ctx, credential_id).await
}

pub async fn delete_agent_credential_impl(
    app_state: &SharedAppState,
    req_ctx: &RequestContext,
    credential_id: Uuid,
) -> Result<(), ApiError> {
    let span = tracing::info_span!(
        "command",
        trace_id = %req_ctx.trace_id,
        caller = %req_ctx.caller,
        command = "delete_agent_credential"
    );
    async move {
        tracing::info!("enter");
        let result = TRACE_ID
            .scope(req_ctx.trace_id.clone(), async {
                credential::delete(app_state.http_client(), credential_id).await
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

/// `POST /api/agent/credentials/{id}/activate` — make it the one in use.
#[tauri::command]
pub async fn activate_agent_credential(
    app_state: tauri::State<'_, SharedAppState>,
    credential_id: Uuid,
) -> Result<CredentialViewResponse, ApiError> {
    let req_ctx = RequestContext {
        trace_id: app_state.trace_id_generator().client_side(),
        caller: Caller::User,
    };
    activate_agent_credential_impl(app_state.inner(), &req_ctx, credential_id).await
}

pub async fn activate_agent_credential_impl(
    app_state: &SharedAppState,
    req_ctx: &RequestContext,
    credential_id: Uuid,
) -> Result<CredentialViewResponse, ApiError> {
    let span = tracing::info_span!(
        "command",
        trace_id = %req_ctx.trace_id,
        caller = %req_ctx.caller,
        command = "activate_agent_credential"
    );
    async move {
        tracing::info!("enter");
        let result = TRACE_ID
            .scope(req_ctx.trace_id.clone(), async {
                credential::activate(app_state.http_client(), credential_id).await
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

/// `POST /api/agent/credentials/{id}/deactivate` — stop using it.
#[tauri::command]
pub async fn deactivate_agent_credential(
    app_state: tauri::State<'_, SharedAppState>,
    credential_id: Uuid,
) -> Result<CredentialViewResponse, ApiError> {
    let req_ctx = RequestContext {
        trace_id: app_state.trace_id_generator().client_side(),
        caller: Caller::User,
    };
    deactivate_agent_credential_impl(app_state.inner(), &req_ctx, credential_id).await
}

pub async fn deactivate_agent_credential_impl(
    app_state: &SharedAppState,
    req_ctx: &RequestContext,
    credential_id: Uuid,
) -> Result<CredentialViewResponse, ApiError> {
    let span = tracing::info_span!(
        "command",
        trace_id = %req_ctx.trace_id,
        caller = %req_ctx.caller,
        command = "deactivate_agent_credential"
    );
    async move {
        tracing::info!("enter");
        let result = TRACE_ID
            .scope(req_ctx.trace_id.clone(), async {
                credential::deactivate(app_state.http_client(), credential_id).await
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
    use crate::commands::test_support::assert_invoke_keys;

    /// The invoke payload keys each command expects.
    ///
    /// Tauri v2 derives them from the command's Rust parameter names:
    /// `tauri-macros` lower-camel-cases each parameter, and `tauri`'s
    /// resolver looks that key up in the payload with no whole-payload
    /// fallback. So a wrapper that sends the wrong key is rejected at
    /// runtime with "missing required key credentialId", not at compile
    /// time.
    const EXPECTED_INVOKE_KEYS: &[(&str, &[&str])] = &[
        ("list_agent_credentials", &[]),
        ("get_agent_credential", &["credentialId"]),
        ("create_agent_credential", &["body"]),
        ("update_agent_credential", &["credentialId", "body"]),
        ("delete_agent_credential", &["credentialId"]),
        ("activate_agent_credential", &["credentialId"]),
        ("deactivate_agent_credential", &["credentialId"]),
    ];

    /// This test extracts the parameter names from the command signatures
    /// in this very file and checks them against
    /// [`EXPECTED_INVOKE_KEYS`], so renaming a Rust parameter breaks here
    /// instead of at runtime.
    #[test]
    fn invoke_keys_match_the_documented_shape() {
        assert_invoke_keys(include_str!("credential.rs"), EXPECTED_INVOKE_KEYS);
    }
}
