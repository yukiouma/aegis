# The two kinds name the same six things

An **agent mission kind** and a **mission kind** name the same six things
now: CRF, an SDTM specification, an SDTM programming job, an ADaM
specification, an ADaM programming job, and TFL. The **mission kind** used
to be coarser — CRF, SDTM, ADaM or TFL — and there were a plain "sdtm"
mission and a plain "adam" mission. There is no longer either, on the wire
or in the database.

This amends [ADR 0024](0024-the-agent-mission-is-stored.md) and
[ADR 0027](0027-the-assignment-is-an-agent-mission-kind.md), which amended
it in turn. Both records are still right about what they said at the time.
The reason they gave for the two sets differing does not reach a mission,
and that is why the sets no longer differ.

**Why.** [ADR 0024](0024-the-agent-mission-is-stored.md) made the agent's
kind finer than the mission's for one reason: the agent is set to one half
at a time, from one prompt. That is a reason about the agent, and the agent
is not what a mission is. A **mission** is the assignment of people to
work, and the people on an SDTM specification and the people on the SDTM
programs that follow it are different people doing different work — so the
reason the mission's kind was coarse was the agent's reason, and it was
never the mission's own. The two sets had drifted apart for a reason that
had stopped applying, and nothing had noticed because the drift was
harmless as long as nobody had to match one set to the other.

The drift stopped being harmless when the **assignment** arrived. The
assignment is named by the kind of missions it covers, so its code is a
mission kind's written name: the assignment about a project's SDTM
missions was recorded as `sdtm`. An assignment that names a group of
half-work names a group nobody staffs — the people on a specification and
the people on the programs are not the same people, and a leader asking
the agent to staff "the SDTM missions" was asking for a group that does
not exist.

**The assignment is not a mission kind.** The assignment is the work of
*changing* who is on a mission, not a kind of work a person is assigned
to. It stays an agent mission kind, and the mission kind stays six values.
A mission says what work it covers; nobody is assigned to the assignment.

**The two kinds stay in two crates.** The mission crate owns the mission
kind and the agent crate owns the agent mission kind, and neither depends
on the other. They are not made into one type: a single shared type would
have to carry the assignment as well, because the agent's kind has it and
the mission's must not — and the mission crate would be left guarding a
value in a type it does not own, on every path that writes a mission. The
two kinds are the same six names and stay two vocabularies; nothing
converts one to the other yet, and nothing needs to until a feature has to
match a mission to the agent's work on it.

**The missions that were already there were specification work.** A
mission is one per piece of work, and the piece of work the project SDTM
domain list names is a domain. The application already holds that domain's
*specification* as a thing in its own right — the project's own copy of
the model tree, with the domain's variables and its **conversion rules** —
so the mission is the work of authoring it, and the programs that follow
are the half the application does not hold at all. The rows that said
`sdtm` and `adam` were specification work, and the migrations say so and
rewrite them.

**Any of the six kinds can be made from the mission assignment page.** The
page's create control makes a mission of the kind its address names, so a
kind the desktop can be addressed by is a kind a mission can be made of.
What the change does not add is a page that *offers* the work: the project
SDTM domain list hands out the SDTM specifications, and there is no list
page for the SDTM programs or for ADaM at all, so nothing proposes that
work to anybody.

**The check is written by a new migration, and the rows are rewritten by
it.** The migration that created the table has been applied and its
checksum recorded, so it is not edited. A later migration drops the
check, rewrites the rows and adds the check back — in that order, because
a row cannot be given a value the column does not yet allow. The
assignment's recorded code moves in the agent crate's migrations, because
the table is that crate's, and the mission crate's live-database test
applies only the mission crate's migrations.

**The rewrite of the assignment's code can never fail.** The desktop
writes the mission kind as the assignment's code, so the name the desktop
writes and the name the database holds have to move together. The
rewrite leaves an assignment alone when the project already has one under
the new name — that project has already been given an assignment the
desktop can find, and the old row is left where it is rather than being
made to fail against the unique key.

**What this does not change.** The agent mission kind is untouched: it
already named the six things and the assignment, and it still does. The
**Mission** is untouched: it is still the assignment of people to work,
and it still carries its **assignees** and its review findings. The
custom agent that carries out an assignment is still not written, and
nothing here anticipates it. The desktop's agent mission surface is
untouched, and the shared UI package's labels for the agent's kinds are
left alone.

**Considered alternatives.**

- **Leaving the mission kind coarse, and mapping the halves somewhere
  else.** The mapping would have had to live in the agent crate, which
  does not depend on the mission crate, and would have had to be carried
  by every mission rather than by one. It would also have left the
  assignment naming a group of half-work.
- **One shared type for both kinds.** It would have had to carry the
  assignment, because the agent's kind has it — so the mission crate
  would guard a value in a type it does not own, and the two crates would
  depend on each other for the sake of six names.
- **Making the mission kind as fine as the agent's, plus the assignment.**
  It would give the mission kind a value that is not a kind of work
  anyone is assigned to, and the agent's kind would no longer be the
  mission's plus the assignment.
- **Rewriting the rows as programming work instead.** The specification
  was the right half to pick: the application holds the specification of a
  domain and does not hold its programs, so the mission that is already
  there is the one that produced something the application has.
- **Leaving the retired names in the database.** The domain would have
  kept a kind that says half of what it means, and the check would have
  kept allowing rows the domain cannot read back.
