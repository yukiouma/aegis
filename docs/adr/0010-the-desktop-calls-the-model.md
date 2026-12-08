# The desktop calls the model

The model call happens in the desktop's Rust process, not in the server.
The desktop asks the server which credential is active — the response
carries the api key — asks for the branch and the summaries valid for it,
assembles the provider's message list, and calls the provider itself
over the Anthropic Messages wire. The reply streams back to the webview
over a Tauri channel and is then persisted through the server's existing
conversation endpoints. The server never sees the provider's message
list.

Three things pointed at this and one pointed the other way. The
requirement puts the `agent-runner` crate in the desktop. The server's
own active-credential handler documents that "the desktop app needs the
API key to call the model" — that endpoint was already shaped for it.
And the streaming design carries the events from the Tauri process back
to the webview, which only works if the model call is in the Tauri
process. Calling the model from the server instead would have cost it a
rig dependency and message shapes it does not own: the server stores
Aegis turns and parts, while the provider's message list is the
desktop's business.

This amends [ADR 0005](0005-the-desktop-rust-layer-is-a-transport-only-proxy.md).
The desktop's Rust layer is no longer purely a transport-only proxy: one
module, `src-tauri/src/agent/`, orchestrates a turn. What lives there is
arrangement, not domain logic. The tree's shape, the branch's membership,
the credential and the permission policy stay in the server's crates;
the desktop is told which turns are on the branch and which summaries are
valid for it, and decides for itself how much of the branch the model
sees. The turn is drivable without a Tauri runtime, as ADR 0005
intended.

What is given up is the api key's journey: it now travels from the
server to the client process and sits in the client's memory. The key
the **turn** uses is fetched by the desktop's Rust layer and never
crosses into the webview — the credentials page's own single-credential
command still hands the key to the webview, as it did before, under
[ADR 0002](0002-llm-api-keys-stored-in-plain-text.md)'s disclosure
rule. The server's disclosure rule is unchanged — the key was already
disclosed to any authenticated caller on the active-credential response.
What is new is that one of those callers is the machine the user sits
at. This is the hard-to-reverse part: moving the call back would change
where the credential is served, not where the code lives.
