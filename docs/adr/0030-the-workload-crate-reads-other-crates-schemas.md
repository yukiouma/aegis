# The workload crate reads other crates' schemas

The **workload** of a **user** is a read across four aggregates: the
people (the `user` crate), the **mission**s and their **assignee**s (the
`mission` crate), the **CRF version**s and **CRF form**s (the `crf`
crate), and the **project**s and their teams (the `project` crate). No
crate in this workspace reads another's tables; cross-crate data travels
through a shared contract, one port at a time.

The counts therefore live in a crate of their own, and **that crate reads
the other crates' tables directly**. It is the first crate here to do so,
and it is the only one that owns no tables of its own — it ships no
migration, because there is no table here to define.

**Why.** The alternatives were both worse. Composing the counts in the
server from the existing ports would put the definition of a workload — the
one thing worth owning — in the transport, and would need a port wide
enough to hand over every form of every active version in one call. Giving
the `mission` crate the job would have grown a cross-schema query against
the `crf`, `project` and `user` crates into an aggregate that owns none of
them, and it would have made the `crf` crate's schema the mission crate's
concern.

**What it costs.** The crate is now the one place that has to be kept in
step with four schemas it does not own: a column renamed in the `crf`
crate is a broken query here, and the live-database test in the crate is
where that shows up. The link between a **mission** and a **CRF form** is
also a naming convention and not a foreign key — the mission's code is the
form's code inside one project — so that join is proved against the
database rather than assumed, and the proof lives in the same test.

**How it is kept honest.** The crate's live-database round-trip writes
fixtures across the four crates' tables and reads the counts back, because
the counting rules and the joins that carry them are only worth anything
if they hold against the real tables. The server's HTTP test then drives
the same chain end to end, from the request to the JSON.
