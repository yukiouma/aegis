# The agent mission's summary is written by the application

**Amended.** The authority rules this record states have changed three
times: the account's role no longer decides who may record the
application's work, a leader's view of an attempt has narrowed, and the
desktop has since been migrated onto the server's rule. The amendments are
at the end of this record, and they are the part to read.

An **Agent mission attempt** the desktop records is owned by the
application, under the reserved owner `system` — not by the person who
pressed start. The attempt is what generates the agent mission's
**Mission summary**: the account is written when that attempt's run ends.

The person who pressed the button asked for the work; the desktop's
**Agent mission controller** did it, on the application's own behalf, and
the record says so. A run that is interrupted leaves nothing behind: the
attempt is removed, and the mission carries no summary and reads as not
started.

**Why.** [ADR 0024](0024-the-agent-mission-is-stored.md) made the attempt
the record of work actually done, and the attempt's owner is who did it.
The desktop's controller is the application: it calls the model, it
resolves the custom agent, it writes the prompt. Nothing about the run is
the pressing person's work, and writing it under their name would say
otherwise.

**What it costs.** The server's authority rules decide who may record a
`system` attempt and who may write the summary, and they are narrow:
`ensure_owner_is_the_caller` lets only an admin or a root record one,
`ensure_may_write_summary` lets only a project leader — or the owner of an
attempt — write the summary, and `system` is nobody's user code, so
recording the attempt does not make its recorder an owner. Running an
agent mission therefore needs an admin or a root user who leads the
project. The desktop checks both before it queues anything and refuses at
the press, rather than letting a run start and then fail to be recorded.

`list_agent_missions_attempts` filters the same way: a project leader
sees every attempt, and anybody else sees only the attempts owned by
their own code. A `system` attempt is therefore invisible to a general
user, and with it the conversation the work happened in. The page that
shows other owners' attempts is a separate feature, and this decision
does not reach it.

**What this does not change.** The controller stays the desktop's, and
[ADR 0022](0022-the-agent-mission-controller-is-the-desktop's.md) stands.
Nothing is scheduled on the server, and no server-side runner is built.
The kinds, the attempt's shape and the summary's field are as
[ADR 0024](0024-the-agent-mission-is-stored.md) left them.

**Considered alternatives.** The attempt could be owned by the person who
pressed start: every user could then run agent missions and read the
conversation, but the summary would be their account rather than the
application's, and it would say the work was theirs when it was not. The
server's authority rules could also be loosened — letting any
authenticated caller record a `system` attempt, letting the recorder
write the summary, and letting `system` attempts be listed for everyone —
which would open the feature to ordinary users. That is a change to the
server's authority model, it is not part of this work, and it is the way
to go if the feature is meant to be open to general users.

**The authority is the project's, not the account's.** The rules this record
states are narrower than they need to be, and the narrowness is in the wrong
place. The admin-or-root rule that decides who may record a `system` attempt
is the rule for the resources that belong to no user — the credentials, the
custom agents, the registered tools — where the account's role is the whole
of the authority. An attempt is not one of those: it belongs to one project's
work, and the **Leader** of that project is already the only person who may
set the agent to work on it at all. So the person who could *record* the
application's work was not the person who could *set* it going, and could be
a person who did not work on that project at all.

The helper this record names as `ensure_owner_is_the_caller` is now
`ensure_may_record_the_attempt`, and it asks the project rather than the
account.

The attempt's owner is the application's *or* a person's code — the two are
alternatives, not one overriding the other — so the application is asked
about first. A user whose own code were the reserved word is refused,
rather than allowed to record the application's work under their own name.
Nothing in the database enforces the reservation, so the rule has to hold
in the code.

Recording the application's own work is therefore a **Leader** of the
project's now, and the account's role does not decide it: a root who does not
lead the project is refused, an administrator who does not lead it is
refused, and a general user who leads it is allowed. The rule that lets only
an admin or a root write the resources that belong to no user is untouched,
and so is the helper that holds it.

The "considered alternatives" section above named a path to opening the
feature to ordinary users: any authenticated caller may record a `system`
attempt, the recorder may write the summary, and `system` attempts are listed
for everybody. This change is not one of those three steps, and it stops
short of all of them. It narrows the admin-or-root rule to the project's
leader — the recorder is somebody who may set the work going, rather than
anybody who happens to hold the role — and it narrows the leader's view of
an attempt at the same time. Recording the attempt still does not make its
recorder an owner of it: `system` is nobody's user code, so the recorder may
write the summary only because the recorder leads the project. And a `system`
attempt is still listed for the leader rather than for everybody.

**Seeing an attempt is one rule, and the leader's view narrows.** The listing
and the single read and the remove asked one question — may this caller see
this attempt? — and answered it in two places, so a leader could fetch or
remove a colleague's attempt by its identifier even when the listing did not
show it. One rule answers it now, and all three go through it.

Your own attempt is yours. The application's attempt is the leader's: it is
the work the leader set going, on the leader's own project, and there is
nobody else it belongs to. A colleague's attempt is nobody else's business —
the conversations of other people are not there to browse, which is the
reason the leader's view was not widened for a worker in the first place. A
leader's listing shows their own attempts and the application's, and nothing
else.

The `system` attempt was inside the leader's view before this, but by
accident rather than by decision: the leader saw every attempt, so it came
along. It is kept, and the rest is not.

**The desktop keeps its own stricter rule.** The desktop refuses to queue a
run unless the signed-in user is an admin or a root *and* a leader of the
project — the check it has always made, so that a run does not start and then
fail to be recorded. That check is now stricter than the server's, which
asks only for leadership. The desktop is not touched by this change: it is to
be migrated on the platform it is built for. The mismatch is recorded here so
that the person who migrates it knows that the desktop's rule is the
desktop's own, and not the server's.

**What this change does not touch.** The summary's rule is untouched: a
leader of the project, or the owner of an attempt, may write it. The rules on
the agent mission itself are untouched. The credentials, the custom agents and
the registered tools keep the admin-or-root rule. The schema is untouched,
and so is the wire: the same request, the same response, the same status
codes — only which callers are refused changes.

**The glossary is left alone.** It says what the application owns — the work
the application does on its own — and not who may record it, and it has never
carried an authority rule. The **Leader** entry already tells the reader not
to reach for "Admin", which is this change's point in a single word.

**The desktop has been migrated.** The paragraph above that records the
desktop's own stricter rule is no longer what holds. The desktop is the
platform that change was waiting for, and it now asks the project the way
the server does: a **Leader** of the project may set the agent going
whatever the account's role, and a root or an administrator who does not
lead the project is refused as a general user is. The desktop's check was
the account's role *and* the leadership; it is the leadership alone, and the
refusal it makes is the one that names the project.

The refusal about the account role has no cause left, and it goes with its
message, its translation and the page's mapping of it. So does the reader of
the account-role claim: the desktop read that claim out of the token's
payload without verifying the signature, so the rule it enforced was never a
boundary. The server's leader rule was the enforcement all along, and it
was already the broader of the two about who may record the application's
work — the desktop's rule admitted fewer callers, because it asked for the
account's role on top of the leadership.

The team the leaders come from is the project's own, and that is the team
the server asks: the unblinded team is a separate team, and its leaders do
not lead the project. The frontend had been answering the question more
widely than the server did, so the screens that stand in front of a leader
rule — the agent mission page's, the CRF pages', the mission assignment
page's, the SDTM domain pages' — now agree with the server about who may
lead a project. One screen still works the answer out for itself and still
counts both teams: the project configuration page, whose rule is not
leadership at all but the account's role, and whose answer is therefore a
question of its own. It is left as it is here, and narrowing it is a
separate piece of work.

The agent mission page offers the controls that run and stop the work to a
leader alone, and it offers them by leaving them out rather than by greying
them out. Stopping is the desktop's own business — it empties a queue in
the desktop's process and asks the server nothing — so that part of the rule
is an affordance and not an enforcement, and it is recorded here as one.

The reasoning above still stands. The authority over the agent's work is the
project's and not the account's; the attempt the work leaves behind is the
application's; and the glossary is left alone for the reason given above.
Neither the attempt's ownership nor the server's rules move, and nothing on
the wire between the desktop and the server changes — the same request, the
same response, the same status codes. The desktop's own refusal to its own
page does change: the refusal about the account role is gone, and the one
that is left names the project.
