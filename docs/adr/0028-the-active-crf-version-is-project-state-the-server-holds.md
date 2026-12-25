# The active CRF version is project state the server holds

A **CRF version** may be **active** — the version of a project's CRF design
currently in force. At most one version is active in a project; activating one
deactivates the other, in one transaction; and a project may have none.

The server holds that pointer. That is the part worth recording, because this
project has built the same flag once already and removed it again.

**Why.** The project branch carried an `active` flag under the same at-most-one
rule. It was built across every layer — migration, domain, repository,
usecase, port contract, wire — and then taken out again, because the branch
turned out to be desktop-local state: each person kept their own current branch
in the desktop's settings store, and the server never saw it. The flag had cost
a migration, a partial unique index and a field on every layer, and had bought
nothing.

The CRF version's flag is a different thing in kind. One version of the design
is in force for the whole project — the CRF-to-SDTM mapping, the agent's design
work and the review material are all scoped to a version, and they are scoped to
the same one for everybody. A pointer into a project's content belongs with the
project, and the server holds the project's content. The branch was the
perimeter's business; this is the project's.

The risk is that this flag goes the way the branch's did, and it will if
"which version am I working on" turns out to be a personal question. It is not
that question today, and the difference is worth naming: a person does not work
against *their* version of the CRF. They work against the project's.

**How.** The flag is a boolean on the version, false by default, and it is read
by everyone — it rides on every CRF version view the API already returns. It
is a switch, not a free-standing flag: setting it deactivates the project's
other active version and activates that one, inside one transaction, so the
database never sees two active versions for a project. A partial unique index
over the project's active rows backs the rule beneath the application, the way
the credential table's does and the way the branch table's did.

The write path is a dedicated operation with its own route and its own request
type, separate from the general update of a version. Creating a version never
sets the flag, and the general update leaves it alone — the shape the reference
flag on a CRF form already has, and the right one for a pointer into a
project's content.

**What it costs.** For now the flag has no consumer. The server exposes it and
the desktop will render it; until that update lands, it is a column that is set
and never read, which is the shape of the project's own `active` column on a
project row. That is the trade this record accepts. The pointer is server
state because the project is what it is about, and the desktop's update is what
makes the flag worth having. It can be withdrawn the way the branch's was, and
the cost of withdrawing it is a migration and a field taken out of every layer.

The desktop's hand-written mirror of the version view does not carry the flag
yet, and its serde ignores the field the server now sends. The mirror is
updated with the desktop, in a Windows environment; until then the wire shape
the desktop holds is one field behind the server's, deliberately.
