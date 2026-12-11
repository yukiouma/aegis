# Stopping a turn is a command

Stopping a running turn is a command of its own — `agent_cancel_turn` — and
not a closed channel.

The channel between the desktop's Rust process and the webview runs **one
way**. The webview cannot stop work in the desktop by closing it: the
desktop would notice on the *next* event, which may be a long way off, and
would report what happened as a failure rather than as a stop. So the
desktop keeps a registry of the turns that are running, and a stop names
the turn it means.

The turn is named by the id of the message that began it — the id the
frontend minted and sent as the turn id. That id is known before the turn
starts, so a stop pressed before the model has produced anything is still
routable; naming the turn by the reply's own id, which only arrives with
the turn's first event, would not be.

The runner takes the cancellation as part of its run: a future the caller
owns, which resolves when something asks the run to stop. The runner does
not know what a cancellation is — it is told, and it stops. What it had
produced is kept, and the run says that it was cancelled rather than that
it failed: a stop is something that was asked for.

This is hard to reverse: the cancel protocol is part of the desktop's
command surface now, and the runner's run carries a cancellation with it.

It is surprising without context, because the chat runtime's own abort
looks like it stops the work. It stops the *reading* of the reply, and
the model keeps generating — the whole answer used to be written to the
transcript while the screen said the reply had been cancelled. The
runtime ships no stop control either: its send button is merely disabled
while a reply streams, so the button the user reaches for is the
desktop's own. And it is the result of a real trade-off: leaning on the
channel would have needed no command and no registry, and it would have
stopped the work late and reported it as the wrong thing.
