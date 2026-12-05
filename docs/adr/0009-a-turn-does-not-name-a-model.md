# A turn does not name a model

The conversation tree used to carry a `model_id` on every turn, documented
as "a snapshot of the model that produced this turn". It was removed.

The field did not hold what it claimed. It was stamped onto each turn from
whichever credential happened to be active at the moment the turn was
written, which made it a copy of the application-wide active model rather
than a fact about the turn. The system turn carried one, and so did the
user's own message — neither was produced by a model at all. The field said
"the model that produced this turn" and meant "the model the application
happened to be using".

Nothing read it back. It was written on the way in and copied outward to
the wire, and no decision anywhere consulted it: not the tree rules, not
the branching, not the summaries. At the time of the removal the workspace
had no LLM client at all — the credentials were stored and served, but
nothing called a model with them — so there was no consumer to wait for.

This is the turn-level consequence of the decision that a credential covers
exactly one model: the model in use is a property of the application, not
of a conversation, and so certainly not of a turn within it. A turn names a
role and a place in a tree; it does not name a model.

What is lost is the ability to say which model produced which turn, and
that is the right trade. If a future consumer needs it — a cost report, a
replay of an old branch — the honest place to record it is the agent
turn, at the moment the desktop actually calls the model. A value written
there has a real producer and a real meaning. A value copied onto every
row from the ambient active credential has neither.
