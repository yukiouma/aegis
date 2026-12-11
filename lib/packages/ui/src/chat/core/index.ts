// Thin re-export of `@mui/x-chat/core` — the chat runtime's own hooks.
//
// The package root carries the chat's components; its `core` subpath
// carries the hooks a consumer composes with: the runtime's state and
// its actions.
//
// The desktop needs one of them. The runtime ships **no stop control** —
// its send button is merely disabled while a reply is streaming — so the
// stop button is the desktop's own, and it asks the runtime to stop.
//
// It is the same package instance as `@aegis/ui/chat`: a second one
// would put the chat on a different context, and the runtime's state
// would not be the one the components read.
export * from '@mui/x-chat/core';
