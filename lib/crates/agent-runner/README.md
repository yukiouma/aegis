# `agent-runner`

Runs a model turn for the desktop.

The crate owns everything that is shaped by the model framework rather
than by Aegis: it builds the provider's model from a credential,
assembles the provider's message list, converts Aegis tool
specifications into provider tools, runs the agent and streams its
output as Aegis events, estimates the token cost of a request, and
drives the summarization when a request outgrows the context window.

It owns **no** Aegis vocabulary. It does not know what a
conversation, a turn, a part, a branch or a summary is — those stay
in the `agent` crate and in the desktop's mirror of them. A caller
outside this crate never names a provider type.

## What it is not

This is a **utility crate**, not a business lib crate. None of
`docs/guidelines/lib-crate-development.md` applies: there is no
domain / usecase / adapter layering, no database schema and no
migrations. It does carry the compile-only `tests/public_api.rs` the
business crates use, because a consumer's names are a contract here
too.

## Modules

- `agent_runner::events` — the event type that crosses the Tauri
  channel while a turn runs.
- `agent_runner::history` — the builder that assembles the provider's
  message list, and the history it produces.
- `agent_runner::model` — the model configuration, and the provider
  model it becomes.
- `agent_runner::runner` — the run itself: the agent, the streaming,
  and the summarization.
- `agent_runner::tools` — the tool specification, and its conversion
  into a provider tool.

## Naming

The package is `agent-runner`; the **lib name is `agent_runner`**.
The requirement asks for "crate `rig`", but the framework's own meta
crate is named `rig` and two crates with that name cannot coexist in
one dependency graph — naming ours `rig` would also mean that
`use rig::…` in the desktop silently meant *this* crate rather than
the framework. The repository convention (`logging-utils` →
`logging_utils`, `windows-utils` → `windows_utils`) is followed
instead.

## Dependencies

`rig` is declared once in the workspace's shared dependency table and
inherited here, with `default-features = false` — the framework's
default feature set includes `cli`, which builds a binary. `rustls`
matches the workspace's TLS posture; `native-tls` stays off.

## The model is called from the desktop

The desktop calls the model, not the server. The api key therefore
travels from the server to the client process. The key the **active**
credential carries is never sent to the webview, and no Tauri command
returns it. See `docs/adr/` for the decision and its reasons.
