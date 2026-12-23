# An assignment agent mission names a mission kind in its code

This extends [ADR 0024](0024-the-agent-mission-is-stored.md), which stated
that the agent mission kinds are finer than the mission crate's kinds and
that there is no mapping between the two vocabularies. That statement
holds for the six subject areas and not for the seventh kind, and this
records what the seventh kind is.

An **agent mission** of the **Assignment** kind is the work of editing who
is assigned to the missions of one kind in a project. The kind of missions
it covers is named by the agent mission's code: `crf`, `sdtm`, `adam` or
`tfl` — the mission crate's four **mission kinds**, not the agent's.

**The code slot does two jobs, and the kind tells them apart.** For the six
subject areas the agent mission's code is the work's own name — the code of
the CRF form the work is on. For an assignment it names the kind of
missions the work is over. The same string therefore means two things
depending on the kind it is read under: `crf` is a form under the kind
`crf`, and a kind of missions under the kind `assignment`. That is
surprising on its own, and it is why this is recorded.

The alternative was a column of its own, holding the kind the assignment
covers, with the code slot left to name the work as it does for every
other kind. It was not taken because it gives the assignment two names
where every other agent mission has one, and because the kind in the code
needs no second column to be understood.

**The kinds are two axes and not one list.** Six name a subject area: CRF,
an SDTM specification, an SDTM programming job, an ADaM specification, an
ADaM programming job, TFL. Assignment names no subject area at all: it
names an activity that acts on them. So the enumeration's own claim — that
the agent mission kinds are finer than the mission kinds — holds for six of
the seven and is not what the seventh is. The enumeration's documentation
and the test that pinned the claim are rewritten to say so, rather than
left to become half-false.

**Assignment is last in the enumeration.** A project's agent missions are
listed in the order of their kinds, so where the kind sits decides where an
assignment appears in that list. It is last, so the kinds people work on
come first and the six subject areas stay one readable block.

**The rule is enforced where the agent mission is written.** The agent
crate refuses an assignment whose code names no mission kind, before the
work is recorded, and the refusal names the four that are allowed. The
rule is a question the kind answers about a code, and it is asked from
three places: the domain's constructor, the usecase's create validation
and its batch validation.

**The agent crate holds the mission kinds itself.** No business crate
depends on another, so the agent crate cannot see the mission crate's
kinds and keeps its own list of the four. A test checks the two lists
against each other, so the lists cannot drift apart unnoticed — and a
new mission kind is a new name an assignment may take, and has to be
added to that list as well.

**What this does not change.** The agent mission is still named by its
project, its kind and its code, and the three still name it together and
unique together; an assignment is therefore one per kind per project. The
mission crate is untouched: it already edits assignees, one mission at a
time, and it already gates those writes on the project leader. Nothing
here edits an assignee.

**The kind is stored before it can be run.** The desktop reads it, names it
and shows it, and refuses to work on it with the message it already gives
for the kinds it has no agent for: *the agent does not work on this kind of
mission yet*. That is the state the SDTM and ADaM kinds are already in.
The custom agent that would do the work, the prompt that starts it and the
tools it would need are a separate piece of work.

**Where the assignment's instructions will come from is settled, but not
implemented.** The **custom agent** is where a kind of work's instructions
belong — it already carries a preamble and the names of the tools it may
call — so the assignment agent mission needs no instruction field of its
own. What is not settled is whether the desktop checks that the signed-in
person leads the project before it queues an assignment, the way it checks
the role before queuing any agent mission, and whether the mission crate
needs a bulk operation for the assignment. Both belong to the work that
makes the kind runnable.

**One thing about the authority is settled already.** The desktop's tools
reach the server with the signed-in person's token, so an agent-made
assignee write would reach the server as that person; and the mission
crate's assignee writes are gated on the actor leading the owning project.
So an assignment agent would edit assignees exactly where the person
signed in already leads the project, with no new authority rule and no
widening of the mission crate's. This is recorded so that the later work
does not re-open it.

**Considered alternatives.** The arranging of people could have been left
out of the kinds altogether and expressed as a mission issue or as a custom
agent with no mission of its own — but the agent mission is the thing the
desktop queues and runs, and a request for work that is not an agent
mission is not work the agent can be set to. The word *assignment* could
have been avoided, since a mission is already the assignment of people to
work and the glossary lists the word among those to avoid when speaking of
a mission; it was kept because it is the plain name for the work, and the
two senses are told apart in the glossary instead.
