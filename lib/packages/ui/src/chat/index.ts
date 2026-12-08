// Thin re-export of `@mui/x-chat@9.0.0-alpha.23`. Consumers compose the chat
// primitives directly; the UI package ships no chat wrapper. The dependency
// is a regular (not peer) dependency so the chat resolves the same
// `@mui/material` instance the rest of the app uses — a second instance would
// put the chat on a different theme context.
//
// The package pins `@mui/x-internals` to a version newer than the one the
// charts and the tree view resolve. That duplicate is accepted: it carries no
// theme context, and forcing either version risks breaking the charts or the
// tree view.
export * from '@mui/x-chat';
