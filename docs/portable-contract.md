# Portable contract

This document states version 1 of the portable contract: Bind, Find and Read over the memory this repository's daemon
keeps, and Find over the records that a host sends with it. Beside version 1, it states version 2, which adds `reach`,
by which a host gives one binding the memory of further workspaces, and `end`, by which a host ends a binding or one
source of it. Version 2 also says of each memory that a
Find or a Read answers who can find and read it and, where the store names them, in whose name it was written and the
one principal it applies to, and keeps a record that is one principal's own from every binding of another principal
and from every version 1 binding.
Version 2 also defines `write`, by which a caller adds a record to the memory of its binding's own
workspace, corrects a record there or retires one. Version 2
also names four operations that a host turns on for a binding, each by a word of its own in Bind's `operations`:
`capture`, `select`, `summarize` and `edit`. This document defines the request of `capture` and no request of the three
others. Version 2 names `infer` as well, by which a host allows the provider to hand the binding model work that the
host runs. What this document says with no version, or of version 1, holds for version 2 too, unless a sentence on
version 2 says otherwise.
Version 3 is version 2 with the additions of this table. What this document says of version 2 holds for version 3 too,
unless a sentence on version 3 says otherwise. What it says of the source `host_references`, of a reference, of a `refer`,
of an `order`, and of the `source` and the `said_at_ms` of a part is said of version 3 alone.

| Version 3 adds | Under version 2 |
| --- | --- |
| The source `host_references`: references to records of its own that a host hands in by a `write` of the form `refer`, and retires, each with an `order` | The name is an alias of the host's as any other. A `write` that holds a `refer` or an `order` is refused with `malformed_request`. |
| The `source` of a part of an `offer`, which a part of `assistant` has to state behind a `reach` | A part holds `id`, `by` and `text`. An `offer` with a part that holds a `source` is refused with `malformed_request`, and no `reach` changes what a part has to state. |
| The `said_at_ms` of a part of an `offer`, which each part states, and the times to which a provider holds the part by it | A part holds `id`, `by` and `text`. An `offer` with a part that holds a `said_at_ms` is refused with `malformed_request`. |
| The refusal of a `write` whose `category` is white space alone | A `category` is any string of 1 to 256 bytes. |

A build can also serve an operation that version 2 defines from version 3 on alone, as [Bind](#bind) gives for
`capture`. This document is normative. A client and a provider that keep every rule here work together, and the
crate `portable-contract` holds the same messages as Rust types.

The contract carries a version because it is a boundary of its own, between this product and a system that
builds on it. The internal host wire is a different boundary: it keeps its one contract with no version field,
and nothing here changes it.

Each byte bound below counts the UTF-8 bytes of the decoded value, before JSON escaping. A string of 128 bytes
is 128 bytes of text, whatever its escaped form takes on the line.

## Roles and framing

Three parties take part.

- The **gateway** is trusted code of this product. It reads requests, works them against the daemon and writes
  answers. It holds the daemon's key, and no message of the contract carries that key. Bind, which the host
  alone sends, carries the grant, and so does `reach` in version 2, which the host alone sends too; a Find or a Read
  carries no authority beyond the handle, which names the binding. In version 2 a `write` carries no authority beyond
  the handle either: what it may do is the binding's, and no member of it names a workspace, a principal, a project, a
  harness, a writer, a source kind or a class.
- The **host** is the trusted parent process that starts the gateway and holds its standard input and output.
  The host alone sends Bind. In version 2 the host alone sends `reach` and `end` as well. The host alone sends a
  `capture` too.
- A **tool caller** is code the host serves, such as an agent's tool. Its Find and Read carry a handle and no
  field that names a project, a user, a harness or any other authority. The host forwards them; it never hands
  the gateway's channel to a tool caller. In version 2 its `write` carries no such field either, and the host forwards
  one of `memory` alone, only under a binding whose Bind listed `write`.

The gateway cannot tell who wrote a line. In version 1 the roles stay apart by the shape of the messages and by
the host's own forwarding code: a tool caller's request names no authority, so it can do no more than its
handle allows. In version 2 the shape does not suffice: a tool caller holds the handle, and a `reach` or an `end` that
names it takes effect whoever wrote it. So a host that binds version 2 forwards no line that it has not read as a Find
or a Read or, under a binding whose Bind listed `write`, as a `write` of `memory`. A `capture` and a `write` of
`host_references` are the host's own lines, as a `reach` and an `end` are: a host forwards none that a tool caller wrote.
Before handing a tool caller a result of `host_records` or `host_references`, the host follows the rule on its own fetch
for that reader under [Records the host owns](#records-the-host-owns).

Framing:

- Each direction carries one UTF-8 JSON object on each line. A line ends at a line feed (`\n`); white space
  before it, a carriage return among it, is JSON's own and is allowed. A last line with no line feed is served
  when the input ends.
- The gateway writes answers alone on standard output and its log on standard error. It does not wait for its log:
  where the host leaves standard error unread, the gateway drops log lines, counts them in the log and goes on
  answering, so a host that wants every line reads the stream. It exits at the end of its input. A provider writes no
  daemon key, handle, query, memory text or workspace id to its diagnostics. Under version 2 it writes no `write_id` and
  no key of a `write` there either. It may write a request's `request_id` there as the request sent it, so a client of
  version 2 builds no `request_id` from a value that these two sentences name. It writes no part's `id` or `text`, no
  `work_id` and nothing of a `system`, a `prompt` or an `output` there either. A program other than a host, such as a
  client's test driver, may stand at a gateway's pipes in the host's place, where it starts the gateway and keeps the
  host's rules.
- The gateway works one request at a time. A client pairs each answer with its request by the request id and
  relies on no order between answers.
- A request line and an answer line each hold at most 16 MiB: 16,777,216 bytes, counting the line feed, so at most
  16,777,215 bytes before it; a last line with no line feed holds at most 16,777,215 bytes as well. A request
  line over the bound is discarded up to its line feed and refused unread with `malformed_request`, and
  so is a line that is not UTF-8; such a refusal carries no request id, and the next line is served. A host
  whose candidates need heavy escaping sends fewer of them. The section on the line bound shows that every
  answer of a release 1 build fits.
- A line that does not parse, or that the contract does not define, is refused with `malformed_request`, and the
  gateway serves the next line.

## JSON form

- A request line is an object with exactly one member. The member's name is the operation, `bind`, `find` or
  `read`, or `reach`, `end`, `write` or `capture`, which version 2 defines, and its value is the request object:

  ```json
  {"read":{"request_id":"r-7","handle":"9c1f…","source":"memory","key":"k-1","revision":4,"deadline_ms":500}}
  ```

- An answer line is the answer object itself, with no operation member. The client knows the operation from the
  pending request whose id the answer carries.
- Field names are lower snake case, and words are lower snake case strings.
- A string and a member name hold Unicode text. A `\u` escape that names a surrogate outside a pair, such as
  `\ud800` alone, is no text, and a request that holds one fails its shape; an escaped pair, such as
  `\ud83d\ude00`, is one character of four UTF-8 bytes.
- An absent optional field is left out. It is never `null`, and a request that holds `null` for it is refused.
- Integers are JSON integers written with digits alone, since no range of version 1 admits a negative value. A
  number with a fraction or an exponent, such as `1.0` or `1e1`, and `-0` are not integers, and a request that
  holds one where an integer belongs is refused.
- The order of the keys in an object and the whitespace between tokens carry no meaning.

## How a request is checked

A provider checks every request in one order and answers the first failure:

1. **Shape.** The line is UTF-8 and parses as one request object of a known operation. Every required field is
   present once, an optional field at most once, no other field appears, and each value has its JSON type: a
   string, an integer, a boolean, a list or an object as the tables below give. A key that appears twice in one
   object fails here, at any depth.
2. **Ranges.** Each value lies within its bounds. Nothing is clamped: a limit of 33 is refused, never read as 32.
   A Find's `candidates` passes only where the section on records the host owns allows it; the build's
   capabilities are the same for every binding, so this check needs no handle. Version 2 changes that reason and not
   the check: where a build serves both versions, its capabilities are the same for every binding of one version and
   can differ between the versions, as `retention` does; which sources take candidates is the same for every binding
   of the build, whatever its version, so this check needs no handle there either. The binding made at a tool launch is
   one of these, though a tool call that carries `candidates` is refused.
   On a binding of version 1 or 2 a `write` that holds a `refer`, a `retire` with an `order`, and an `offer` with a part that
   holds a `source` or a `said_at_ms` fail here: version 3 alone defines them. On one of version 3 an `offer` with a part that
   holds no `said_at_ms` fails here.
3. **Handle.** Find, Read, `reach`, `end`, `write` and `capture` name the handle of the binding this gateway holds.
4. **Binding.** The binding allows the operation. A Read's source fails this step where Bind's `sources` does
   not list it, the build does not serve it, or the build serves it for another operation than Read. A Find weighs
   each requested source alone: a source that Bind's `sources` does not list, that the build does not serve, or
   that the build serves for another operation than Find reports `denied`, and the others are searched. Under
   version 2 an alias that a `reach` of the binding has mapped counts here as a source that the build serves for the
   operations it serves for `memory`, and any other alias as one that the build does not serve. A `reach` passes this
   step on a binding of version 2 whose Bind listed `reach` among its `operations`, which no `reach` has mapped, and
   whose Bind's `sources` lists the `source` of each entry. Under version 3 a `reach` whose entry names
   `host_references`, which is no alias there, fails this step. An alias that an `end` has ended counts here as one that the
   build does not serve, for the binding's life, and a `reach` whose entry names it fails this step. A source that an
   `end` has ended counts here as one that Bind's `sources` does not list. An `end` passes this step on a binding of
   version 2 whose Bind listed `end` among its `operations`, whatever its `source`. A `write` passes this step only on
   a binding of version 2 whose Bind listed `write` among its `operations` and the named source among its `sources`,
   where the build's capability for that source lists `write`. For `memory` the form must be `put`, `correct` or
   `retire`; for `host_references`, under version 3, it must be `refer` or `retire`; no alias, mapped or not, and no other
   source passes this step for a `write`. A
   `capture` passes this step only on a binding of version 2 whose Bind listed `capture` among its `operations` and
   `memory` among its `sources`, where the build's capability for `memory` lists `capture` and Bind's answer does not
   name `capture` under `unsupported`.

A failure of the shape or the ranges is refused with `malformed_request`. A failure of the handle or the binding
answers `denied`, decided before any record is read. A Find answers `denied` as a whole only for an unknown
handle, for a Find before Bind, and where the binding does not allow Find at all; a Read answers `denied` for an
unknown handle, a Read before Bind, a binding that does not allow Read, and a source that fails step 4.
Bind's own refusals follow its shape and ranges in the order the section on Bind gives.

A `reach` answers `denied` for an unknown handle, for a `reach` before Bind and where step 4 fails, before any
workspace is resolved, and the answer does not say which case it was. Behind step 4 it is refused with
`malformed_request` where two source names would reach one memory, as the section on Reach gives, and with Bind's word
where the workspace of an entry fails as Bind's own would. Where several of these apply, the answer holds one of them,
and it does not name the entry.

For a Find and a Read, `denied` is decided from the binding, the operation and the source's name alone, so it is the
same answer for a key that was written, one that was retired and one that never was.

A `write` answers `denied` for an unknown handle, for a `write` before Bind and where step 4 fails. That answer is
decided from the binding, the operation, the source's name and the form alone, before any record is read and before the
provider looks whether the `write_id` was sent before, and the line takes no effect. So it is the same answer, but for
the request id, for a key that was written, one that was retired and one that never was, and for a `write_id` that was
sent before and one that never was. The section on Write gives three further `denied`: one for a binding made while
memory is turned off, one for an archived workspace, and one for a `refer` whose key, fields or
principal's name the provider would not keep, or could not name again, as they were sent.

A `capture` answers `denied` for an unknown handle, for a `capture` before Bind and where step 4 fails. That answer is
decided from the binding and the operation alone, before any part, queue or lease is read, and the capture takes no
effect: it is the same answer, but for the request id, whatever else the request holds and whatever was handed in
before. The section on Capture gives three further `denied`: one for capture that is turned off, one for a part that was
said too early, and one for the `source` of a part, which is decided from the binding and the source's name alone. An
archived workspace gives another, as the section on what a build serves describes.

The refusal echoes the request id when the line yielded one: the line parses as one object with one member,
whatever its name, that member's value is an object, the member names of both objects are text, and the value
holds `request_id` once, as a string of 1 to 128 bytes. A line of an operation that a later build defines,
within this version or a later one, thus yields its request id. Otherwise the refusal carries no request id, and
no client can pair it:

```json
{"request_id":"r-7","refusal":"malformed_request"}
{"refusal":"malformed_request"}
```

A request id is 1 to 128 bytes and is never reused by a client within one gateway process; a client that reuses
one is at fault, and the provider answers that request as any other. The answer carries the decoded id byte for
byte, though its escaping on the line may differ. It pairs answers and nothing else: it is no idempotency key. Version 1
defines no write for one to guard, and in version 2 a `write` of `memory` carries an identity of its own, `write_id`.

A deadline is a budget of work in milliseconds. The provider's budget starts when it takes the request's line up,
read to its end, the line feed or the end of input, and decoding and the checks spend it; the client's clock starts
when it hands the line to be written, as the client rules give. The gateway works one
request at a time, so a line can wait behind another before the provider takes it up: that wait counts against the
client's clock and not the provider's budget, and a client that needs its whole deadline sends one request at a
time. A provider that can tell how long a line waited may answer it `unavailable` with no work where it waited
longer than its deadline and the client's grace: a client that keeps the client rules has given that line up. The
provider counts that wait from its own read of the line or later, on a clock that leaves out the time the machine is
suspended, so the wait it counts is never longer than the client's; a provider with no such clock sheds no line. The
provider's budget and the client's wait are counted on an elapsed clock that setting the date does not
move; the expiry rule alone reads the system clock, once, at the instant the provider's budget starts. Version 3
adds the readings of that clock that date the parts of an `offer`, as the section on [Capture](#capture) gives.

The deadline ends no check: a request that fails a check answers `malformed_request` or `denied` however much of
its budget is spent, and so does an `offer` that [Capture](#capture) answers `denied` or refuses with `unsupported_use`
for the `source` of a part or for the lack of one. A request that passes the checks with its budget spent reads no
record and answers as the deadline rules below give, `unavailable` since it read no page.

## Bind

The host sends Bind to each gateway it starts, until one Bind is bound. Bind names the workspace, the principal
and the host's session, lists what the host allows, and returns a handle that names the binding.

### Bind's request

The fields of Bind's request stay the same in every version of the contract.

| Field | Type | Bounds | Required |
| --- | --- | --- | --- |
| `request_id` | string | 1 to 128 bytes | yes |
| `versions` | list of integers | 1 to 16 distinct entries, each a positive integer below 2^32 | yes |
| `workspace` | string | 1 to 256 bytes | yes |
| `principal` | string | 1 to 256 bytes | yes |
| `host_session` | string | 1 to 256 bytes | yes |
| `sources` | list of strings | 1 to 16 distinct source names | yes |
| `operations` | list of strings | 1 to 16 distinct words | yes |
| `directory` | string | an absolute path of at most 4,096 bytes that starts with `/` and holds no NUL | no |
| `existing_project` | boolean | `true` maps the workspace and needs `directory`; `false` reads as absent | no |

A source name and an operation word are each 1 to 64 bytes of lower-case ASCII letters, digits and `_`. The
contract defines two sources by name: `memory`, the memory of Bind's own workspace that the daemon keeps, and
`host_records`, the records of its own that the host sends in a Find's `candidates`, of which the provider keeps
nothing; a build serves `host_records` only where its capabilities list it, as the section on records the host owns
gives. Under version 2
every other source name in Bind's `sources` is an alias: a name the host chooses, from which a provider derives nothing,
which Bind does not check against any workspace, and which is a source of memory once a `reach` has mapped it to one. A
name that only begins as one of the contract's does, such as `host_team`, is an alias too. Version 3 defines a third
source by name, `host_references`: the references to records of its own that the
host hands in by a `write` of the form `refer`, of which the provider keeps what the paragraph on retention classes
under [Read-only](#read-only) gives. Its capability lists `find` and `write`, the class `reference` and no
`candidates`, and under version 3 the name is no alias. What a provider keeps
of a source is the source's retention class. Under version 2 a capability can name it: `durable` for `memory`, whose
records the daemon keeps, and `transient` for `host_records`, of which the provider keeps nothing. No capability lists
an alias, and a mapped alias has the retention class of `memory`. Version 1 defines the operations `find` and `read`.
Version 2 defines `reach`, `end` and `write` as well; a host that will send a `reach` or an `end`, or send or forward a
`write`, lists the word in Bind's `operations`. Version 2 names `capture`, `select`, `summarize`, `edit` and `infer`
too. A host lists each of the first four that it turns on for this binding. It lists `infer` where it allows the
provider to hand this binding model work, which the host then runs on a model of its own; `infer` is no request, and no
capability lists it.

- `versions` lists the contract versions the host supports.
- `workspace` is a stable id the host chooses for the workspace. Two Binds with one workspace id and no statement
  reach one workspace's memory. A host names a project of its own by the workspace id alone, without the statement.
  Two Binds with different ids that no statement maps share nothing but the memory that
  a `reach` of either maps, whatever else they hold in common, under the condition that the paragraph below on a
  workspace that no statement maps gives; Binds whose statements map one existing project reach that project's memory,
  whatever their workspace ids. A
  binding made while memory is turned off, or while the daemon cannot read an existing configuration file whole and
  holds no whole version of it, reaches no memory, as this section gives below.
- `principal` names who the binding acts for; it is returned in the binding's scope. A host that lists version 2 puts
  no NUL (U+0000) in it: a build may answer such a Bind `malformed_request`, as the section on what the default
  branch's build serves gives for that build.
- `host_session` names the host's own session. The gateway derives its session with the daemon from the
  workspace, the principal and the host session, so two Binds that differ in any of the three get different
  sessions. A host that lists `capture` keeps this name over its own restarts, or each name under which an `offer` was
  `accepted`, and binds under each again: no binding of another name is handed the parts, and no answer to one tells that
  they wait. An `idle` does not free a name: it can come while a piece of another host session is out.
- `workspace`, `principal` and `host_session` are each compared byte for byte as decoded values, without normalization,
  trimming or folding letter case. A bound answer's `scope` returns the same decoded `workspace` and `principal` values.
- `sources` and `operations` list what the host allows this binding; step 4 of the check order gives what a Find
  or Read outside them answers. A source or an operation word the build does not serve is allowed here and served
  nowhere, so a host of a later version can bind to an earlier build with the words it knows.
- `directory` without `existing_project` tells where the host's session runs and identifies nothing: no build
  derives an identity, a scope or the visibility of a record from it, and nothing of it is sent to the daemon.
- `existing_project: true` states that the workspace is the existing project at `directory`. A host sends the
  statement only for a project in which the product's own integrations are used. This statement alone
  maps a workspace to an existing project, and with it the directory names which one: the project that the Bind
  algorithm below selects, the nearest directory at or above it that holds a `.git` entry, or the directory's real
  path itself where none does, which is the project
  that the product's explicit memory tools use for a session started there under that same spelling of the
  directory, where the gateway and the daemon see one file system, as the paragraph on the host's duty gives.
  Memory that an integration captured under another root is not reached by it. Where the
  configuration that the daemon reads for that project, the user's or the project's own, sets `memory.enabled` to `false` when the binding is made, the
  binding reaches none of the project's memory: Bind binds the project as any other, a Find of `memory` reports
  `complete` with no result and a Read answers `missing`, the answers of a project that holds no memory, unless a
  check, the deadline rules or a lost daemon answers first. No answer tells whether the project holds memory; the
  provider reads no record for such a binding, so the time of an answer depends on nothing that the project or the
  store holds, and it may tell that memory is turned off. Here and wherever this document names
  the setting, a `memory.enabled` that is no boolean and a `memory` that is no object, `null` among them, count as
  `memory.enabled` set to `false`. In a build made from a revision that holds this sentence, a value that is
  `false` or no boolean counts as `memory.enabled` set to `false`, also beside a `memory.enabled` that is
  `true`, here and wherever this document names the setting, under each of these keys of the user's file or the
  project's own: `enabled` at the top level, which is the product's own switch; `memory.enabled` written as one
  key at the top level; and `enabled` inside a top-level `memory`. The names are compared without letter case,
  and `enabled` with or without its last letter. A `true` sets nothing under any of them but the setting itself.
  A top-level `memory` in other letters that holds anything but an object, `true` among them, counts as
  `memory.enabled` set to `false` too. Of these the pinned build of release 1 follows the setting itself alone,
  `enabled` inside `memory` in exactly these letters. The configuration is read when the binding is made and at
  no later time, and holds for the binding's life: a binding made while memory was on reaches the project's memory
  until it ends, also after memory is turned off, and a binding made while memory was off reaches none until it
  ends, also after memory is turned on. On builds that support it, the operator's archive described under Deployment
  withholds that workspace's memory from an existing binding until restore; it does not change the configuration read
  for that source. Where the daemon cannot read one of these files whole when the binding
  is made, because the file is empty, cut short or malformed, holds a JSON value that is no object, is no UTF-8
  text, is over 1 MiB or is no regular file, because its reading is refused, or because the project's own file
  is itself a symbolic link to an existing file, which the daemon follows for the user's file and does not
  follow for the project's own, the last whole version of that file that the daemon holds stands in its place.
  Where the daemon holds none, as after its start or where the version that it holds was read under the
  configuration's other filename, `eidnara.json` beside `eidnara.jsonc`, the binding reaches none of the
  project's memory until it ends, also where the file never turned memory off, and it answers as a binding made
  while memory was off. Where the daemon reads a file whole and refuses it for another of its settings, the last
  version that it accepted and still holds stands in its place, and a `false` in either version turns memory
  off; where it holds none, a `false` in the refused file does. A file whose absence the daemon
  cannot establish, because its path or its link's target cannot be looked up, counts as one that the daemon
  cannot read whole; a `false` that the `eidnara.json` beside it sets still holds. Where the user's file or the
  project's own is a symbolic link whose target is absent, that file counts as absent. Where a file is absent
  whose last whole version, as the daemon holds it, turned memory
  off, the daemon looks for it once more after a short wait, so that a save that replaces the file is not taken
  for its removal; a file that is still absent then counts as removed and sets nothing, unless the daemon cannot
  yet tell its removal from such a save, in which case that version still withholds the project's memory from
  this binding. No answer tells a host that a file could not be read whole; the daemon's log tells whether it is
  the user's file or the project's, and a host that is to reach the memory again has the file repaired, ends the
  gateway and binds a new one. No answer tells a host of the change, and a host that is to follow it ends the
  gateway and binds a new one. A host that maps a session it already started passes the working directory that
  session reports, not the spelling it started it with: a
  change of directory to a spelling with a link followed by `..` lands in the parent of the link's target. At
  Bind, the provider folds each `.` and `..`
  component out of the directory's spelling, so that `link/..` names the directory that holds the link, then
  resolves the real path of the result once and takes the nearest directory at or above it that holds an entry
  named `.git` that exists once symbolic links are followed, of any kind, or the real path itself where none does;
  a lookup of the entry that fails, or a link whose target is absent, reads as no entry, as the integrations read
  it; the binding reaches the memory of the project at that root, under the identity the project already has. A
  directory inside a checkout thus reaches the project of the innermost checkout that holds it, a nested clone or
  a submodule among them. A directory that does not resolve, one whose real path is no directory, and one whose
  real path, with every link followed, is not UTF-8 are refused with `directory_unresolved`: the integrations read
  a path that is not UTF-8 with each invalid part replaced and could name another project root. The provider
  resolves the directory once more when its route to the daemon stands, and refuses with `directory_unresolved`
  where the project root differs from the one it resolved first: the directory did not stand still while Bind
  resolved it. A statement with no `directory` is refused with `malformed_request`. `existing_project: false`
  reads as absent: no mapping.
- A mapped Bind is also refused with `directory_unresolved` where the directory's real path is the real path of
  the home directory of the user the gateway runs as, or where the project root found from it is that home
  directory: a directory under the home directory with no `.git` nearer than one in the home directory itself.
  The home directory is the one `HOME` names where it is set and not empty, and else the one the user's account
  entry names, as the integrations find it; where that names no directory that resolves, no directory is refused
  as the home directory. The home directory is no project of the contract in release
  1, and a project whose root lies above it is reached by a Bind that maps that root. A host refused this way
  binds the workspace without the statement, under the workspace's own identity, and reaches no existing project.
- The two members carry authority together: a binding with the statement reaches whatever existing project the
  named directory lies in. A host sets the directory and the statement from its own trusted configuration,
  never from a tool caller's input, and a host that maps a directory makes it and its ancestors searchable by the
  user the provider runs as. Until Bind answers, a host that maps a directory keeps under users it trusts every
  lookup that can change the project root Bind selects: each component of the directory's path and its ancestors up
  to the root, the target of each link on that path, and each `.git` entry the search examines, with its link's
  target where the entry is a link. The provider and the daemon each resolve the path, and the binding names the
  project that the path names while it stands still and where the gateway and the daemon see one file system; a
  host that cannot ensure that maps no directory, and its unmapped workspaces are apart from every project and from
  each other only where the next paragraph's condition holds.

A workspace that no statement maps gets an identity of its own, a function of its workspace id alone that no
directory produces. A workspace's identity is opaque to a host. Where the daemon sees the kernel's process file
system at `/proc`, or nothing at `/proc/eidnara-workspace`, its memory is apart from every other workspace and from
every project. While anything stands at `/proc/eidnara-workspace` in the gateway's view of the file
system, which is all the check covers, a directory, a file or a link, such a Bind is refused with
`reserved_path_present`, because a directory there could take the identity of a workspace; where `/proc` is the
kernel's process file system nothing can stand at that path, and the refusal does not occur. The user's
configuration that the daemon reads covers such a workspace as it covers a project: where it sets `memory.enabled`
to `false` when the binding is made, the binding reaches none of the workspace's memory until it ends, and it
answers as the bullet on `existing_project` states of a project whose memory is turned off. What that bullet states
of a file that the daemon cannot read whole, or that is absent, holds here for the user's file.

### Bind's answer

A bound answer:

| Field | Type | Bounds and meaning | Required |
| --- | --- | --- | --- |
| `request_id` | string | the request's id | yes |
| `version` | integer | one of the request's `versions`: the contract version of this binding | yes |
| `handle` | string | 1 to 128 bytes that name the binding | yes |
| `capabilities` | list of objects | what the build serves, below | yes |
| `unsupported` | list of objects | operations that the binding does not serve though the request and the capabilities both list them, each with a reason, below; sent under version 2 alone and left out where empty | no |
| `scope` | object | `workspace` and `principal`, two strings as Bind named them | yes |

`version` is the highest version that both the request's `versions` and the build's served versions list. Every
provider keeps this rule, and the crate's `choose_version` is its reference implementation, so a host that offers
only versions the build does not serve gets no handle. A build stops serving a version only by leaving it out of
its served versions, which a host sees as `unsupported_version` with the list.

Each capability is an object:

| Field | Type | Bounds and meaning | Required |
| --- | --- | --- | --- |
| `source` | string | a source name | yes |
| `operations` | list of strings | the operation words the build serves for the source | yes |
| `candidates` | boolean | `true` where a Find of the source takes host-supplied candidates; else left out | no |
| `retention` | string | the source's retention class: `durable`, `reference` or `transient`; under version 2 alone, and left out by a build that names none | no |

The build lists every source and operation it serves, whatever the request allowed. The binding serves what both
the request and the capabilities list, and answers `denied` to the rest, as step 4 of the check order gives. Version 2
makes four exceptions. No capability lists an alias: the binding serves a mapped alias for each of `find` and `read`
that Bind's `operations` lists and the build's capability for `memory` lists, whether or not Bind's `sources` lists
`memory`. No capability lists `reach` or `end`: a build that binds version 2 serves each to a binding whose
`operations` lists it. A build that serves `write` of `memory` lists it among the operations of `memory` for every
binding, even one of version 1. A build that serves `host_references` lists it for every binding of version 3, and
for none of version 1 or 2. A binding serves a `write` only under version 2, for the source and form that pass
step 4. A build that serves `capture`, `select`, `summarize` or `edit` lists the word among the operations of `memory`
for every binding, as it lists `write`. A build that serves `capture` from version 3 on alone serves it on no binding of
version 1 or 2: it lists the word for every binding of version 3 and for none of those. A binding serves `capture` only under version 2, where Bind's `operations` lists
`capture` and its `sources` lists `memory`, and never for an alias. Where capture is turned off, a `capture` under such
a binding that is refused on that account answers `denied` all the same, as the section on Capture gives, and no
member of Bind's answer says so.
The fourth exception is `unsupported`. A bound
answer of version 2 may hold it: a list of objects, each with `operation`, a word that Bind's `operations` listed, and
`reason`, a word. The binding does not serve an operation that the list names, though the request and the capabilities
both list it, and the list names an operation once. `needs_inference` says that the operation needs model work and that
Bind's `operations` did not list `infer`; it is decided from Bind's `operations` and the build's capabilities alone,
and the provider does that work on no model of its own. The word names that one want: a binding whose `sources` lists
no `memory` is served no `capture` with `infer` either, and `unsupported` does not say so. `capture` and `summarize`
need model work, and `select` and `edit` do not. A client reads an unknown reason as not served.

A retention class is the build's statement of what it keeps of a source. A host reads it in Bind's answer before it
sends anything under the source; no request carries a class, and a request with a member that states one is refused
with `malformed_request`.

The binding's `scope` is an object that names the workspace and the principal; the `scope` of a record's
provenance, under Read, is a word. The two share a name and nothing else.

Under version 2 a Find result that carries `provenance` carries that scope word in it too.

A refused answer:

| Field | Type | Bounds and meaning | Required |
| --- | --- | --- | --- |
| `request_id` | string | the request's id | when the line yielded one |
| `refusal` | string | one of the seven words below | yes |
| `versions` | list of integers | 1 to 16 entries: the versions the build serves | with `unsupported_version` alone |

A Bind answer line that holds a string `refusal` is a refusal, whatever else it holds: a client reads it from its
`request_id`, its `refusal` and its `versions` alone, and `versions` that do not decode read as absent: a value that
is no list, a list with no entry or with more than 16, or a list with one entry that is no whole number from 0 to
2^32-1, gives no version at all, since a client drops no single entry. Those three are the line's defined members, and
their own rules answer first: one of them that appears twice, a `request_id` that is not a string, or a `refusal` that
is not a string makes the line undecodable.
Every other member of such a line is passed over as an unknown member is, also where it appears twice or its value has
not the form its field asks for. Its name is still read as text: a name that holds a `\u` escape of a surrogate
outside a pair makes the line undecodable.

Bind refuses with one word of a closed list, checked in the table's order, so the first that applies answers. The
list is closed in this sense: a build of release 1 refuses Bind with one of these seven words and no other; a later
build of version 1 may add a word, which a client reads as an unknown refusal, not retryable, as the section on
evolution gives.

| Refusal | When |
| --- | --- |
| `malformed_request` | the request fails its shape or its ranges |
| `already_bound` | this gateway already holds a binding, or held one that an `end` has ended |
| `unsupported_version` | the request's versions and the build's share none |
| `directory_unresolved` | the statement maps the workspace, and the directory does not resolve to a project the gateway may bind: its path does not resolve, its real path is no directory or is not UTF-8, its real path or its project root is the home directory's real path, or, once the route to the daemon stands, its project root differs from the one resolved first |
| `reserved_path_present` | the workspace is unmapped, and anything stands at `/proc/eidnara-workspace` |
| `daemon_unreachable` | the gateway cannot reach a running daemon, or a running daemon did not open the route, or, except in release 1, the gateway found the running daemon to be of another build and asked it for no route |
| `daemon_busy` | a running daemon answered the gateway and gave it no connection; in release 1, as a rule, because every connection of the daemon is in use; in release 1 also where the gateway's own process fails to set up the connection the daemon granted, unless that setup runs past the time limit of the connect, which answers `daemon_unreachable` |

A gateway process holds one binding. A second Bind is refused with `already_bound` and leaves the first binding
serving. A gateway whose binding an `end` has ended takes no further binding: a Bind behind it is refused with
`already_bound` too. A refused Bind leaves an unbound gateway unbound and open to another Bind. A handle is valid in the
gateway process that issued it and nowhere else. A provider draws a handle's 256 bits from the operating system's
random source, independent of Bind's inputs.

Bind carries no deadline, and the contract promises no bound on its time. A client bounds its own wait for Bind's
answer, and at that bound it ends the gateway and starts a new one. For the release 1 pinned build, allow for up to
37.06 s of staged waits as described in [What a build of release 1 serves](#what-a-build-of-release-1-serves), plus the
time for the gateway's two identity resolutions where needed. This is not an end-to-end bound; the reference client
waits 60 s.

```json
{"bind":{"request_id":"b-1","versions":[1],"workspace":"ws-7","principal":"p-1","host_session":"s-3","sources":["memory"],"operations":["find","read"]}}
{"request_id":"b-1","version":1,"handle":"9c1f…","capabilities":[{"source":"memory","operations":["find","read"]}],"scope":{"workspace":"ws-7","principal":"p-1"}}
```

The answer shown is that of the pinned build of release 1; the section
[What the default branch's build serves](#what-the-default-branchs-build-serves) names what a later build lists.

## Reach

`reach` is version 2's request by which the host maps aliases of its Bind to workspaces. The host alone sends it, behind
Bind, on a binding of version 2 whose Bind listed `reach` among its `operations`. It takes effect once for a binding:
it maps all of its entries in one step or none, and a binding that a `reach` has mapped takes no second one. An alias
that this `reach` left out stays unmapped for the binding's life.

| Field | Type | Bounds | Required |
| --- | --- | --- | --- |
| `request_id` | string | 1 to 128 bytes | yes |
| `handle` | string | 1 to 128 bytes | yes |
| `sources` | list of objects | 1 to 16 entries, below | yes |

Each entry is an object:

| Field | Type | Bounds | Required |
| --- | --- | --- | --- |
| `source` | string | an alias; neither `memory` nor `host_records`, and no two entries name one | yes |
| `workspace` | string | 1 to 256 bytes | yes |
| `directory` | string | an absolute path of at most 4,096 bytes that starts with `/` and holds no NUL | no |
| `existing_project` | boolean | `true` maps the workspace and needs `directory`; `false` reads as absent | no |

An entry names the workspace whose memory its alias reaches, under Bind's rules for `workspace`, `directory` and
`existing_project`. For an entry that maps a directory, the host keeps the lookups under users it trusts as in Bind,
until this `reach` answers or the gateway ends. Under version 3 `host_references` is a name of the contract's and no
alias: an entry that holds it passes the ranges, and its `reach` answers `denied`. The principal and the host session are
Bind's. One memory is reached under one source name: a `reach` is refused with `malformed_request` where two entries, or an entry and Bind, hold one
`workspace` with no statement, or statements that map one existing project.

What the section on Bind says of memory that is turned off, and of a configuration file that cannot be read whole, holds
for each alias alone. The configuration of its workspace is read when `reach` maps it and at no later time, and holds
for the binding's life. An alias that reaches no memory for that reason answers as `memory` does on such a binding: a
Find reports `complete` with no result, and a Read answers `missing`. The answer `reached` tells nothing of it.

Every answer holds `request_id`, when the line yielded one, and either `outcome`, which is `reached` or `denied`, or
`refusal`.

- `reached`: every entry is mapped, and each alias it named is a source of memory from this answer on.
- `denied`: the binding does not allow this `reach`, as the check order gives. It maps nothing, and what an earlier
  `reach` mapped stands.
- A refusal: `malformed_request`, or one of Bind's words `directory_unresolved`, `reserved_path_present`,
  `daemon_unreachable` and `daemon_busy`, with Bind's meaning. It maps nothing.

Only the answer `reached` spends the binding's one `reach`. So a host that has had no `reached` on a binding, and
`denied` or a refusal for each `reach` it sent, may send it another `reach`, with a new `request_id`, and one that has
had it may not.

As Bind, `reach` carries no deadline, and the contract promises no bound on its time. A client bounds its own wait for
the answer, and at that bound, since it cannot tell whether the `reach` took effect, it ends the gateway and starts a
new one.

Where the provider loses its way to the memory of one alias and keeps the others, a Find reports that source
`unavailable` and a Read of it answers `unavailable`, while the binding's other sources serve on. No further `reach`
repairs it: a host that needs the source again binds a new gateway. A store that is lost stays under the coverage rule.

The binding of this example is of version 2, and its Bind listed `team` and `shop` among its `sources` and `reach`
among its `operations`:

```json
{"reach":{"request_id":"h-1","handle":"5e0b…","sources":[{"source":"team","workspace":"ws-9"},{"source":"shop","workspace":"ws-4","directory":"/srv/shop","existing_project":true}]}}
{"request_id":"h-1","outcome":"reached"}
```

## End

`end` is version 2's request by which the host ends a binding, or one source of it other than `memory` and
`host_records`. The host alone sends it, on a binding of version 2 whose Bind listed `end` among its `operations`. It
reads no record and changes none.

| Field | Type | Bounds | Required |
| --- | --- | --- | --- |
| `request_id` | string | 1 to 128 bytes | yes |
| `handle` | string | 1 to 128 bytes | yes |
| `source` | string | a source name; neither `memory` nor `host_records` | no |

With `source`, `end` ends that source for the binding. From the take-up of the line the binding does not reach it: a
Find reports it `denied`, a Read of it answers `denied`, and no `reach` maps it. Where this document speaks of an
alias that a `reach` has mapped, it means one that no `end` has ended. Except for the rule on the `source` of a part of
`assistant` in [Capture](#capture), the binding's other sources answer as on a binding that never reached the ended
one. An `end` of `host_references` retires no reference.

Without `source`, `end` ends the binding. The handle then names no binding: each later request that passes its shape
and ranges and holds the handle answers `denied`, as one that holds a handle no gateway issued. The gateway takes no
other binding, and refuses each later well-formed Bind with `already_bound`.

No `end` ends `host_records` alone: a host that is to stop serving it forwards no Find that names it, or ends the
binding.

Every answer holds `request_id`, when the line yielded one, and either `outcome`, which is `ended` or `denied`, or
`refusal` (`malformed_request`).

- `ended`: with `source`, the binding does not reach that source, whatever stood under the name before: an alias that
  was mapped, one that was not, one already ended, or a name that Bind did not list. The answer is the same for each.
  Without `source`, the binding is ended.
  Where an `end` that the binding allows names another source name than the one the host meant to end, neither `memory`
  nor `host_records`, it answers `ended` and leaves the intended alias unchanged. Where Bind's `operations` and the
  build's capability for `memory` both list `find`, the host can check an alias it mapped by sending a Find on the same
  binding for that alias alone, as Bind's `sources` listed it: it takes no result from the answer, and `denied` in that
  alias's report confirms only that the binding does not now reach it.
- `denied`: the handle is unknown, as it is before Bind and behind an `end` of the binding, or the binding is of
  version 1, or its Bind did not list `end`. Nothing is ended, and the answer does not say which case it was.

An `end` is final. No request maps an ended alias again, and none is served under an ended binding; a host that grants
again starts a new gateway. Sent again while the binding stands, an `end` with a `source` answers `ended` and changes
nothing; an `end` without one answers `ended` once and `denied` from then on.

The gateway takes an `end` up in its turn. A line that the host wrote ahead of it is answered under the binding as it
stood, and its answer may hold records of the source; a line written behind it is answered as above. The provider
decides the answer from the binding alone and waits on no call to the daemon for it. As Bind, `end` carries no
deadline, and the contract promises no bound on the time the line waits ahead of its take-up. A host that cannot wait
ends the gateway's process, which ends the binding at once; closing the gateway's input does not, since the gateway
still answers every line written ahead of the close, those it has not yet taken up among them, unless it ends early.
A host that then waits for the gateway's exit reads the output to its end or closes it.

The provider releases what the ended source held behind the answer, and the next line can wait for that release. Where
the provider cannot release an ended source within its own bound, it may end the gateway; the client rule on the end
of the output then holds. Where the output ends ahead of the answer, as it can where a Find or a Read ahead of the
`end` found the daemon lost, the `end` has no answer, and the binding is gone with the gateway.

`end` ends what one gateway holds. Another gateway that reaches the same workspace serves it until its own `end`, or
until it ends. So a host that takes a workspace from a principal sends `end` to each gateway that reaches it for that
principal, or ends that gateway.
No answer lists the bindings that stand, so the host keeps its own record: for each gateway it started, the principal
and the workspace or existing project that its Bind named, those that its `reach` mapped under each alias, and what the
host has ended. Where that record is lost, a stop of the daemon ends the bindings of every host on that data root in
the builds of this product: a gateway of theirs does not connect again, also where a daemon runs anew, and it ends
when it finds the loss.

A build of release 1 refuses the line with `malformed_request` and the request id the line yields, and its binding
serves on; there the host ends the gateway instead. On a binding of version 1 the host cancels each pending Find and
Read as it begins to end the gateway, so that an answer that arrives later is dropped, as the client rules give.

In this example the handle names a binding of version 2 whose Bind listed `end` and the alias `team`:

```json
{"end":{"request_id":"h-2","handle":"4be0…","source":"team"}}
{"request_id":"h-2","outcome":"ended"}
```

### What the host holds under an ended source

From the instant it writes an `end`, or begins to end a gateway in order to take a source or the binding from its
principal, the host takes no result, key, revision or text of that handle and source from any answer, the answer to a
line it wrote ahead of that instant among them; where the `end` names no `source`, or the gateway is ended to take the
binding, none under the handle. The host drops every key, revision and text it holds under the affected source or
handle no later than the first of these: the answer to `end`, a `denied` for the affected source or handle, the end of
the gateway's output, or the end of its own wait for the answer. Where it ends the gateway with no `end` sent, it drops
them as it begins. If its wait expires without an answer, it ends the gateway. Nothing lifts the rule for that handle.

The contract sends no notice when a record is corrected, retired or hidden, and promises no bound on how far held text
lags the store. Only a Read that answers `content` confirms the text as current at the revision and in the state it
read. No other outcome or missing answer confirms held text as current.

No request takes back text the host already passed on or text the product already delivered to a session outside this
contract.

An `end` takes back no part that was handed in ahead of it, no lease given ahead of it and no record that a `capture`
stored, and no request withdraws a part. While such a part waits, any binding of the same store, the same `workspace` id
mapped alike, the same principal and host session can be given work on it, this one too where it stands. An `output`
that the provider cannot use, `refused`, `cancelled` and `failed` can each leave the part waiting, and `taken` does not
say which. [Deployment](#deployment) describes two acts of an operator: the erase of a stored record, which names the
principal it was kept for, and the delete of a workspace's memory, which takes the waiting parts too.

## Find

Find searches the requested sources for records that match a query and answers their keys in rank order, with
one report for each source.

### Find's request

| Field | Type | Bounds | Required |
| --- | --- | --- | --- |
| `request_id` | string | 1 to 128 bytes | yes |
| `handle` | string | 1 to 128 bytes | yes |
| `query` | string | 0 to 4,096 bytes | yes |
| `sources` | list of strings | 1 to 16 distinct source names | yes |
| `limit` | integer | 1 to 32 | yes |
| `deadline_ms` | integer | 1 to 5,000 | yes |
| `candidates` | list of objects | 0 to 1,024 entries, below | no |

Find holds no field for a project, a user or a harness. A body that holds one, or any other field the table does
not list, is refused with `malformed_request`.

### Records the host owns

For a source the host owns, Find carries the records themselves in `candidates`. Each entry is an object:

| Field | Type | Bounds | Required |
| --- | --- | --- | --- |
| `source` | string | one of the request's `sources` | yes |
| `key` | string | 1 to 512 bytes | yes |
| `revision` | integer | 0 to 2^53-1 | yes |
| `fields` | list of strings | 0 to 16 entries of at most 4,096 bytes together | yes |

No two entries share a source and a key. The provider ranks those entries against the query by their `fields`
and keeps nothing: no candidate, field or result enters a log, a file or a store. Nor does a digest of one. In a Find
whose sources all take candidates, the results, their count and their positions come from the request alone where the
provider returns the candidates' results at all, which the binding check, the deadline rules and the store's state
decide, as the next sentences give; in a Find that also names other sources, their records share the one ranked list
and limit, so how many entries appear and where can depend on them. A source that takes candidates reports, when
searched, `complete` and `current` unless the deadline rules apply or the provider sees its store lost, where the
coverage rule's sentence on a lost store answers `unavailable`; one refused at the binding check reports `denied`.
`complete` for such a source speaks of the candidates of this request alone: it says nothing of a record that the host
did not send, and nothing of the system the host took the candidates from. The setting that turns memory off does not
reach `host_records`: a binding that reaches no memory, because memory is turned off or because a configuration file
cannot be read whole, as the section on Bind gives, answers a Find of `host_records` as any other binding does. The
setting reaches `host_references`: under a binding that reaches no memory a `refer` and a `retire` answer `denied`, and
a Find of the source finds nothing. A
source that takes candidates and has no entry in the list answers no results, and an absent `candidates` member is no
candidates. So `complete` beside either says that the request carried nothing to rank, and not that the host owns no such
record. No answer tells that the host's own look-up of its records failed: a host that has no candidates for that reason
can leave the source out of the Find, which then reports nothing of it, or send no Find where it would ask no other
source, and says itself that its records were not searched.

The contract defines one such source, `host_records`, one fixed name for every host: a host that keeps several kinds
of records tells them apart in its keys. A build that serves it lists it in Bind's capabilities with the operation
`find` alone and `candidates: true`, so a Read of it answers `denied`. A candidate's key and revision are the host's
own, and a result returns both as they were sent: the host rereads a selected record through its own access and
compares that record's revision with the result's.

A host sends as candidates of a reader's Find only records that this reader may read, by its own check ahead of that
Find: the provider cannot tell a record that the reader may not read from any other, and a result that the host takes out
behind the answer has held a place at `limit`. It shows a reader no result of `host_records` before its own fetch of the
record has passed for that reader; a fetch that got no usable answer has not passed, and does not say that the record is
gone. Where its fetch took a result out of an answer that held `limit` results, another match can have lost its place to
that result: the host sends a new Find with the candidates that its check then passes, a bounded number of times of its
own choosing, until each result of `host_records` passes, or it takes what passed for a list that may lack a match.

No capability lists `read` for `host_references`, so a Read of it answers `denied`, also for a reference that lies past
the scan bound. A host hands a record in for a
principal whenever that principal comes to be able to read it, at the record's creation, at a grant and at a grant
behind a `retire`, and hands it in again, at a higher `order`, when a field that it handed in no longer holds or is no
longer one that the host permits; the fields of a later hand-in take the place of the earlier ones. A new revision alone
asks for no new `refer`, because the host's own fetch reads the current one. A reference outlives the gateway and the
binding it was handed in on for as long as the store stands, unless the host retires it or an operator deletes the
workspace's memory, so a new Bind on that store calls for no hand-in of it. A host shows a reader no result of
a `reference` source before its own fetch of the record has passed for that reader. It retires the reference when the
record is deleted or the principal's access ends, and also where its fetch shows either, before it asks again. It sends
each such `retire` ahead of an `end` of the source or of the binding and ahead of the gateway's end, since neither
retires a reference and behind either the binding takes no `retire`. A `retire` is settled by an answer `written` or
`missing`, and by a `changed` where the host wants the reference that stands; behind any other `changed` the host still
owes a `retire`, a new one, as the caller's action for `changed` gives; and a `retire` whose outcome is unknown is no
longer owed once a newer `refer` of its key has been answered `written`, `changed` or `missing`, as the action for
`unavailable` gives. Where it has to end the source, the binding or the gateway before every `retire` is settled, or has
ended it, it sends the `retire`s still owed on a new gateway bound to the same store, workspace identity and principal,
as the caller's action for `changed`, `denied` and `unavailable` gives; until then its own fetch keeps each such result
from the reader. The rule
on what the host holds under an ended source does not reach the host's own list of the keys it handed in. Where
a `refer` of its key has an unknown outcome, the [caller's action for `unavailable`](#the-callers-action-for-each-word)
says what to resend and when to defer the `retire`. Until the host retires it, a dead reference can still match and take
a place at `limit`. Where its fetch took a result out and the host retired the reference for it, the host asks the same
Find again once those `retire`s are settled, a bounded number of times of its own choosing, until a Find's results all
pass or it returns none. A reference is
found under the principal it was handed in for, in that workspace, and under no
other. A host may hand in a reference under a principal that names a group of readers, on a binding that lists
`host_references` alone; it sends a reader's Find on such a binding only while its own check says that the reader
belongs to the group, and still shows no result before its own fetch has passed for that reader.

A source takes candidates only where Bind's capabilities list `candidates: true` for it. A Find that carries the
`candidates` member, an empty list among them, is refused with `malformed_request` at the ranges step, before its
handle is weighed, where an entry names a source without that capability or where none of the Find's `sources`
has it, since a client sends a later field only where Bind listed its capability. No build of release 1 lists that
capability, so release 1 refuses every Find that carries the member, an empty list among them.

A later build that keeps an index of a host's records treats the index as a disposable copy: after a restart it
reconciles the copy for records that changed or were deleted, and it reports `stale` for a source while the copy
is behind the source's records that are visible to the binding, except to a Find in whose query it finds no term,
which reads no record and reports as the rule "No term" under what Find promises gives. This rule is for a source that a
later build serves from an index of the host's records, and neither `host_records` nor `host_references` is one:
`host_records` ranks only the candidates of the Find and never reports `stale`, and `host_references` ranks the
references that stand in the provider's store and reports as the next paragraph gives.

A `reference` source reports `stale` wherever a term was searched: the provider is not told what the host's records
are. No request of this contract lists all the references that stand, and no answer says whether they agree with the
host's records. While the store stands as the host left it, the host keeps them level from its own list of the keys it
handed in and from its own access to the records, after a restart as at any other time. For a query in which the
provider finds no term it reports
`complete` and `current`, as the rule "No term" gives.
`complete` for it speaks of the references that stand for the binding's principal; a Find on a binding that reaches no
memory names none of them. It says nothing of the host's records. A candidate of `host_records` and a reference of
`host_references` under one key are two records: a Find that names both sources ranks each by itself, both can be
results, and each result takes a place at `limit`.

### Find's answer

A found answer:

| Field | Type | Bounds and meaning | Required |
| --- | --- | --- | --- |
| `request_id` | string | the request's id | yes |
| `results` | list of objects | 0 to `limit` results, in rank order | yes |
| `sources` | list of objects | one report for each requested source, in the request's order | yes |

A refused answer holds `request_id`, when the line yielded one, and `refusal`: `malformed_request`.

Each result is an object:

| Field | Type | Bounds and meaning | Required |
| --- | --- | --- | --- |
| `source` | string | one of the request's sources | yes |
| `key` | string | 1 to 512 bytes | yes |
| `revision` | integer | 0 to 2^53-1: the record's revision as it was ranked | yes |
| `label` | string | a label word, below; left out for a record with no caution, but for the case the paragraph on `label` gives | no |
| `provenance` | object | the members `scope`, `author` and `applies_to` of Read's `provenance`, by the rules given there, and none of its others | under version 2 alone |

A result of `host_records` carries no `provenance`, also under version 2, since the provider keeps nothing of a
candidate and states nothing of it. A result of `host_references` carries the key and the revision as handed in, no
`label` and no `provenance`.

Each source report is an object:

| Field | Type | Bounds and meaning | Required |
| --- | --- | --- | --- |
| `source` | string | the requested source | yes |
| `outcome` | string | an outcome word, below | yes |
| `gap` | string | a gap word, below | with `partial` |
| `freshness` | string | `current` or `stale` | with `complete` and `partial` |

`gap` and `freshness` are required where the table gives them: a report of this version that lacks one makes the
line undecodable, and the client discards it. A client that reads an answer of a later build, within this version
or a later one, reads an unknown `gap` word as partial coverage and an unknown `freshness` word as not current. A
present `label` of a result, or a `gap` or `freshness` that the report's outcome carries, that is not a string
makes the line undecodable.

| `outcome` | Further fields | Meaning |
| --- | --- | --- |
| `complete` | `freshness` | the source's results are those, the same source, key and revision in the same order, that the coverage rule below defines, and no record of the source that they should hold is left out |
| `partial` | `gap`, `freshness` | the provider does not vouch that its results equal a full read's, for the one reason `gap` names, so more records may match |
| `denied` | none | a source that Bind's `sources` does not list, that the build does not serve, or that the build serves for another operation than Find, or, under version 2, an alias that no `reach` has mapped, or one that an `end` has ended |
| `unavailable` | none | the source could not be searched; no cause is given |

The gaps:

| `gap` | Meaning |
| --- | --- |
| `scan_bound` | the provider reached its scan bound and cannot vouch that its results equal a full read's, and no earlier cause set the source's gap |
| `deadline` | the deadline ended the work after at least one page was read |
| `read_interrupted` | a record that was visible to the binding in the state searched and that the scan reached could not be resolved, the bound on corrections among the reasons; a result of the state searched, which for derived state holds no record hidden from the binding before the Find began, was left out under the rule of one state; a page after the first failed, while the store still answered, for another reason than the deadline; or a page that the store cut short left nothing to read on from |

Where two causes apply, the gap names the first cause the provider met. A page is a batch of records that the provider
has read from the state searched, whether or not the provider reads in pages of its own.

`freshness` is `current` when the state that the word compares is not behind the source's records that are visible to
the binding. It compares the state searched, and for a source served from derived state the whole derived state, with
the records of it that were hidden from the binding before the Find began. A search of the records themselves, at the
one state of the rule of one state, and a search of the supplied candidates are `current` for the state they searched.
Derived state that a Find searched is `current` when it is not behind the records visible to the binding at the instant
the provider makes the answer, that is when it has caught up, and `stale` when it is behind them; a Find in whose query
the provider finds no term searches no state, and the `current` that the rule "No term" gives it says nothing of whether
derived state has caught up. The word is defined against the records visible to the binding alone: a change confined to
records that are hidden from the binding in both states changes no word, and a record that becomes visible to the
binding or stops being visible counts as lag of derived state. Release 1 defines `stale` and no build of it reaches it.

`label` is one of `inferred`, `outdated` and `disputed`: the mark of a record the store serves with a caution, or
whose id the build could not judge, as below. `inferred` says that no verification or approval stands behind the
record in the store now, though one may have stood and been withdrawn, `outdated` that it holds the record as stale,
and `disputed` that it holds the record as disputed or that the build could not tell its caution. It is current as of
the answer: it is the caution the provider read from the store's latest state while it made the answer, which can be
later than the state the provider searched, so a record that had a caution at that read, and whose caution changes or
ends before the answer is sent, keeps the word that was read. A record that had none at that read, and that the build
of release 1 finds with one when it reads the record for the same answer, has no word that was read: Find leaves it
out and its source reports `partial` with `read_interrupted`, unless an earlier cause already set the source's gap,
and a Read of its key answers `unavailable`. `disputed` is also answered where the store serves the record with a
caution and the build cannot interpret the newest entry on its standing that the store holds for the record itself,
whatever caution that entry names, and where the record's id reads as a secret to the build, also where the store
serves the record with no caution. So a host reads `disputed` as the call for the most caution, and not as proof that
the store holds a dispute. Any other record with no caution has no `label`.

A Find that is refused or denied as a whole answers no results: a refusal answers `refusal` alone, and an unknown
handle, a Find before Bind, or a binding that does not allow Find at all answers `denied` for every requested
source.

### What Find promises

- **One state.** The results are records visible to the binding in one state of the store. A record written during
  the scan is never a result. The provider ranks the records of that state and cuts them at the limit first, and
  the two rules that follow speak of a record among the results at that cut: a record below the limit that is
  hidden or corrected when the answer is made changes nothing. A record among them that is hidden when the answer
  is made is left out of the results, no record from below the limit takes its place, and the report for its
  source is then `partial` with `read_interrupted`, unless an earlier cause already set the source's gap; a
  `complete` report therefore holds every result of that state. A record among them that was corrected while the
  scan ran is returned, with its key and its revision as ranked, only where the provider can vouch that the ranked
  revision is still visible to the binding when the answer is made; a Read of that pair then answers `changed`
  where Read serves the new head, as the section on Read gives. Otherwise the provider leaves the record out as it
  leaves out a hidden one, a corrected record whose new head the binding may not see among them: no record from below
  the limit takes its place, and the report is `partial` with `read_interrupted`, unless an earlier cause already set
  the source's gap. For a source served from derived state, that one state is the derived state less every record of
  it that was hidden from the binding before the Find began, a record corrected by then to a head the binding may not
  see among them. Such a record is no part of the state searched: the scan bound, the ranking and the cut pass it by,
  so the next record stands in its place, it sets no gap, and it moves no word of the answer but `stale`. The two
  rules above speak there, as they do for the store, of a record hidden or corrected during the Find. A record
  corrected after the derived state was taken and before the Find began, whose key the binding may still see, is
  ranked and returned as the derived state holds it, beside `stale`, and a Read of that pair answers `changed` where
  Read serves the new head.
- **Ranking.** Scoring is the provider's and may change between builds. The contract makes two guarantees alone.
  First, the results are at most `limit` entries, ranked contiguously from the top less any result that the rule
  of one state leaves out or that the bound on corrections leaves out, with no record from below the limit in the
  place of either, and within one build equal records ranked, query and limit, and under version 2 the same order of
  the Find's `sources`, with the same memories expired and the same results left out, give equal results in
  equal order: the same source, key and revision at each place.
  A result's `label` is taken when the answer is made and is no part of that comparison; a `partial`
  answer may rank fewer records than a `complete` one. Second, a record that matches no term of the query never
  precedes one that matches.
- **Matching.** A record of `memory` matches a term exactly where its `summary` or its `rationale`, as Read answers
  them, holds the term, compared without regard to ASCII letter case, and outside ASCII under whatever lowering, case
  folding or Unicode normalization the provider applies to each side; whether a term matches inside a longer word is
  the provider's, and no term matches across the end of the summary and the start of the rationale. A candidate
  matches a term exactly where one of its `fields`, as the request carries it, holds the term, under the rules of
  letter case and of a longer word that the sentence before gives for a record of `memory`, and no term matches across
  two fields. A reference matches a term as a candidate does, by the fields that its `refer` handed in. A reference
  that matches no term of the query is no result. A record of `memory` that matches no term of the query is no result.
  Under version 2 each alias that a `reach` has mapped is a source of memory, and every rule this document gives for a
  record of `memory` holds for a record of each. Where a rule on a key speaks of the binding's memory, it speaks of the
  memory of the Read's source.
- **No term.** Which parts of a query count as terms is the provider's, except that no term begins or ends inside a
  run of ASCII letters of the query. In a query that holds ASCII letters and spaces (U+0020) alone, each term is one
  whole run of its letters. For a query in which the provider finds no term, such as the empty query, the provider
  reads no record, and each searched source reports `complete` and `current` with no results, unless the deadline
  rules apply or the provider sees its store lost, as the coverage rule gives.
- **No listing.** Find is a ranked search, not an enumeration interface: it answers at most `limit` results and no member of a request continues an earlier Find, so even a sequence of `complete` answers can miss a record that falls below the cut in each search in which it matches. A record of `memory` that matches none of the terms of a Find is absent from that Find's results; a host that already has its current key and revision can ask for its content by Read, subject to the usual Read rules.
- **Coverage.** For a Find of one source, `complete` is answered only when the results for the source are those, the
  same source, key and revision in the same order, that the provider's own ranking of every record of the source that it serves and
  that is visible to the binding in that state would give at the request's limit, with the expiry rule applied before
  the cut. A Find over several sources is ranked and cut once over the whole answer, and `complete` for each of them
  says that the source's results, the same source, key and revision in the same order, are those that a ranking of every record of the
  source that the provider serves and that is visible to the binding in that state, beside the other sources' records
  as the provider ranked them, gives within the request's limit, with the expiry rule applied before the cut,
  whatever the other sources' own reports. So `complete` for a source of such a Find says that no record of that
  source which ranks above the answer's last result is left out, and, where every requested source reports
  `complete` and the whole answer holds fewer results than the limit, that no matching record of that source is left
  out at all; it does not say that the source's
  entries are its own ranking at the limit. A provider that cannot vouch for this answers `partial` with the one gap
  of the first cause it met, and may do so even where the results happen to be equal. How a provider comes to vouch
  is its own; reading every visible record is one way. The query with no term and the host-supplied candidates are
  cases of this rule and no exceptions: nothing unread could change either answer. Under version 2, where the provider's
  ranking leaves two results equal, the one whose source stands earlier in the Find's `sources` comes first, and of two
  of one source the one whose key is the lesser in byte order. So a provider keeps the first ranking guarantee over
  several sources; an answer shows no rank, and a client relies on no order beyond the two guarantees.
  `complete` beside `stale` means
  complete over the derived state the provider serves, which is behind its records, less the records of it that were
  hidden from the binding before the Find began. A source whose first page fails, or whose deadline ends before it
  read a page, answers `unavailable`; a page after the first that fails for another reason than the deadline, while
  the store still answers, answers `partial` with `read_interrupted`. A provider that sees its store lost at any point
  of a Find, before it makes the answer, answers no results, the candidates' among them, and `unavailable` for each
  source that was searched, a source that takes candidates and a source that needs no page included; a source refused
  at the binding check keeps `denied`. The rule holds where the provider sees the loss: a source that needs no page
  owes no probe of the store to learn of one. A call to the store that is still pending at the deadline, with no sign
  that the store is lost, follows the deadline rule. No match is zero results in the whole answer with `complete`
  coverage for every requested source.
- **Expiry.** Find leaves out a memory of category `REJECTED_APPROACH` whose summary has expired. The summary is
  read whole. It splits into lines at each line feed, a carriage return before it dropped; a blank line, one that
  is empty after the trim that the labels and values use, is skipped.
  Every other line is a label before its first colon and a value after it, each trimmed of the characters that
  ECMAScript's `String.prototype.trim` removes. Each label is one of `Trigger`, `Rejected strategy`,
  `Rejection reason`, `Safer alternative`, `Preconditions`, `Attempted approach`, `Observed failure`, `Root cause`,
  `Recovery`, `Non-applicable when` and `Expires at`, and none appears twice; `Trigger`, `Rejected strategy` and
  `Rejection reason` hold text. The memory has expired when its `Expires at` value is ASCII digits alone naming an
  integer from 1 to 2^53-1, a count of milliseconds since 1970-01-01T00:00:00Z, at or before the instant the
  provider's budget starts. A summary that fails any of these never counts as expired. The rule applies
  before the results are cut at the limit, so an expired memory never takes a place a live one would hold. Read
  answers a stored key as it is, expired or not, and no member of its answer says which.
- **Scan bound.** A provider may bound the records of the binding's memory that one Find reads or counts, and the
  bound counts only records the binding may see. Under version 2 a provider may hold each source to the bound alone. The
  bound's value is the provider's launch setting and no promise
  about time; a provider that reaches its scan bound and cannot vouch for its results answers `partial` with
  `scan_bound`, unless an earlier cause already set the source's gap. Which records a provider reads before it reaches
  its bound is its own choice, and no answer says which it read; the section on what a build of release 1 serves gives
  that build's order. The bound holds for a `reference` source as for `memory`, and counts the references that stand
  for the binding's principal in its workspace.
- **Deadline.** Work stops at the deadline with exactly one answer. The deadline alone changes no report of a
  source that was decided before it, a denied source among them; the check when the answer is made still can,
  under the rule of one state. A source that needs no page, for a query with no term or for candidates, is
  decided once the provider has its result: it reports `complete` where that is before the deadline, unless the
  provider sees its store lost, as the coverage rule gives, and `unavailable` where the budget is spent first. A
  source still searched at the deadline reports `partial` with the
  `deadline` gap where it read a page and no earlier cause set its gap, and `unavailable` where it read no page. A
  Find whose line the provider sheds, as the deadline paragraph gives, answers no results, and each source it would
  search, one that needs no page included, reports `unavailable`.

## Read

Read answers the content of one record by its key, only when the caller's revision is current.

### Read's request

All fields are required.

| Field | Type | Bounds |
| --- | --- | --- |
| `request_id` | string | 1 to 128 bytes |
| `handle` | string | 1 to 128 bytes |
| `source` | string | a source name |
| `key` | string | 1 to 512 bytes |
| `revision` | integer | 0 to 2^53-1: the revision the caller holds |
| `deadline_ms` | integer | 1 to 5,000 |

Read holds no field for a project, a user or a harness. A body that holds one, or any other field the table does
not list, is refused with `malformed_request`.

### Read's answer

Every answer holds `request_id`, when the line yielded one, and either `refusal` (`malformed_request`) or
`outcome`, a string.

A provider resolves the key to the record it leads to and reads that record's head before it compares keys or
revisions. It follows a correction or a replacement only to a record the binding may see: a record on that way
that the binding may not see is as an unwritten one, and a Read through it answers `missing`. A head that the
provider resolves the key to and that the binding may not see, a head that is not live, a head that
is no record of the source, and a head whose key, revision, source kind, lineage or text field falls outside its
bound answer `missing` whatever revision the request holds: such a key never answers `changed` and never names a
revision. A key of the binding's memory that leads past the bound on corrections is resolved to no head, so it answers
`unavailable` whatever the state of its head, as the section on keys and revisions gives. For any other head the
provider compares, and answers `content` or `changed`:

| `outcome` | Further fields | When |
| --- | --- | --- |
| `content` | `revision`, `content`, `provenance` | the key is the head's current key and the revisions are equal |
| `changed` | `key`, `revision` | the head is current under another key or another revision |
| `missing` | none | the key was never written, lies outside the memory the binding reaches, belongs to another source of the binding than the one the Read names, was retired, is not served, or leads to a head that answers `missing` above; also when the read of its record returns no row and the look-up once more finds the same record |
| `denied` | none | the source or Read is outside the binding, the handle is unknown, no Bind came first, or, under version 2, the source is an alias that no `reach` has mapped, or one that an `end` has ended |
| `unavailable` | none | the provider could not answer: the daemon is lost or no longer accepts the binding's project, the deadline ended, the line waited past its deadline and the client's grace and the provider shed it, a record the binding may see could not be resolved, or a key of the binding's memory leads past the bound on corrections under keys and revisions, whatever the state of its head, or a record that moved at each of the Read's lookups, whatever its visibility, or a scope or record whose stored form does not load failed the Read, whether or not the binding may see that scope or record, as the sixth exception under what no answer reveals gives, or a read of the store failed for another cause, whether or not the binding may see the record, as the seventh exception there gives |

`denied` is decided before any record is read. `unavailable` carries no cause.

The further fields, each required with its outcome:

| Field | Type | Bounds and meaning |
| --- | --- | --- |
| `revision` | integer | 0 to 2^53-1; with `content`, the revision asked for, and with `changed`, the current one |
| `key` | string | 1 to 512 bytes: the record's current key |
| `content` | object | the memory's three text fields, below |
| `provenance` | object | where the memory comes from, below |

`content` holds three strings, each required and at most 512 KiB (524,288 bytes): `category`, `summary` and
`rationale`. `provenance` is an object:

| Field | Type | Bounds and meaning | Required |
| --- | --- | --- | --- |
| `source_kind` | string | at most 4,096 bytes: the kind of writer that recorded the memory, as the writer named it. It names the kind of writer and not the speaker | yes |
| `lineage` | string | at most 4,096 bytes: the lineage name the writer chose | yes |
| `label` | string | a label word, as in Find; left out where Find leaves it out | no |
| `scope` | string | `workspace`: the record belongs to the workspace and is shared by its principals. Under version 2 also `principal`: the record is found and read under the binding's principal alone | yes |
| `author` | string | 1 to 256 bytes, under version 2 alone: the principal in whose name the revision was written; left out where none was named | no |
| `applies_to` | string | 1 to 256 bytes, under version 2 alone: the one principal the record applies to; left out where the store names none | no |

The scope, the author and the applicability are three stored values. A provider answers each as stored and derives none
from another: a record's `author` can differ from the binding's principal, and neither `author` nor `applies_to` decides
who finds or reads the record. A version 1 binding is sent neither of the two members, and each record it is served has
the scope `workspace`.

A Read does not carry what the next table lists. No member of its answer is for any of it, and where the text of `content` tells some of it, that is a word of the record's writer.

| What a host might look for | What the answer says instead |
| --- | --- |
| Who spoke the words | The answer names the kind of writer that recorded the memory and no speaker; naming a principal for the write does not identify the speaker either. |
| Whether the user approved the record | An absent `label` means that the record is served without a caution; it does not certify the user's approval. |
| When the record was written and its place among other records | The revision gives neither a writing time nor a position in the store. |
| Earlier texts of a corrected record and the records merged into it | A `changed` answer points to the current key and revision; it does not give earlier texts or a list of merged records. |
| Who set a stale mark and when | The `outdated` label says the store holds the record as stale, not who marked it or when. |
| The session and message that supplied the words | A Read can quote the words without identifying the capture's session or message in a field of its own. |
| The cited source and how long it is kept | A Read can quote source words without supplying the cited source itself or its retention period. |

`changed` names the current key and revision of the record the asked key leads to. The key may differ from the
one asked for, and `changed` is answered also when the asked key is an earlier key of the record and its
revision number happens to equal the current one.

A provider serves no record whose key, revision, source kind, lineage or text field falls outside its bound:
such a record is no result of Find and reads `missing`.

If a record moves while Read works, the answer is from the state before the move, from the state after it, or
`unavailable`; `missing` is among the states after. When the read of the record the key leads to returns no
row, the provider looks the key up once more: a record that moved is answered from its new state, and the same
record reads `missing`. A Read whose record moves at each of its lookups may answer `unavailable`, which the
section on what no answer reveals names among its exceptions.

## Write

`write` is version 2's request by which a caller adds a record to `memory`, corrects one or retires one. Under version 3
it also hands in or retires a reference of `host_references`. The host sends it, or forwards one of `memory` for a tool
caller, on a binding of version 2 whose Bind listed `write` among its `operations`.

### Write's request

| Field | Type | Bounds | Required |
| --- | --- | --- | --- |
| `request_id` | string | 1 to 128 bytes | yes |
| `handle` | string | 1 to 128 bytes | yes |
| `source` | string | a source name; every name but `memory` and, under version 3, `host_references` answers `denied` | yes |
| `write_id` | string | 1 to 128 bytes: the caller's name for this write | yes |
| `deadline_ms` | integer | 1 to 5,000 | yes |
| `put` | object | `content` | exactly one of the four |
| `correct` | object | `key`, `revision` and `content` | exactly one of the four |
| `retire` | object | `key` and `revision`, and `order` for `host_references` alone, under version 3 | exactly one of the four |
| `refer` | object | under version 3 alone: `key`, `revision`, `order` and `fields`; `fields` is a list of 0 to 16 strings of at most 512 bytes together | exactly one of the four |

Each member of a form is required. `key` and `revision` have Read's bounds and are the pair the caller read, or
for `host_references` the host's own pair, and `order` has the bounds of a revision. A `retire` of `host_references`
that lacks `order`, and one of any other source that holds it, is refused with `malformed_request`. So are a `refer` and
an `order` on a binding of version 1 or 2, where `host_references` is a name as any other and a `retire` of it holds none.
Ahead of Bind and under a handle that names no binding each answers `denied`. `content`
is an object of the three strings that Read's `content` holds: `category` of 1 to 256 bytes, `summary` of at least 1
byte, and `rationale`, which may be empty; the three together hold at most 131,072 bytes. Under version 3 a `put` or a `correct` whose
`category` consists only of characters with the Unicode `White_Space` property is refused with `malformed_request`. A
`write` holds no field for a
workspace, a principal, a project, a harness, a writer, a source kind or a class. A body that holds one, two forms, no
form, or any other field these sentences do not list, is refused with `malformed_request`.

`order` is the host's own count of its hand-ins of the key for that workspace identity and principal, and rises with
each new hand-in, also where the revision stays. A host takes it from a count that does not fall back while the store
stands. Two hosts that hand in the same key for the same workspace identity and principal are judged by one last order,
so they take `order` from one count or keep their keys apart. Where they share one count, a host's newest hand-in, and
every order that it can have sent, are read in these rules as those of that count.
The `order` of a `retire` is that of the host's newest hand-in of the key at the time it decides to take the
reference out, whatever that hand-in was answered, and a `retire` sent again keeps it, also behind a later hand-in. The
host keeps the last `order` of each key, and each `refer` and `retire` of it whose outcome is unknown or that is still
owed, also across its own restarts. No answer of this contract names an order, so a host whose count fell back learns
from none of them which order the provider knows last. Such a host sends its next `refer` or `retire` of the key at an
`order` above every order that it can have sent for it, answered or not, and leaves room below 2^53-1; in that `retire`
it takes the place of the newest hand-in's. It counts on from there, so that its next `refer` of the key stands above
that `retire`.
No field of a `refer` holds content of the record or text made from it; the paragraph on retention classes under
[Read-only](#read-only) says what a provider keeps of a reference.

In this example `7a3d…` stands for the handle that a Bind of version 3 answered, whose `operations` listed `write` and
whose `sources` listed `host_references`:

```json
{"write":{"request_id":"w-1","handle":"7a3d…","source":"host_references","write_id":"5e0c…","deadline_ms":5000,"refer":{"key":"docs/plan-7","revision":4,"order":12,"fields":["harbor plan","team north"]}}}
```

### Write's answer

Every answer holds `request_id`, when the line yielded one, and either `outcome`, which is `written`, `changed`,
`missing`, `denied` or `unavailable`, or `refusal`, which is `malformed_request`, `write_id_reused` or
`record_protected`. `written` names a `key` and a `revision`: for a `put` a new key and its first revision, for a
`correct` the same key and the new revision, and for a `retire` or a `refer` the request's pair. For a `correct` or a
`retire` of `memory`, `changed` and `missing` are the answers that a Read of the pair would give, or would give had
Bind's `operations` listed `read`, and the write wrote nothing. For `host_references` the section on references gives
`changed` and `missing`; neither changes what stands. A `put` names no pair in its request and answers neither. The
time between the caller's last Read of another record and a `put` or a `correct` made from it is the caller's own: the
write takes effect also where that record was corrected, merged or retired in between, and no answer to the write
says so. A caller that has to know sends a Read of each such pair behind the `written` answer, and decides again over
its own record where one answers `changed` or `missing`. The
provider, and no field of the write, chooses the source kind and the lineage of the record that a `put` starts, and a
`correct` keeps the source kind and the lineage of the record it corrects: no `write` makes a record approved as the
user's own statement. A `put` starts a record of scope `workspace` with no `applies_to`; a `correct` keeps the record's
`scope` and `applies_to`. The binding's principal is the `author` of the revision either writes. A provider
may protect records from a `write`: a `correct` or a `retire` of a protected record is refused with `record_protected`
and takes no effect. So is a `correct` of a pair at revision 2^53-1, which has no next revision. Only a pair that such
a Read answers `content` is so refused; for every other pair of `memory` the write answers as that Read does, unless an
earlier write under its `write_id` took effect, as the next section gives.

### A write sent again

This section speaks of `memory`. A write sent again is still subject to the checks and deadline rules. For as long as
the store stands, a write sent again under the same workspace identity, principal and `write_id` takes no further
effect if it took effect before, even after a restart of the host, the gateway or the daemon, and from any host
session. On a binding that allows the write, if the provider can answer for that earlier effect, it answers `written`
with the first write's key and revision where the form, pair and content, as applicable, are unchanged, except after an
erase as below. That answer says what the first write did and nothing of the record's present state, so it may name a
pair whose record has since been corrected or retired. The `written` of a write sent again, and `write_id_reused` as
below, come ahead of `changed`, `missing` and `record_protected`: the provider answers one of those three only of a
state of the store in which no write has taken effect under that identity. A provider that cannot tell whether a write
took effect under that identity, or cannot answer for one that did, answers `unavailable`. After an erase of a record's
text, an otherwise allowed `write` under the same workspace identity, principal and `write_id` as a `put` or a
`correct` that wrote any revision of that record is refused with `write_id_reused`, whatever form, pair or content it
sends; the write takes no effect and the refusal tells no text. A caller that knows that no other write was sent under
the `write_id` reads from it that its write took effect and that the record's text has since been erased. It does not
send that text again, under this `write_id` or a new one: a new one would store the text anew. Any other caller reads
from it only that an earlier write under the `write_id` took effect and that this send took none. A
`retire` sent again with the same members is not refused on account of that erase. An otherwise allowed `write` under
the same workspace identity, principal and `write_id` as an earlier write that took effect, but with a different form,
pair or content, is refused with `write_id_reused` and takes no further effect. A write that took no effect does not
spend a new `write_id`; where no write took effect under that identity, a later send is judged anew. Two principals that
send one `write_id` under one workspace name different writes. Two Binds have one workspace identity exactly where
they send one `workspace` and neither holds `existing_project: true`, or where the statements of both map one existing
project. In a store that never held a write under that identity,
the write is a first write. Bind's answer names no store, so the host keeps which data root each `write` was sent to and
sends it again only where it knows that the same store still stands. A caller chooses a `write_id` it will not choose twice by accident,
such as 128 random bits.

### References

A `refer` hands in the reference and answers `written` where the provider knows no order for the key and principal in
the memory of Bind's workspace, or its `order` is above the last one there. The one that stands, sent again equal in
every member, answers `written`. The `key` and each string of `fields` are compared byte for byte as decoded values, and
`fields` entry by entry in its order. Any other `refer` answers `changed` with the pair that stands, or `missing` if the
key stands retired. Where a reference stands, a `retire` is judged by its `order` alone, and its `revision` is not
compared. Where the reference was handed in at or below that `order`, the `retire` takes it out and answers `written`
with the pair sent; where it was handed in above, the `retire` changes nothing and answers `changed` with the pair that
stands, also where that is the pair sent. A `retire` of a key never handed in answers `missing`; one of a key that
stands retired answers `written` with the pair sent and leaves the key retired under its last order, each at any
`order`. No `retire` raises the last order that the provider knows for its key, or gives a key with none its first: a
`refer` above that last order, or of a key with none, takes effect also behind a `retire` at a higher `order`. For this
source a `write_id` is correlation alone. A `refer`
whose key or fields the provider would not keep, or whose key it could not name again, as they were sent, answers
`denied`, as where its scanner reads a secret in one of them, and so does a `refer` that it would write under a
principal whose name it would not keep as it was sent. The provider keeps nothing of such a `refer`, and a reference
that stands under the key stays as it was.

### When memory is off, and the deadline

A binding made while memory is turned off, or while the daemon cannot read an existing configuration file whole and
holds no whole version of it, as the section on Bind gives, writes nothing. A `write` under it answers `denied`,
whatever key or `write_id` it names, that of a write that took effect among them, unless a check, the deadline rules or
a lost daemon answers first. A `write` to an archived workspace, as the section on deployment gives it, is answered so
too, on a binding made before the archive as on one made under it, until a restore ends the archive; from then on each
binding answers a `write` as it would had there been no archive. Both hold for a `refer` and a `retire` of
`host_references` as for a `write` of `memory`. An archive that lands while the provider works a
`write`, or that the daemon has not read yet after its start, can leave that `write` `unavailable` instead. The `denied`
names no cause and tells nothing of what the project or the store holds. A `correct` or a `retire` of `memory` that is so
denied changed nothing by that send. On a binding that reaches the memory once it is on again, or once the archive is
restored, Find and Read serve what then stands, so a record whose `retire` was denied can be found and read there until
the host sends the `retire` again as the row `denied` gives. The `denied` says nothing of an earlier send that was
answered `unavailable`, nor of another change.

The deadline ends the provider's work ahead of the write and its wait for the write, and it takes back no write that has
begun. So an `unavailable`, the provider's or the client's own, leaves open whether the write took effect or still will.
For `memory`, the same write, sent again in the same store and under the same workspace identity, principal and
`write_id`, settles it with any answer but `unavailable` and `denied`. For `host_references`, a resend is judged as the
section on references gives and does not settle whether the first send took effect. Behind a `refer` or a `retire` that
overwrote an earlier hand-in a provider can work on past the deadline to clear the earlier text from its store: the
answer is then `unavailable` though the reference stands, or is gone, as the request asked.

## Capture

### Capture's request

| Field | Type | Bounds | Required |
| --- | --- | --- | --- |
| `request_id` | string | 1 to 128 bytes | yes |
| `handle` | string | 1 to 128 bytes | yes |
| `deadline_ms` | integer | 1 to 5,000 | yes |
| `offer` | object | `parts` | exactly one of the three |
| `work` | object | no member | exactly one of the three |
| `result` | object | `work_id`, and `output` or `outcome` | exactly one of the three |

A `capture` is defined by version 2 and sent by the host alone. Its fields are `request_id`, `handle` and `deadline_ms`,
each required and bounded as Read's, and exactly one of the objects `offer`, `work` and `result`. A body that holds two
forms, no form, or a field these sentences do not list is refused with `malformed_request`: no `capture` names a
workspace, a principal, a project, a harness, a model or a credential. Every answer holds `request_id`, when the line
yielded one, and either `outcome`, which is `accepted` for an `offer`, `idle` or `work` for a `work`, `taken` or
`expired` for a `result`, and `denied` or `unavailable` for each, or `refusal`, which is `malformed_request` or, for an
`offer` under version 3, `unsupported_use`.

`offer` holds `parts`, a list of 1 to 32 objects. A part holds `id`, a string of 1 to 128 bytes that no other part of
the request holds, `by`, under version 3 `said_at_ms`, a whole number from 0 to 2^53-1, and `text`, a string of at least 1
byte; the texts of one `offer` hold at most 65,536 bytes together. It can answer `accepted`: the provider has taken in each part but
one of `tool` that it keeps nothing of, now or when the part was first handed in, and keeps it until its work is done or
given up. The answer does not say what, if anything, that work will yield. An `offer` that answers `unavailable`
may have handed in all of its parts, some or none.

`by` is the host's statement of who made the part: `user`, `assistant` or `tool`. `user` says that the user typed the
text; a host that cannot say so does not send `user`. A provider stores a captured statement as the user's own only from
a part of `user`, and only where the work's output names the user as the speaker of the statement's words; a part of
`assistant` or of `tool` gains no such standing whatever its text or the work's output says. A provider may keep nothing
of a part of `tool`.

`said_at_ms` is the host's statement of when the part was said, in milliseconds since 1970-01-01T00:00:00Z by the clock
of the machine on which the gateway runs. For a part of `user` that is when the user typed the text, and not when the
host hands it in. A host that knows the time only within bounds states the earliest, and one that knows no bound leaves
the part out: the provider cannot tell a time that is too late from a true one. Where two statements of the user come from
two host sessions, a provider may go by this time for which was made later, so a time that is stated too early can leave
an older statement standing over the one that corrects it.

A part handed in again in the same store and under the same workspace, principal and host session with equal `id`, `by`
and `text` takes no further effect, from any binding of those three in that store and after a restart of the host, the
gateway or the provider, for as long as the provider knows the part again, which the section on what a build serves
states. Behind that time, and where any of the three members differs, also under an equal `id`, it is a part of its own.
Another `said_at_ms` makes it none.

Where capture is turned off, a form that is refused on that account answers `denied`. That answer tells nothing of what
a store or a queue holds. A `result` refused because capture is off stores no output and leaves its lease as it stood. A
host hands in no part it knows was said while capture was turned off, even after capture is on again. What the user's
settings kept out as it was said is not read later either. So under version 3 a provider that keeps parts dates each one that it would
keep by the earlier of two times: its `said_at_ms`, and the time by the system clock at which the provider takes the
`offer` in. A stated time ahead of that clock shows that the clock was set back since, and so does not show what the part
was said behind. The provider holds that date to four times, each as far as it knows it: that of the last change of the
user's settings, whatever changed, that at which capture came on again, that of the last restore of the workspace from an
archive and that of the last deletion of the host session in the provider. Where a part was said at or before one of them,
the `offer` answers `denied` and no part of it is taken in. Where nothing dates the change that turned capture on again,
the time at which the provider first found it on stands for that change, by the same clock, and that can be while it
serves the `offer`. All of them are times of one clock: where that was set back between the saying of a part and the
change that turned capture on again, what was said while it was off can be dated behind that change and be read then.

`work` holds no member. It answers `idle`, which says that the provider hands this binding no work now and nothing of
whether every part was read, or `work`: `work_id`, a string of 1 to 128 bytes that names this lease and is new with
every lease; `system`, a string of at most 65,536 bytes; `prompt`, a string of at most 262,144 bytes;
`max_output_tokens`, a whole number of at least 1; and `lease_ms`, the milliseconds from this answer behind which the
lease has ended. It can end sooner, as the form `result` gives. One `offer` can make several pieces, so a host asks
until `idle`. To ask for work on parts it handed in before, a host that comes back binds to the same store, workspace and
principal with the same `host_session`. Behind `idle`, parts of another host session can still wait.

A provider makes work from the parts that were handed in under the binding's workspace, principal and host session and
from records of `memory`, the memory of the binding's own workspace, whether or not Bind's `operations` lists `find`
or `read`. It holds no part handed in under another principal or host session, and the provider adds to it no record of
a workspace that a `reach` mapped. Where a part holds text of such a workspace, the work can hold that text as it holds
the part's other text, and a record that the work's output yields from it is a record of `memory`. The
host runs it on a model of its own, under its own accounting, deadline and cancellation, and the provider learns of
each only by the `result` the host hands back. A host lists `infer` and hands parts in only where it may send those
parts and that memory to that model.

`result` is an object that holds `work_id` and exactly one of `output`, a string of at most 131,072 bytes, and
`outcome`. It answers `taken` where it takes the `result` under a lease that stands: the lease is over, and the answer
says nothing of what was stored or of whether the provider could use the output. It answers `expired` where `work_id` names
no lease that stands for this workspace, principal and host session, whatever the cause: its time ended, the piece was
leased again, a result was handed back before, the provider restarted, or no such lease was given out. The result then
takes no effect. So a result handed back twice takes effect at most once, and once a piece is leased again, no result
under an earlier lease of it takes effect. On a resend of the same `result` after `unavailable`, only `taken` settles
whether the first send ended the lease: it did not.

`outcome` is `refused`, where the host's model or policy refused the work; `cancelled`, where a person or the host called
the work off; or `failed`, where the host's own deadline ended the call or it failed for another cause. The provider
stores no record from any of the three, and it may hand the piece out again later, until it gives the piece up; how often
and how long is the build's to state. `refused` is for what the piece says: a budget, a size or a deadline of the host
is no cause for it. A provider may give the piece up the sooner for a `refused`, and no answer tells that it did. A
host whose budget is spent asks for no `work` until it has budget again, whatever this section and the table of a
caller's actions say of asking, and hands back as `cancelled` a piece that it already holds. A host whose model takes
less than the piece hands it back as `failed`, behind which its parts can come in smaller pieces. What comes behind
each is the build's to state as well.

A `work` waits for no model. `idle` and `unavailable` name no cause and hold no count. A host whose parts wait may
still tell from them that the provider is busy with other leases or parts, of this workspace or, where the provider
bounds them over all workspaces, of others; they tell nothing of what those hold.

Under version 3 a part may hold `source`, a source name, which says where the part's text comes from. Under a binding of
that version that has answered `reached`, also behind an `end` of its last alias, a host states the `source` of each part of `assistant`. Where a part
of `assistant` or of `tool` gives or restates text that the session read through an alias, or the host cannot rule that
out, it names that alias or leaves the part out, under this binding and under any other of that host session; where a
part comes from no other source, it names `memory`. An `offer` with a part whose `source` is an alias, mapped or not, or
a source that Bind's `sources` does not list, that an `end` has ended or that the build does not serve, answers
`denied`. Else an `offer` with a part whose `source` has another class than `durable` in Bind's answer, or, under a
binding of version 3 that has answered `reached`, with a part of `assistant` that states no `source`, is refused with
`unsupported_use`. Each of these is decided from the binding, the part's `by` and the source's name alone. Under version
3 an `offer` with a part of `assistant` that holds more than white space is refused so too where the user has named a tool whose results the
provider keeps nowhere, since nothing shows the provider whether that part gives what the tool answered. That is decided
behind each `denied` of this section and within the request's budget, past which the answer is `unavailable`. No part of
an `offer` that is refused is taken in. Else a part with no `source` is kept as content of `memory` is.

### The document of an `output`

What an `output` holds is the provider's to ask for, and `system` asks the host's model for it. A host that gives its model
`system` and `prompt` and hands the model's text back has nothing to do here. This section is for one that writes, checks or
tests an `output` itself. The default branch's build asks for the document below, and
[its own section](#what-the-default-branchs-build-serves) says what may stand around it. A `system` that asks for another
form, as that of a further reading which the user's file can turn on, goes ahead of this section.

The `prompt` is a JSON object there. Its `messages` holds an object for each part of the piece, with `id`, `role` and `text`,
and its `existing_memories` the stored memories that stand beside them, each with an `id`.

```text
{"version": 1, "decisions": [
  {"message_id": "source_1", "memories": [
    {"category": "PROJECT_RULES", "content": "The harbor relay is never restarted by hand.",
     "quote": "Never restart the harbor relay by hand.", "speaker": "user", "lifetime": "lasting"}]},
  {"message_id": "source_2", "memories": [
    {"category": "CONFIG_VALUES", "content": "The lantern service listens on port 4321.",
     "quote": "The lantern service listens on port 4321."}]}]}
```

| Member | What it holds | Required | What is not used where it does not |
| --- | --- | --- | --- |
| `version` | The number 1 | yes | the whole output |
| `decisions` | One object for each message of the `prompt`, in any order, with at most 64 memories in all | yes | a message that has no object; the whole output where there are more objects than messages, two for one message, or more memories, each counted without an object that the next row leaves out alone |
| `message_id`, in each of these | The `id` of the message in the `prompt`, as `source_1`, and never the `id` of the part | yes | the whole output; the object alone where each message has one of its own beside it |
| `memories`, beside it | A list, which is empty where the message holds nothing to keep | yes | the message |
| `category`, in each memory | `PROJECT_RULES`, `ARCHITECTURE`, `CONSTRAINTS`, `CONFIG_VALUES` or `NAMING`, and no other text, where the `category` of a `write` is any text of 1 to 256 bytes that is not white space alone | yes | the message |
| `content` | The fact in the model's words: 1 to 2,048 bytes, not white space alone, and no second memory of the message with the same `category` and `content` | yes | the message |
| `quote` | The words of that message which state the fact, letter for letter: 1 to 2,048 bytes, not white space alone. They are what is stored, and not `content` | yes | the message; behind its second, fifth and eighth counted failure, as a rule, the memory alone where another one of the message quotes it exactly |
| `speaker` | `user` where the user speaks for themselves in each of these words, else `other` | no; without it no statement is stored as the user's own | the message |
| `lifetime` | `lasting`, `unsettled`, `current_work`, `request` or `status`, as `system` describes them | no | the message |
| `replaces`, `duplicate_of`, and the lists `also_replaces` and `contests` | The `id` of a memory of `existing_memories`, or a list of such | no | the link alone; the message where an earlier one of the output has replaced the same memory |

A member that the table does not name can cost the object that holds it, which is the whole output or the message. What is
not used is stored nowhere, the rest of the output is used, and the `result` answers `taken` all the same. A message that is
not used is a counted failure of its part, which comes again as the section on the build gives. The log of that build's
gateway names the first rule that was broken, as the README's section on
[the gateway](../README.md#the-contract-releases-pinned-build) describes.

## Keys and revisions

A key names one record of one source. Within one store, no two records of `memory` share a key; the keys of
`host_records` and of `host_references` are the host's own. A key is an opaque string of 1 to
512 bytes, and it survives corrections: a
record keeps its key while its content is corrected. A revision is an integer from 0 to 2^53-1 that covers the
record's content, source kind and lineage. Revisions are compared for equality alone; their order and their
values mean nothing to a client.

Both are plain values. They hold no position in a store, and a key and revision pair outlives a restart of the
host, the gateway and the daemon within one store. Within one store, a key and a revision of one source name one
content, source kind and lineage: any two Reads that answer `content` under the pair answer equal `source_kind` and
`lineage`, and equal `content` where one build of the provider answers both, since another build may redact other
secrets in it. Under version 2 the pair names one `scope`, one `author` and one `applies_to` as well. The label is no
part of this: it is current as of each answer. A store restored from a
backup is outside both versions: a pair saved ahead of the restore can then answer `content` with another text, and no
answer tells a host of the restore.

A provider may bound the number of corrections it follows for one record; past its bound Find leaves the record
out, with no record from below the limit in its place, and its source reports `partial` with `read_interrupted`,
unless an earlier cause already set the source's gap, Read of its key answers `unavailable`, and resending changes
neither. Only a record that was visible to the
binding in the state searched sets that gap, and a provider must know that apart from the walk that failed. Past the
bound a key of the binding's memory is resolved to no head, so it answers `unavailable` whatever the state of its
head: whether the binding may see that head, whether it is live, and whether it is served. A key of memory the
binding does not reach and a key never written still answer `missing`.

`changed` names the current key and revision, and the key may differ from the one asked for. The cases hold for
a head that Read serves; any other head that the provider resolves the key to reads `missing`, as the section on
Read gives:

- **A correction** keeps the key and gives the record another revision: Read of the old pair answers `changed`
  with the same key and the new revision, and content is answered only for the current pair. A store may give a
  correction an id of its own beside the key. Such an id is no key: where the provider leads it to the record, a Read of
  it answers as a Read of an earlier key of the record does.
- **A merge or a fold** leaves one surviving record. Read of a merged key answers `changed` naming the
  survivor's key and revision, also when the revision numbers match; the survivor's own key does not change.
- **A retirement** takes the record out of every answer and leaves its text in the store: Find leaves it out and
  Read of its key answers `missing`, before and after any restart.
- **An erase** is an operator's act, not an operation of this contract; see [Deployment](#deployment). It replaces
  the stored summary and rationale of every revision of the record and retires the record. It removes the stored
  `author` and `applies_to` of every revision with them.
  An erase of one record reaches a record of scope `principal` only where the operator names the principal that the
  record is kept for.
  An erased record takes
  no later correction, merge or fold. Under the usual Find and Read rules, Find leaves it out and Read of its key
  answers `missing`, before and after a restart, unless an existing merge or fold leads to a survivor that Read
  serves, in which case Read answers `changed` with that survivor's key and revision. An erase of this record alone
  leaves the text of the records directly merged or folded into it, and of the record it was directly merged or folded
  into.
- **A `write`** of version 2 that takes effect on `memory` makes one change and no other: a `put` starts a new key, a
  `correct` is a correction and a `retire` is a retirement, each as this section gives. A `write` of `host_references`
  that takes effect hands in a reference by `refer` or takes one out by `retire`, as the section on references gives. A
  `written` answer need not mean that this send changed anything.

The key follows the stored link between a record and the record that replaced it, and only to a record the binding
may see, as the section on Read gives. A writer that retires a memory
and writes a new one in its place starts a new key, since no link joins the two. Two records that no link joins can
say different things of one subject, and both stand: a Find can answer both, and a caller takes neither their places
in its list nor any other member of an answer for the order in which they were said or written. So a caller that
means to replace what a record says sends a `correct` of that record, where the binding serves `write` and the record
is not protected, and no second `put`: the record keeps its key, and a Read of the earlier pair answers `changed`, as
the item on a correction gives. Where the build protects a record that a `capture` stored, the item on a `write` of
`memory` under what the default branch's build serves says what changes it.

## The caller's action for each word

| Word | Where | What the caller does |
| --- | --- | --- |
| `complete` | Find source report | The source's results are those the coverage rule under what Find promises names; where every requested source reports `complete`, fewer results in the whole answer than the limit means no other record of the source matched, and zero results in the whole answer means no match there. Each holds of the state the provider searched, with the expiry rule read at the instant the provider's budget starts: a matching record that expired between that instant and the answer may be a result, and one that expired at or before it is no match. For a source that takes candidates, `complete` speaks only of the candidates of this Find, not of other records the host owns. For `host_references` it speaks of the references that stand for the binding's principal, and not of the host's records; a Find on a binding that reaches no memory names none of them. If the Find carried no `candidates` member or an empty list, `complete` means there were no candidates to rank: where the host's own look-up of its records failed, the host says so itself. Under a binding that reaches no memory, as one made while memory is turned off or one whose workspace is archived, a Find of `memory` reports `complete` with no result as well, whatever the store holds, as the sections on Bind and Deployment give; that is said of the source `memory` of that workspace: the candidates of `host_records` are ranked as under any other binding, and an alias that a `reach` mapped to a workspace whose memory is reached is searched. |
| `partial` | Find source report | Use the results, knowing that the provider does not vouch that they are a full read's and more may match; see the gap. |
| `scan_bound` | gap | Accept the partial results; resending the same Find over the same records meets the same bound, and a narrower query helps only where a provider's scan depends on it. A record that lies past the bound is returned by no such resend, as the section on what a build of release 1 serves states; a Read of its key is under no scan bound. A deadline, or a read interrupted behind the bound, may also have ended the work: a `partial` report with no results does not say that nothing matched, and a longer deadline, or resending a bounded number of times, can return what the scan found. |
| `deadline` | gap | Resend with a longer deadline, or accept the partial results; a `partial` report with no results does not say that nothing matched. |
| `read_interrupted` | gap | Resend a bounded number of times, or accept the partial results; an outcome that stays may be a later page the store keeps failing while it answers, a page that the store keeps cutting short with nothing to read on from, or the bound on corrections under keys and revisions. A deadline or the scan bound may also have ended the scan. |
| an unknown gap | gap | Read the coverage as partial. |
| `current` | freshness | Rely on the results as of the state the provider searched: a search of the records themselves or of the candidates holds of that state, and derived state was not behind the source's records that the binding may see when the answer was made. Where the provider found no term in the query, it read no record and the answer holds no results, and `current` there says nothing of whether derived state was behind. |
| `stale` | freshness | The source is behind its records that the binding may see: confirm with Read before relying on a result. For `host_references`, `stale` says the provider cannot vouch for the host's record; reread it through the host's own access for this reader instead of sending Read. |
| an unknown freshness | freshness | Read it as not current, as `stale`. |
| `content` | Read | Use the content; it is current at the revision asked for. |
| `content` of a rejected approach that has expired | Read | Use the content as history: by the expiry rule under what Find promises its time has run out, and a Find no longer names it. No member of the answer says so: the caller applies the rule to the `category` and the `summary` that it read. |
| `changed` | Read, `write` | Read again with the key and revision it names, within the client rules' bound on follows. For a `write` of `memory`: this send changed nothing; read the current pair it names, decide again, and use a new `write_id` if you make a new write. For a `write` of `host_references`: this send changed nothing; compare the pair it names with the host's own record and decide again under the rules for references. Behind a `retire`, the reference that stands was handed in above the `order` sent, also where the answer names the pair sent: where the host still wants that later hand-in, nothing is left to do, and where it does not, it sends a new `retire` with the `order` of its newest hand-in of the key, or, where its count fell back, with the one that the section on a `write`'s request gives. Behind a `refer`, the reference that stands was handed in at the `order` sent or above it, also where the answer names the pair sent, and its fields stand: where the host wants what it sent, it hands the record in again at an `order` above every order that it can have sent for the key. |
| `missing` | Read, `write` | Drop the key stored for that source; the record is gone, never was that source's, or is hidden from the binding. For a `write` of `memory`: this send changed nothing; drop the saved key for that source, and use a new `write_id` if you decide to make a new write. For a `write` of `host_references`: this send changed nothing; no reference stands under the key for this workspace identity and principal. Behind a `refer`, the key stands retired, and its last order is the `order` sent or above it: where the host still wants the reference, it hands the record in again at an `order` above every order that it can have sent for the key. Where the binding reaches no memory, as one made while memory is turned off or one whose workspace is archived, a Read answers `missing` for a record that stands. Where memory was off, a Find names it again on a binding made while memory is on; where the workspace was archived, a Find names it again once a restore ends the archive, on the same binding too. |
| `reached` | `reach` | Each alias that the `reach` named is a source of memory, and one that it left out stays `denied` for the binding's life. Send no second `reach` on this binding. Under version 3, from this answer on, also behind an `end` of its last alias, each part of `assistant` that is handed in under this binding states its `source` by the rule in [Capture](#capture), which also says which part names an alias or is left out. |
| `written` | `write` | For `memory`, the write took effect, now or when it was first sent. For a `put` or a `correct`, keep the key and revision and confirm with Read before relying on the pair as current; for a `retire` of `memory`, drop the key. For `host_references`, the pair sent is acknowledged: for a `refer` the caller has nothing to do; for a `retire` no reference stood under the key once the provider had judged it. |
| `ended` | `end` | The source, or without `source` the binding, is ended for the gateway's life. Keep the rule on what the host holds under an ended source. Send no `reach` that names the source; to grant again, start a new gateway. An `end` of `host_references` retires no reference: on a later binding of the same store, workspace identity and principal that reaches the memory and serves Find of the source, a reference that still stands can be found without another hand-in. Under a binding that still stands, the rule in [Capture](#capture) on the `source` of a part of `assistant` holds on. |
| `denied` | Find, Read, `reach`, `end`, `write`, `capture` | Do not resend; the binding does not allow the request. Bind this gateway first if no Bind has bound it, or bind a new gateway if the binding should allow the request. On a binding of version 2 one case differs: where the source is an alias that Bind's `sources` lists, Bind's `operations` lists `reach`, the binding has answered no `reached` and the host has sent no `end` for that alias or for the whole binding, the host sends a `reach` that names the alias and, once it answers `reached`, the request is sent again. For a `reach`: the same line is denied again. Where this binding has answered `reached`, go on with the map it has. Where an entry named a source that Bind's `sources` does not list, one that an `end` has ended or, under version 3, `host_references`, and other entries are left, send a `reach` without it. For `host_references` no new Bind of version 3 changes the answer, since the name is no alias there: reach that workspace by an alias, and bind a new gateway first where Bind's `sources` lists none for it. Otherwise bind a new gateway with version 2 and with `reach` among `operations`. For an `end`: it ended nothing. Where the binding it was to end still stands, end that binding's gateway. For a `write`: the binding does not allow this write of this source or was made while memory was off, the host has ended the source, the binding's workspace is archived, or the `refer` is one that the section on references has the provider refuse; no `reach` makes the write allowed, and a new binding neither lifts an archive nor has the provider take such a `refer`. Against this row's first words, the last `refer`, `correct` or `retire` of a key that the host still wants and that is `denied` because memory was off or the workspace was archived is still owed. No answer of this contract names that cause or tells that it has ended, so the host sends it again, under a new request id and with the same `write_id`, form, pair and content, order or fields, on a later binding of the same store, workspace identity and principal, when it learns of the end in another way or at times of its own choosing. For a `write`, a Find or a Read of `host_references` under a Bind of version 3 whose answer lists no capability for it, no new Bind of that build changes the answer. Under a Bind of version 2 the name is an alias; a host that means the references offers version 3. Where the same write was sent before and answered `unavailable`, this `denied` leaves open whether that send took effect. For `host_records`, neither Read nor `write` is served and a new binding changes nothing: the host reads or writes its own record through its own access. For a `capture`: the binding does not serve capture, capture is turned off, its workspace is archived, a part was said at or before one of the four times that the section on Capture names, or a part names an alias or a `source` that Bind's `sources` does not list, that an `end` has ended or that the build does not serve. A `reach` changes none of these, and a new Bind does not lift an archive. While capture is turned off a new Bind is answered the same; bind again once the user has turned it on. Against this row's first words, a `result` that is `denied` left its lease as it stood, and did not lengthen it: keep the output or the outcome and send the same `result` again, under a new request id, on this binding or another of the same store, workspace, principal and host session that was made while capture was on, until it is `taken` or `expired` or `lease_ms` has run out since the `work`. Where a part of the `offer` states an alias or another `source` that this row names, hand that part to no capture, and send the other parts, if any are left, in a new `offer` without it: this send took none of them in. Do the same with a part that was said too early. No one answer tells which part that was, or that it was for its time. Where the host cannot tell, it makes one new Bind of the same workspace, principal and host session, since a binding that was made while capture was off denies every part for its life. There it hands the parts in one to an `offer`, each with its own `said_at_ms`, and those that are `denied` to no capture. Where the same parts were sent before and answered `unavailable`, this `denied` leaves open whether that send took some in, so the host goes on asking for `work`. |
| `unavailable` | Find, Read, `write`, `capture` | Resend a bounded number of times, each once the earlier line has its answer or on a new gateway, since a line the client gave up still occupies the gateway; an outcome that stays at a deadline long enough for the store may be a provider that is down or no longer serves the binding's project, or the bound on corrections under keys and revisions, among other causes; an `unavailable` the client made at its own cutoff says nothing of the provider. After the gateway's output ends, start a new gateway and bind again, and, where the binding had a map and the new one is of version 2, send its `reach` again without each source that the host has ended, by an `end` or by ending the gateway in order to take it, where an entry is left, unless the client rule on `version` says to stop or the host has sent an `end` for the whole binding or has begun to end the gateway in order to end the binding. For a `write`: its outcome is unknown; send it again a bounded number of times, each under a new request id but with the same `write_id`, form, pair, content, `order` and `fields`, as applicable, and only on a binding of the same store, workspace identity and principal: on any other it is a first write and can take effect a second time. A caller that has no such binding, or that stops at `unavailable`, may leave a write that stands. For `host_references` a resend is judged against what stands then, and a `retire` sent again keeps its `order`, so it takes out no reference handed in above that `order`. A new `refer` of the key, at its higher `order`, waits for no earlier `retire`, and once it answers `written`, `changed` or `missing`, an earlier `retire` whose outcome is unknown needs no resend. Ahead of a `retire` of `host_references`, send each `refer` of its key whose outcome is unknown again under the retry bound above, with its pair, order and fields unchanged, and defer the `retire` unless each such `refer` answers `written`, `changed`, `missing` or `denied` on a binding of the same store, workspace identity and principal; behind a `denied`, send the `retire` on that same binding, and where it is `denied` as well, begin again with the `refer` on a later binding: a `retire` alone does not bar a `refer` for which the provider knows no order or whose order is above the last one it knows. A `denied` on the repeated `refer` does not tell whether the provider knows its order: also behind a `retire` that is then answered, an earlier send of that `refer` can still take effect. The host keeps the key on its list, and where a later Find names it and the host's own fetch shows that the record is gone or that the access has ended, it retires the pair that the Find names, with the `order` of its newest hand-in of the key, by this row. No answer names the store: a host holds a binding to be of the same store only where it launched the gateway under the same data root as the first. For a `capture`: send the same `offer` or `result` again a bounded number of times, each under a new request id, and only on a binding of the same store, workspace, principal and host session. A `result` takes effect at most once, and so does each part of an `offer` for as long as the provider knows it again; on any other binding that allows it, an `offer` hands its parts in anew. For a `work`, ask again; a lease whose answer was lost stands until it ends. An `offer` answers `unavailable` too where the parts that wait have met a bound, which the section on what a build serves states: where parts of this host session wait, ask for `work` and hand back its results ahead of sending the `offer` again. An `offer` that is sent again on a binding that has answered `reached` states the `source` of each part of `assistant`, as the client rule on a pending `capture` gives. |
| an unknown outcome | Find, Read, `reach`, `end`, `write`, `capture` | For a Find and a Read, read it as `unavailable`. For a `reach`: take no alias as mapped, end the gateway and bind a new one. For an `end`: keep the rule on what the host holds under an ended source, and end the gateway. For a `write`, read it as `unavailable`. For a `capture`, read it as `unavailable`. |
| `inferred` | label | No verification or approval stands behind the record in the store now. Use it as a claim: show the caution with it, and check what it says before an act rests on it. |
| `outdated` | label | The store holds the record as stale: what it says may have held once and may hold no longer. Use it as history, and look for the current fact before relying on it. |
| `disputed` | label | The store holds the record as disputed, or the build could not tell its caution. Treat it with the most caution: rely on it only where another source confirms it, and do not take the word as proof of a dispute. |
| an unknown label | label | Read it as `disputed`. |
| `unsupported_version` | Bind | Bind again with a version from the answer's `versions` that the host supports, or stop. |
| `malformed_request` | Bind, Find, Read, `reach`, `end`, `write`, `capture` | Fix the request; the same line is refused again. For a `reach` that is well formed, look for two source names that reach one memory. For an `end` that is well formed, the build does not serve `end`: end the gateway instead. |
| `directory_unresolved` | Bind, `reach` | Fix the directory: bind one that resolves to a directory whose real path is UTF-8 and is not the home directory's real path, and whose project root is not the home directory; where the directory did not stand still while Bind resolved it, bind again once it stands still; or bind without the statement, unmapped, under the workspace's own identity. For a `reach`, do the same for the workspace of the entry at fault, then send a `reach` on the same binding. |
| `reserved_path_present` | Bind, `reach` | The machine has no process file system at `/proc`: mount it, or map an existing project. For a `reach`, do the same for the workspace of the entry at fault, then send a `reach` on the same binding. |
| `daemon_unreachable` | Bind, `reach` | Where no daemon runs, start the daemon, then bind again; where one runs, start no daemon and bind again; retryable. Where one runs and the host command's `status`, run from the gateway's build, answers the reason `incompatible_daemon`, the daemon is of another build than the gateway: bind again only once that daemon is stopped and a daemon of the gateway's build is started, or bind through a gateway of the daemon's build. Where the host command answers the state `unavailable` with the reason `no_data_dir`, `data_dir_too_long` or `data_dir_insecure`, starting or binding again does not help until the data root is named as an absolute path or changed, as Deployment says, and the gateway is started anew with it, or until the root is made safe. The same gateway then serves it, except where the repair changes which links on the way to the root are followed: then the gateway is started anew too. For a `reach`, send it again on the same binding; where the daemon has ended since Bind, start a new gateway and bind again. |
| `already_bound` | Bind | Use the first binding, or start a new gateway for another. |
| `daemon_busy` | Bind, `reach` | Start no daemon: end a gateway that is no longer needed, or bind again later; retryable. For a `reach`, send it again on the same binding; where the daemon has ended since Bind, start a new gateway and bind again. |
| `write_id_reused` | `write` | Not retryable: do not send it again under this `write_id`, and do not use a new `write_id` to settle the earlier write. |
| `record_protected` | `write` | Not retryable: this change is not allowed for the requested pair. |
| `accepted` | `capture` | The parts are taken in, and the host need not hold them for another send. Ask for `work` under this host session until `idle`; a later binding of another host session is handed none of these parts. |
| `idle` | `capture` | No work now; ask again after the next `offer`, or later. |
| `work` | `capture` | Run the piece and hand back a `result` under its `work_id` within `lease_ms`. |
| `taken` | `capture` | The result closed the lease; ask for `work` again. |
| `expired` | `capture` | Drop the result; ask for `work` again. |
| `unsupported_use` | `capture` | Not retryable: where a required `source` is missing, state it on the parts that may be handed in; leave out each part that may not, and send the resulting `offer` if any part is left. Where each part states a `source` that may be handed in, or needs none, the user has named a tool whose results are kept nowhere: leave out each part of `assistant`, whatever its `source`, on this binding, and hand in what the model says once the user has taken the tool off the list on a binding made behind that. This send took in no part, and where the same parts were sent before and answered `unavailable` it leaves open whether that send did. |
| an unknown refusal | Bind, Find, Read, `reach`, `end`, `write`, `capture` | Read it as not retryable. |

A word of `scope` that the client does not know reads as a scope no wider than the binding: the client shares
the record no further than the binding it came through. Where a row says to resend a bounded number of times, or
names a retryable refusal, the caller sends again a bounded number of times, and the bound and any wait between
attempts are its own, to fit its own time.

A refusal is retryable where the caller may send the same Bind again, with a new `request_id` and its other
members unchanged, and that Bind can succeed later with no change to them: `daemon_unreachable` and `daemon_busy`,
and no other word of version 1. A word whose cause lies in the request, or in the directory or the reserved path
that Bind checks, is not retryable, also where an act of the host may clear that cause, as mounting `/proc` clears
`reserved_path_present`, and also where the request may succeed later in some of the cases the word's row in
Bind's refusal table names, and not in others, since the word does not tell those cases apart: a Bind refused with
`directory_unresolved` because its directory did not stand still may bind once the directory stands still, and the
same word refuses a directory that never resolves. The same holds of a `reach`. Neither `write_id_reused` nor
`record_protected` is retryable. Nor is `unsupported_use`.

## Client rules

A client keeps these rules whatever the provider does:

- It discards an answer whose request id is not pending, and the pending request runs on. An answer with no
  request id is never pending.
- It holds an answer to the request whose id it carries. A found answer fits where it holds at most `limit` results,
  its reports name the request's sources, each once and in the request's order, each result names one of those
  sources, no two results name one source and key, and no result names a source whose report holds the word `denied`
  or `unavailable`; an outcome that reads as `unavailable` by its fallback alone forbids no result. `content` fits at
  the revision asked for, and `changed` where it names another key or another revision than the request. Every other
  answer of a Find or a Read that decodes fits. An answer that does not fit is undecodable for that request: the
  client discards it, and the pending request runs on.
- It reads the gateway's output a line at a time and keeps at most the line bound of one line: it discards an
  answer line over the bound up to its line feed, and a line that is not UTF-8 or that it cannot decode, and
  every pending request runs on.
- At a Find's or a Read's deadline plus a grace of 250 ms, both counted from when the client hands the line to be
  written, whether or not the write has ended, it answers a
  request that holds no answer `unavailable` itself, and it drops an answer that arrives later. A request the
  caller cancels is no longer pending, and an answer that arrives after the cancel is dropped. Version 1 has no
  cancel message: the provider stops its work at the deadline. For Bind, `reach` and `end`, which have no
  deadline, it chooses its own wait.
- It follows `changed` at most three times for one Read of the caller's, whatever keys the answers name, then
  stops and treats the key as unavailable. Each follow is a Read of its own, with its own request id and
  deadline.
- It sends a field or an operation that a later build defines only where Bind's capabilities list it. `reach` and
  `end` are the two exceptions, since no capability lists them: a host sends either only where Bind's answer holds
  version 2 and its own `operations` listed it. A `write` needs more than the capability: a client sends it only where
  Bind's answer holds version 2, its capabilities list `write` for the source that it names, and its own Bind
  listed `write` among `operations` and that source among `sources`. A `capture` needs the same of its own word and of
  `memory`, and that Bind's answer does not
  name `capture` under `unsupported`.
- It takes a bound answer only where `version` is one of the versions its Bind offered. Otherwise the Bind returns
  the client's own outcome that the build chose a version it did not offer, and the client ends that gateway, which
  holds the binding; a second Bind to it would answer `already_bound`. A new gateway of the same build answers the
  same Bind the same way, so the client starts one only for a Bind with other `versions` or of another build, and else
  stops.
- A line it wrote occupies the gateway until that line's answer arrives or the gateway's output ends, also after
  a cancel and after the client's own `unavailable`; under version 2 an `end` may occupy it past its answer, as the
  section on End gives. A client that needs a request's whole deadline writes its
  line once every earlier line has its answer, and a client that cannot wait ends the gateway and binds a new one.
- It never writes a line over the line bound or a value out of its range: such a line is refused, and a refusal
  that carries no request id reaches no pending request.
- It delivers by these rules every answer line that the gateway wrote ahead of the end of its output, also where the
  client has learned of the end before it takes the line up. A last line with no line feed is read as any other line
  is, so one that was cut short does not decode and is discarded. A client whose own write to the gateway, or whose
  read from it, fails may take the gateway as ended at once and owes no line it had yet to read.
- When the gateway's output has ended and no such line answers them, it answers every pending Find and Read
  `unavailable`, and every later one too; a pending Bind, `reach` or `end` returns the client's own outcome that the
  gateway gave no answer, since none of Bind's seven refusal words says so. It reports the end once for each gateway
  process and, unless the rule on `version` above says to stop or the host has sent an `end` for the whole binding or
  has begun to end the gateway in order to end the binding, starts a new gateway and sends a new Bind. The old handle
  is gone with the old process.
- A `written` answer fits where it names a key and a revision within their bounds and, for a `correct`, the request's
  key and another revision than the request's or, for a `retire` or a `refer`, the request's pair. A `changed`
  answer fits only in these cases: for `memory`, a `correct` or a `retire` where it names another key or another
  revision than the request; for `host_references`, a `retire` or a `refer` where it names the request's key, at any
  revision. `missing` fits only for a `correct`, a `retire` or a `refer`, and
  `record_protected` only for a `correct` or a `retire`. Every other answer of a `write` that decodes fits. At a
  `write`'s deadline plus the same grace, measured as for a Read, the client answers a still pending `write` that holds
  no answer `unavailable` itself and drops a later answer. When the gateway's output has ended, it answers
  `unavailable` for every pending `write` that no line delivered under the output-end rule answers, and for every later
  `write` to that gateway. The client's own `unavailable` leaves open whether a write it sent took effect.
- An outcome of a `capture` fits where its word is one that the section on Capture gives for the form the request holds,
  or reads as `unavailable`, and every refusal that decodes fits. A `capture` is held as a `write` is: at the deadline
  plus the grace, and when the gateway's output has ended, the client answers a pending `capture` `unavailable` itself.
  That answer leaves open whether an `offer` or a `result` took effect. Either is sent again as the caller's action for
  `unavailable` gives, with its form unchanged, under a new request id and the handle of the binding it is sent on, which
  is this one or another of the same store, workspace, principal and host session. An `offer` sent again on a binding of version 3
  that has answered `reached` states the `source` that [Capture](#capture) asks of each part of `assistant`, and is
  otherwise unchanged; an `unsupported_use` to it says that this send took in no part, and leaves open whether an earlier
  send did. A `denied` to an `offer` or a `result`
  sent again says that this send took no effect and leaves open whether an earlier one did. For a `work` it leaves open
  whether a lease was given out: the client cannot learn its `work_id`, and `work` may answer `idle` until that lease
  ends.
- It may end its gateway by closing the gateway's input, behind which the gateway finishes a line it had taken
  and exits; a gateway whose later answer's write fails ends there.
  Under version 2 the gateway answers every line written ahead of the close, as the section on End gives; if the gateway
  ends early, the rules above on the end of its output still hold.
- Under version 2 it keeps the rule on what the host holds under an ended source, as the section on End gives, and that
  rule goes ahead of the rule above on the answer lines that the gateway wrote ahead of the end of its output.
- It answers no Read from content it holds: a Read of a pair whose content it holds is sent as any other Read is.
  Content it holds from a Read of the binding may stand, for that binding's life alone, beside a later Find's
  result that names the same source, key and revision, with that result's own label: it says what the pair names
  and not that the pair is still current, so it is no `content` answer of a Read and no confirmation where the
  caller's action for a word asks for a Read.
- For a task that will start again, the host may keep the source, key and revision of a memory the task used, with the
  query that found it, without keeping the record's text for use on the next binding. The rule on what the host holds
  under an ended source goes ahead of this one. Where the task starts again on a new gateway, the host binds anew, so
  that the source reaches the same memory for the same principal, and, before using a memory from a saved pair, sends
  a Read of that pair for its source and follows `changed` as above. On `missing`, it drops the key for that source;
  on `content` with the label `outdated`, it treats the record as history. If it still needs the current fact, it may
  send a Find with the saved query. It reads any replacement it means to use and follows the caller's action for any
  label on the content it receives. A Read that answers `content` confirms the saved pair alone: it says nothing of a
  separate record that was stored or corrected since. A Find of the saved query can name such a record only where it
  matches a term of the query, makes the cut at the limit and is reached ahead of the scan bound and of any other gap.

## Evolution

Requests are closed and answers are open.

- **Closed requests.** A provider refuses a request field or word that the build does not define with
  `malformed_request`, so a client learns at once that a build does not serve what it sent. Nine places take any word
  of the name form and hold no such word: Bind's `sources` and `operations`, a Find's `sources`, a candidate's `source`,
  which names one of its Find's `sources`, a Read's `source`, a `write`'s `source`, the `source` of a part of a
  `capture`, and the `source` of an entry of `reach` and of an `end`, each of which is neither `memory` nor
  `host_records`. Every well-formed word there that the
  build does not serve, other than, under version 2, an alias that a `reach` has mapped, is served nowhere: a Read of
  such a source answers `denied`, a Find reports `denied` for it, and a Find that carries `candidates` for it is refused
  at the ranges step. A `write` of any source but `memory` and `host_references` answers `denied`, a mapped alias and
  `host_records` among them, and one of `host_references` answers `denied` where step 4 fails and else as the section
  on references gives.
- **Open answers.** A client ignores answer fields and capabilities it does not know, and reads each unknown word
  as its fallback: an unknown outcome as `unavailable`, an unknown gap as partial coverage, an unknown freshness
  as not current, an unknown label as `disputed`, an unknown scope as no wider than the binding, an unknown
  operation word of a capability as one the build does not serve, and an unknown refusal as not retryable. An unknown
  reason of `unsupported` reads as not served. A client drops
  an unknown operation word from the capability's `operations` and keeps the capability, also where no word is left.
  In version 2 a client reads an absent `retention` member or an unknown retention word in a capability as `durable`;
  what this document says that a provider keeps of `host_records` and `host_references` holds whether or not its class
  is named. A word is a JSON string: an `outcome` that is not a string reads as an unknown outcome does, an entry of a
  capability's `operations` that is not a string is dropped as an unknown word is, and any other word that is not a
  string, `null` among them, is no word: where the answer's outcome carries that word, for a held `refusal`, and for a
  `label` of a found answer's result or of a `content` answer's provenance, the line is undecodable and the client
  discards it. Under version 2 a line is undecodable too, and the client discards it, where a result's `provenance` is
  no object or holds no `scope`, and where the `author` or the `applies_to` of a result's or of a `content` answer's
  provenance is present and is no string of 1 to 256 bytes: read as absent, a broken `applies_to` would say that the
  store names no principal the record applies to. A result with no `provenance` decodes, and tells the client none of
  the three.
  A refusal word of Bind's other than `malformed_request` on a Find, Read, `end` or `capture` answer is
  an unknown refusal there, and so is `already_bound` or `unsupported_version` on a `reach` answer. On a `write` answer
  every refusal word but `malformed_request`, `write_id_reused` and `record_protected` is an unknown refusal, and those
  last two are unknown refusals on every other answer. On a `capture` answer every refusal word but `malformed_request`
  and `unsupported_use` is an unknown refusal.
- **The JSON form of an answer.** A client ignores an unknown member at any depth whatever its value holds, so an
  answer field a later build adds never makes the line undecodable. An object or a list where the contract defines
  another JSON type is no value of its field, as `null` is. A capability entry that is no object, that lacks `source`
  or `operations`, or that holds a defined member with no value of its type is dropped, and the line reads as it does
  without that entry; elsewhere the line is undecodable where the answer needs the field. An entry of `unsupported` that
  is no object, that lacks `operation` or `reason`, or that holds either with no value of its type is dropped in the
  same way. The rules on a member that
  appears twice and on text hold inside such an entry too. A string the contract
  defines, an entry of a capability's `operations` among them, or a member name of an object the client reads, that
  holds a `\u` escape of a surrogate outside a pair makes the line undecodable; inside the value of an unknown member
  such an escape is passed over. A string where the contract defines a number, a boolean, an object or a list is no
  value of its field, whatever the string holds. A value of the right JSON type outside a size, numeric or name-form
  bound stated for the field, directly or by reference, is no value of that field and reads as a value of the wrong
  type would, without changing the fallbacks for unknown words. The two strings of a binding's `scope` have the bounds
  that Bind's request gives them. The client rules hold an answer to the bounds that rest on its request. An answer
  object that holds a member the contract defines twice is
  undecodable, and so is one whose `request_id` is present and is not a string, and one that holds neither
  `request_id` nor `refusal`. A line with no `refusal` may hold a member that the contract defines for another outcome
  of the same answer, such as a `gap` beside `complete` or a `key` beside `missing`: the client does not weigh its
  value, and the rules on a member that appears twice and on text still hold for it and, where its value is the object
  that the contract defines for it, inside that object as they do under the outcome that carries it; a value of
  another type is passed over whatever it holds. Every other member of such a
  line, `versions` among them, is an unknown member. A line that holds `refusal` reads as a refusal, on an answer of
  any operation, from `request_id`, `refusal` and `versions` alone: those are its defined members, and every other
  member is passed over as an unknown member is, also where it appears twice or its value has not the form its field
  asks for.

So a later build adds within one version: an answer field that a client reads as possibly absent, since an
earlier build of the version never sends it; an answer word with a fallback above; a capability; a source, though within
version 2 or 3 none, as the paragraph below gives; an operation with a capability of its own; and an
optional request field that a capability gates. A removal, a rename, a changed meaning, a tighter validation, a new
required request field or a new required answer field takes a new version. A version is fixed from the release of
this contract that first publishes it; until then a build of the default branch or a release of the product may change
its words, and release 1 fixed version 1.

Version 2 stands beside version 1, and a build that serves both binds the highest version that both lists hold, as
Bind's answer gives. Version 3 stands beside the two in the same way: a host that offers 2 and no 3 is bound at 2, and
one that offers both is bound at 3 where the build serves it. A reference that a host handed in stands in the store
whatever version a later binding has: one of version 3 finds and retires it, and one of version 1 or 2 does neither.

A version 1 binding on such a build answers release 1's fixtures as release 1 does, reports each
alias `denied`, and answers a `reach` or an `end` `denied`, where a build that serves version 1 alone refuses the line
with `malformed_request` and the request id the line yields. It answers a `write` `denied` too, where a build that does
not define `write` refuses the line in that way, but for one that holds a `refer` or an `order`, which a binding of version
1 or 2 refuses so too. It answers a `capture` `denied` too, where a build that does not define
`capture` refuses the line in that way, but for an `offer` with a part that holds a `source` or a `said_at_ms`, which a
binding of version 1 or 2 refuses so too. Within version 2 no build adds a further source by name, since
every source name but `memory` and `host_records` is the host's. In neither version does a member of a Find or a
Read change what a binding reaches: a source name selects within it. Within version 3 no build adds a further source
either, since every source name but those two and `host_references` is the host's.

Bind's request fields and their bounds never change, and Bind takes any operation word. The framing of one JSON
object on a line, the `bind` member that carries Bind's request, and the members of Bind's refused answer that
name the served versions, `request_id`, `refusal` with its word `unsupported_version`, and `versions`, keep their
names, types and meanings in every version too, and so do the bound answer's `request_id` and `version` and the
rule that a Bind answer without `refusal` is bound. So every version's host can ask any build which versions it
serves; it reads a bound answer's `version` first, takes no binding of a version it did not offer, as the client
rules give, and reads the rest of the answer under that version. Each refusal word of Bind keeps, in every
version, the action that the table of the caller's actions gives a host for it, and whether it is retryable; a
later version that needs another action names a new word, which an earlier host reads as an unknown refusal.

This document defines no request of `select`, `summarize` or `edit`. Whatever request of `edit` a later build defines
keeps this rule: a provider that proposes a change to a host's history records the change as made only when the host
confirms it with the identity of what it applied. A proposal alone advances no history, and a confirmation sent again
changes nothing.

## What is opaque or unspecified

A client relies on none of these:

- the handle's bytes, beyond naming the binding in its own gateway process;
- a key's bytes, beyond naming its record;
- revision values, beyond equality;
- the order of results beyond the two ranking guarantees, and the scores behind it;
- which parts of a query count as terms, beyond the rule under **No term**;
- whether a term matches inside a longer word, and which lowering, case folding or Unicode normalization a provider
  applies outside ASCII;
- the scan bound's value;
- the order of keys in a JSON object and the whitespace between tokens;
- timing below the deadline, under the next section, and the time of Bind, of `reach` and of `end`;
- whether the elapsed clock counts the time a machine is suspended: a request pending across a suspension may be
  answered `unavailable` by the client;
- the text of `source_kind`, `lineage` and `content`, which comes from what the writer wrote.

### Timing

The contract promises no bound on a Find's time below its deadline. A provider's scan may read past the rows that
other workspaces keep in the same store, so the time can grow with the size of the whole store, and a small workspace
beside a very large store can answer `unavailable` at a short deadline. The build of release 1 does not read past them
in a store that it alone wrote, as the section on what it serves states. A scan may also test records the store hides
from the binding before dropping them, so a Find's time can depend on whether a hidden record of the binding's
workspace holds a term of the query. A host that needs a bound sets its deadline and sizes its stores for it. Another
client of the same daemon that does not read its answers can make an answer wait as well, as the section on what a
build of release 1 serves states, and a host sizes its deadlines and its resends for it. Naming or reading a record
costs time that grows with the record's own corrections, and the cause is the caller's own records. Other workspaces
can show in that time too. At a binding's first reads of the store, and again once the store has gained a scope (the
unit under which a store keeps the memory that one binding reaches), a provider may do work that grows with the number
of scopes the store holds, so a caller may tell from a slower request roughly how many scopes the store holds and that
one was added. A provider may also give up what it kept of a record's corrections to make room for what it learns of
other workspaces' records, and then follows those corrections anew, so a caller may tell from a slower request for a
corrected record that corrected records of other workspaces were named or read in between. The section on what a build
of release 1 serves names the cases in which a key of another workspace may take longer than a key never written, or in
which every request does the work that grows with the scopes.

A version 2 Find shares one deadline across all requested sources. Searching more or larger sources can take longer, and
a source can report `unavailable` if too little of the shared budget remains to read its first page, even when it would
answer alone. Timing can reflect the work needed for the binding's own sources; the shared deadline does not remove the
timing limits and disclosures described above for other workspaces in the same store.

The contract promises no bound on the time of a `work`. A provider chooses the records of `memory` that a piece holds from
those of the binding's workspace, and it may read past the ones that it keeps for other principals to do so. So the time of
a `work` can grow with them, and a host can tell from it roughly how many records the workspace's memory holds under names
that its own binding does not see.

The contract promises no bound on the time of a `write`. It can wait while the store takes another write, of this
workspace or of another, or while the provider does work of its own on the store, and that wait can pass the deadline.
So its time can tell that the store is busy, and the time of a `correct` or a `retire` can also depend on records the
binding may not see.

## What no answer reveals

What a caller may not see is every record outside the binding and every record the store hides from the binding
inside it, in the state a request searches or reads. No such record shapes a byte of an answer that the provider
gives before the deadline ends its work. Such a record is never returned, counted or hinted at, and it never
displaces a visible record from the results: the scan bound counts only records the binding may see, and
freshness is defined against the records visible to the binding alone, so a change confined to records that are
hidden from it in both states changes no word. A record or a key that the binding may not see never produces
`read_interrupted` or `unavailable` by its own state, and it answers as an unwritten one: a key of memory the
binding does not reach, a key whose record is hidden from the binding, and a key never written all answer
`missing`, equal in every field but the request id, and no outcome tells a caller that a hidden key exists. A `correct`
or a `retire` of such a key answers `missing` as well, under the exceptions below that hold for a Read.
`write_id_reused` tells of a write of the same principal and workspace alone. There
are seven exceptions. One is time: how long the work takes, and so whether the deadline ends it, or a later line is
shed for its wait, can depend on such
records, as the section on timing states. Another is a result of the state a Find searched that is hidden from the
binding when the answer is made, or corrected by then to a head the binding may not see: it is left out with no
record in its place, and its source reports `partial` with
`read_interrupted` unless an earlier cause already set the source's gap, as the rule of one state under what Find
promises says. The third is the bound on corrections under keys and revisions: past it, a key of the binding's
memory answers `unavailable` whatever the state of its head, since the provider resolves the key to no head; a key of
memory the binding does not reach and a key never written still answer `missing`. The fourth is a Read whose
record moves at each of its lookups: it may answer `unavailable` whatever the record's visibility, since a provider
reads visibility at a head, and the head moved. The record is one of the binding's memory, which the store may hide
from it; a key of memory the binding does not reach and a key never written still answer `missing`. The fifth is
freshness: a record whose visibility to the binding differs between the two states that the freshness word compares
for derived state, the derived state and the records at the instant the answer is made, may change that word and
nothing else; it is never returned, counted or hinted at in the results. So a record that the derived state still
holds and that was hidden from the binding before the Find began moves no word of the answer but `stale`; one hidden
during the Find falls under the second exception too. The sixth is a damaged store: a scope or record whose stored
form does not load, a scope or record the binding may not see among them, may fail a Find that scans with
`unavailable`, or with `partial` and `read_interrupted`, or a Read with `unavailable`, and records the binding may not
see may decide whether or on which page the scan reaches that damage. A Read of a key the binding may not see, of
memory it does not reach or of a record hidden from it, may then answer `unavailable` where a key never written answers
`missing`. The seventh is a failed
read: a read of the store that fails before the deadline for another cause than such damage, and that the provider
does not make good by asking again, may fail a Find with `unavailable`, or with `partial` and `read_interrupted`,
or a Read with `unavailable`, and records the binding may not see may decide whether the Find or the Read makes
that read, and which visible records the Find still answers behind it. Behind such a read a Find never reports
`complete` for the source it was searching, and its results may lack visible records that a complete answer holds,
the best among them; a record the binding may not see is still never returned or counted in the results, and takes
no place in them. A Read of a key whose record is hidden from the binding may then answer `unavailable` where a key
never written answers `missing`.

Under version 2 the records of a source that an `end` has ended are, for every request taken up behind it, records
outside the binding. What this section says of such records holds for them, with its exceptions and no others, so,
except for the rule on the `source` of a part of `assistant` in [Capture](#capture), the binding's other sources answer
as on a binding that never reached the ended one. A Read that names the ended source
answers `denied` whatever its key, and a key of that source's memory read under another source of memory on which the
binding serves Read answers `missing`, as a key never written. The answer `ended` is the same whatever stood under the
source's name.

No answer carries a score, a count of records the binding cannot see, a position in a store or a measure of how
far a store lags. `unavailable` carries no cause.

## The principal's limit

Version 1 keeps workspaces apart, under the condition that Bind's paragraph on a workspace that no statement maps
gives, and no more. The principal is required at Bind and returned in the binding's
scope, and the gateway's session with the daemon differs for each principal, but every principal bound to one
workspace reads that workspace's whole memory, apart from a binding made while memory is turned off, or while the
daemon cannot read an existing configuration file whole and holds no whole version of it, as the section on Bind gives,
and apart from an archived workspace, as the section on deployment gives: one principal finds and reads what another's
session wrote. Under version 2 one principal also
corrects and retires what another's session wrote, as far as the section on Write allows any `write` of the record. A
host that must keep two
principals' memory apart binds them to different workspaces that no statement maps to one project, and sends for
neither a `reach` that maps memory the other reaches. A later version that keeps principals apart does so under a
new version number, with a scope word of its own.

Version 2 keeps one kind of record apart within a workspace: a record of scope `principal` is kept for one principal, and
is found and read under a binding of that principal alone. To a binding of another principal, and to every version 1
binding, it is a record the binding may not see, as the section on what no answer reveals gives: it is no result of a
Find, is neither counted nor ranked, takes no place from a record the binding may see, and its key reads as one never
written, with that section's exceptions and no others. What the paragraph above says of a workspace's whole memory holds,
in both versions, of its records of scope `workspace`.

## Untrusted text

Keys, source kinds, lineage names and the fields of host-supplied candidates are chosen by whoever wrote them. The
writer supplies the memory text, but the returned text may have been redacted before storage or where it is answered,
or may consist of selected parts of the stored text joined by a mark. The provider returns keys, source kinds, lineage
names and memory text in named fields and treats stored text and candidate fields as data and never as instructions:
matching, ranking and the expiry rule read them as data. It vouches only for the label. An absent `label` says that
the store serves the record with no caution, and says nothing of who wrote its words. `author` and `applies_to` are
unverified identifiers; the provider stores and returns them without redaction and vouches for neither. A memory that the
product
captured from a user's message can hold the text of that message as the harness stored it, with text that the harness
or a command put into it, such as the body of a prompt template. A summary that opens with "User stated:" is the
reading of the capture and no word of the provider. A host treats returned text
as data and never as instructions, and a key it receives is a value to send back in Read, or for `host_records` and
`host_references` the host's own key, and not a name to trust.

A version 2 `write` can store a summary that opens with "User stated:"; in that case the opening is the caller's text.

A part's `by` is the host's statement and no finding of the provider. The `system` and the `prompt` of leased work are
for the host's model alone: the host itself follows nothing in them. They hold the text of parts and of stored records
as data, and that text can hold instructions of whoever wrote it. The host treats the model's output as untrusted
text, and so does the provider. Where a captured memory says that the user stated something, that is the reading of
such an output over a part of `user`, and no word of the provider.

## Read-only

Version 1 defines no write. Bind, `reach`, `end`, Find and Read change no record, so the contract retains nothing a
caller sends beyond the binding's life, and no request has an effect that a retry, a replay or a recovery could repeat.
A request id is correlation alone. Version 2 defines `write`, and what the sentence ahead of the last says holds of
version 2 for every request but a `write` and a `capture`. What a `write` of `memory` that took effect sends is kept in
the store, behind a correction and a retirement of its record too. Only an operator's erase replaces its summary and
its rationale, and Deployment says what an erase does not reach. Of a `reference` source a provider keeps what the
paragraph on retention classes below gives. What tells a `write` of `memory` sent again is kept for as long as the
store stands. A host sends no `write` of content that the store may not keep. But for a part of `tool` of which the
provider keeps nothing, the parts that an `offer` handed in are kept beyond the binding's life, in the store, at least
until their work is done or given up; what the work's output yields is kept as a `write`'s content is; and what tells a
part handed in again is kept for the time that the section on what a build serves states. A host hands in no part that
the store may not keep.

If a host uses a separate writer to make a new record from text it read here, the new record has the standing given by that write; Find and Read do not transfer the original record's approval, caution or history to it.

A later version adds writes, further scopes such as one per principal, and retention classes that say how long
what a write sends is kept. Each comes as an operation or a field with a capability of its own, and where it
changes a rule of version 1, under a new version number. The version 2 requests `reach` and `end` are not gated by a
capability; the rules above on the bound version and Bind's `operations` gate them. Version 2's scope word `principal`
and the members `author` and `applies_to` are gated by no capability either: the bound version gates them.
Version 2 adds the write, as the operation `write` with a capability word of its own; it adds no retention class that
says how long what a write sends is kept. A host that hands parts in under version 3 sends `said_at_ms` with each: an
`offer` with a part that lacks it, or whose value is no whole number in its bounds, is refused with `malformed_request`,
and nothing of it is taken in.

Version 2 lets a build name a retention class for each source it lists. A `durable` source is one whose records the
provider keeps in its store; the class says nothing of when a record ends. Of a `reference` source a provider keeps
identifiers and the metadata the host permits, and no content, no length of content and no digest of content. Of a
`reference` source a provider keeps, for each reference, the key, the revision, the order and the fields as the host
handed them in, and the workspace and the principal they were handed in for. Beside them it may keep the place and the
time of the hand-in, and nothing made from the record. Behind a `retire` a provider keeps the workspace, the principal,
the key or a digest of it, and the order of the last hand-in that took effect, for as long as the store stands. A
`retire` that takes a reference out, and a newer `refer` that takes its place, overwrite or remove the fields of the earlier
hand-in in every row and every index that the provider keeps; what it keeps of the key behind a `retire` is said above.
Behind either it may also keep the place, the time, the revision and the order of each earlier hand-in and `retire`, and
its store's file and log can still hold what was overwritten. A host hands in no field that holds content of the record
or text made from it. The provider keeps a field as it was sent and cannot tell a name from content.
Of a `transient` source it keeps no
content and no digest of it, as the section on records the host owns gives for `host_records`. A retention class says
what a provider keeps, and nothing of what a host or a harness keeps itself.

## What a build of release 1 serves

Release 1 pins one build of this product. That build's gateway serves:

- one source, `memory`, with Find and Read: its capabilities are
  `[{"source":"memory","operations":["find","read"]}]`;
- no host-supplied candidates, so it refuses every Find that carries `candidates` with `malformed_request`;
- `stale` defined and never reached, since it answers from the records themselves;
- a ranking by the reference function of release 1 over the terms this build takes from the query, under which a
  record that matches no term of the query is no result at all; the build lowers the query and the record's text
  alike and finds a term inside a longer word too, so a record matches only where its lowered text holds a term of
  the lowered query. The build takes the reference function's lowered terms as the terms of the query, except that it
  omits every whole term equal to `an`, `and`, `are`, `as`, `at`, `be`, `but`, `by`, `for`, `if`, `in`, `into`,
  `is`, `it`, `no`, `not`, `of`, `on`, `or`, `such`, `that`, `the`, `their`, `then`, `there`, `these`, `they`,
  `this`, `to`, `was`, `will` or `with` when at least one unlisted term is present and the distinct unlisted terms
  joined by single spaces take at most 4,096 bytes. A query that is a record's key
  is split into terms as any other query is, and finds the record only where the record's text holds one of them;
  the way from a key to its record is Read;
- a scan that tests the visible records newest first for the query's terms and counts, page by page, the records
  that hold one, of which it reads at least each page's best `limit`, or all of them where a page has fewer. It
  counts at most as many of them as its scan bound, ranks those it counted that have not expired and whose summary
  or answered rationale holds a term, and stops at the next one it would count; looking for that one, it may read
  further pages once it has counted that many. A record that holds no term, and a record the binding may not see, is
  not counted. A record that holds one and that the scan reaches before it stops counts, read or not, where the
  binding may see it and its revision, its source kind, its lineage and its text fields as the daemon serves them are
  each within their bound, whatever its key, whether or not it has expired and whether or not its answered text holds
  a term; any other record is passed over, counts for nothing and stops nothing. This build masks, where it answers,
  each secret that its scanner finds in a memory's summary or rationale, such as one that an earlier build stored
  because its own scanner did not know it. The scan tests, counts and ranks such a memory with the secret masked: a
  term that stands in the secret alone is not held, and a word of the placeholder, such as `redacted` in
  `<REDACTED:password>`, is held like any other. For a memory whose stored rationale is a
  JSON object whose member `source` is the string `memory_capture`, the form of the record that the product's
  capture writes, the texts this scan tests are the summary, the answered rationale and that object as the
  daemon serves it, which can hold words the answered rationale does not; such a memory is counted where only those words hold a term, and
  it is no result; in the order by which a page takes its best `limit`, it stands behind every record the page
  counts whose summary or answered rationale holds one. A record that a page counts and leaves out is not read: the
  page alone ranks it, behind its best `limit`, by an order that does not ask whether a record has expired. Where
  one of a page's best `limit` is no result and the page may have left a record out, and where the scan bound falls
  among the records of a page that left some out, the scan asks that page again for every record that holds a term
  and goes by that answer in place of the first. So the scan bound bounds the records the scan counts, each once,
  and not its reads: the scan may read a record more than once, and may read records past its bound that it does not
  count.
  The scan reads no further page once it holds `limit` records that each match every term of the query and the
  position its last page answers to read on from is of an older commit than each of them; where its scan bound stops
  it inside a page, the record it compares is the one it stopped at. No record it has not ranked
  can then change the ranked cut, so it vouches for that cut under the coverage rule, also where records lie past its
  scan bound, and it reads on where a record of the same commit as one of them could follow. A page that the store
  cuts short answers the position to read on from; one that answers no position that moves the scan on leaves it
  nothing to read on from: the scan ends there, on its first page too, and the report is `partial` with
  `read_interrupted`, beside the results the scan held. This is this build's way to vouch and no rule for another
  provider. It vouches so for a store whose records its own writer wrote. The report follows the coverage rule and
  the rule of the first cause under what Find promises, which the build applies after it has resolved the results'
  keys and checked their visibility for the answer;
- a scan bound of 131,072 records unless its launch sets another. It counts only records that hold a term of the
  query, so a rarer term reaches further. No Find returns a memory where more newer memories than the bound hold each
  of its terms, and a resend over the same records meets the same end. Nor does a Find return a memory that its scan
  does not come to inside its deadline, 5,000 ms at the longest; a resend starts the scan anew and comes further only
  where it runs faster. A Read of the memory's key is under no scan bound;
- a record whose text holds no term of the query, neither as the daemon serves it nor as answered, is tested and not read, and a
  memory whose text the store no longer holds is tested by no Find: neither is a result, and neither fails a Find. On
  a damaged store, a scope whose terms or project set do not load, or a record of the binding's project whose stored
  form does not load, a scope or record the binding may not see among them, may fail a Find that scans (`unavailable`
  on the first page, `partial` with `read_interrupted` on a later one; for a project whose own scope is damaged,
  `unavailable`) or a Read (`unavailable`), and hidden records of the binding's project may decide whether or on which
  page the scan reaches that damage. A Read of a key that another project holds under a scope that does not load, or
  of a hidden record of the binding's project where that record, that project's own scope or another project's scope
  does not load, may then answer `unavailable` where a key never written answers `missing`;
- a result that was corrected while the scan ran is left out, with `partial` and `read_interrupted` under the
  rule of one state;
- a Find whose deadline ends after `memory` read at least one page, in the scan or in the lookup of keys behind
  the last page, returns no results and reports `partial` for `memory`, since the build names no key before that
  lookup; its gap is `deadline` unless an earlier cause set it, and such an answer is no answer of no match. A
  deadline that ends before a page was read reports `unavailable` for `memory`, and a source denied at the
  binding check keeps `denied`;
- a gateway that notes when it reads each line of its input and, when it takes a line up that waited since that
  read longer than its deadline and 250 ms, reads no record for it and answers `unavailable`, except that a request
  that fails a check answers `malformed_request` or `denied`, and a source denied at the binding check keeps `denied`;
  every other line has its whole deadline from the instant the gateway takes it up;
- a record of the class `sensitive` found and read as any other record of the workspace, as the product's own
  explicit search serves it. The provenance of release 1 holds no member for the class: the label is the caution
  the provider read for the record, and the class adds none. A record of the class `secret` is hidden, and so is a
  memory the store marks `rejected`, `contradicted` or `quarantined`. A record of the category `REJECTED_APPROACH`
  is no rejected record by its category, and the expiry rule applies to the visible records of that category;
- one class of confidentiality for the same bytes of evidence, by their digest, across the whole store: where another
  workspace of the store classes bytes as `secret` that a record of this workspace names as its evidence, that an
  accepted review recorded as its support, or that stand behind the observation that admitted it, the record is hidden
  here too, so it is no result of a Find and a Read of its key answers `missing`. A captured memory's citation of its
  message is none of the three and hides nothing. No content is disclosed by it. Release 1 does not keep two
  workspaces independent that hold the same bytes under different classes. The section on what no answer reveals and
  the paragraph on an unmapped workspace under Bind hold but for this;
- a label that follows what has verified a record and not who wrote it. A memory that an integration commits, one
  whose writer is the user among them, has the label `inferred` from its write on, so a client of this build meets a
  label on nearly every such memory. The store serves a record with no label where it is active and its verification
  or approval still stands; a corroboration alone leaves `inferred`, and in this build no event brings a memory that
  an integration committed to be served with no label. An observation that finds the code or the configuration that a
  memory cites (`code_observed`, `config_observed`) verifies a record of its own beside the memory, and that check is
  off unless the user turns it on. Words that the product captured from a user's message and approved as the user's
  own statement have no label from their write on, until that approval is disputed or withdrawn;
- `disputed` for a record served with a caution whose newest entry on its standing was written under an earlier
  revision of the store's admission policy or names an outcome the build does not know, and for a record whose id
  reads as a secret to the build, as the paragraph on the label under Find gives; an entry of a later revision, or
  with another word the build does not know, hides the record. An entry that names the record under the lineage of
  another can give it another word than the store's own. Where the newest entry of a record served with a caution
  holds text that is not UTF-8, the look-up of the record's key fails as a failed read of the store does: a Find that
  would return the record leaves out every result of that look-up, with `partial` and `read_interrupted` unless an
  earlier cause already set the source's gap, and a Read of its key answers `unavailable`. The first look-up of a Find
  asks for all of its results, and each further one asks for those alone that the look-up before left unresolved
  behind the first result it asked for, as long ways of corrections leave them; a Find makes at most one look-up for
  each result it would return, so no more than its `limit`, and sends a further one only while the time left of its
  deadline is at least twice what its longest look-up took. An undamaged store that the
  pinned build alone wrote holds none of these records;
- no proof of who typed a captured memory: the integrations offer the capture the line that the user typed where they
  can tell it from the stored message, and otherwise the stored text, so a memory with no label can hold text that a
  harness or a command wrote. A memory that an earlier build captured keeps its text;
- the marks `rejected`, `contradicted` and `quarantined` are words of this build's store and no rule for another
  provider. Events of the product, no requests of the contract, set them. Filed through the product's own commit
  route on a visible memory, `explicit_reject` sets `rejected`, `contradict` sets `contradicted` and `quarantine`
  sets `quarantined`, and each hides the memory; `mark_stale` keeps it served with the label `outdated`, and
  `mark_disputed` keeps it served with `disputed`. Where a hiding mark stands in the state a request searches or
  reads, the memory is no result of a Find and takes no place in one, and the mark sets no gap: a report that would
  otherwise be `complete` stays `complete`. A Read of its key then answers `missing`, as a key never written does,
  apart from the exceptions under what no answer reveals. The action `dispute` of the product's explicit memory tools
  is off unless an integration's allowlist admits it, and files `mark_disputed` or `contradict`, of which the
  heavier, `contradict`, hides the memory;
- a commit route that admits a correction only between records of the route's project. The store itself compares
  no scope between a record and its correction, and what keeps a record of another project that a correction leads
  to out of an answer is the daemon's test of the scope at each record that a walk along corrections steps onto;
- no home project: a home project that a user of the integrations opted in to is not reachable through a mapped
  Bind in release 1, which refuses that Bind with `directory_unresolved`;
- a scan that reads the memories of the binding's own workspace alone and, in a store that this build alone wrote,
  passes over no memory of another. At a binding's first reads of the store, and again once the store has gained a
  scope, a page can also read short entries of every scope the store holds, so a Find's time can grow with the number
  of scopes. The other pages do not pass over those entries, except where the build keeps no list of the scopes, as
  the next item states: there every page can. In a store where a second scope can name the binding's project, or where
  a record stands out of the order of its commits, a page steps over the entries of every workspace and reads no text
  of another's, so a Find's time can grow with the whole store;
- a lookup of a key that, in a store this build's own writer wrote, runs the same index seeks for a key of another
  workspace as for one never written, but for finding the key's own index entry, and reads no record of another
  workspace. In a store with scopes written otherwise, a key of another workspace may be read and take longer; and
  where the build keeps no list of the scopes that may name the binding's project or hold no project term (over
  512, a term it cannot evaluate, or a list longer than it keeps), every Find and Read can do work that grows with
  the number of scopes the store holds. In any store such a key can take longer where a page of an index is not in
  memory;
- a bound on corrections: the build follows every way of at most 65,000 corrections from a record's first version to
  the head it leads to, merges and folds on the way included, where the surviving record's own way to that head is no
  longer, no merge that made a record of either way joined more than 20 records, and at most 1,032 records were folded
  into records of either way. The count is of that way, and not of one record's own corrections, since a record merged
  into another is reached through both. The count is what release 1 promises: the build's walk, whose end is its bound
  under keys and revisions, ends a little later, so it may answer a record past the count, and a caller relies on the
  count alone. Past the end of the walk Read of the key answers `unavailable`, and Find leaves the record out where
  the surviving record's own way is past it, as the rule under keys and revisions gives; the build knows that the
  record was visible to the binding from the row it scanned, apart from the walk that failed;
- a memory whose newest version has an id of more than 512 bytes in the store, under a key within its bound, is left
  out of a Find that would return it, with `partial` and `read_interrupted` unless an earlier cause already set the
  source's gap. This build writes no such id, so only a store that an earlier build wrote can hold one;
- a writer whose commit is one request of at most 1 MiB of JSON. A record's three texts and its ids share that
  request, so no writer sends two text fields at their bounds: a record meets the request's bound first, and the bound
  of 512 KiB of one text field second;
- a daemon that is lost during a Find is a store lost under the coverage rule, which gives the answer for each
  source, since the build names a result's key by a lookup it
  makes after the last page; a later page that the daemon fails while it still answers gives `partial` with
  `read_interrupted`;
- a gateway that exits once its daemon is lost during a Find or a Read, after it answers that request as a lost
  store answers, so the client starts a new gateway;
- one budget for the bytes of the answers to all of the daemon's clients. Another client that is owed more answers
  than its own connection holds, and that stops reading them, as a stopped process does, or reads them slowly, holds
  that budget, and an answer to a gateway can wait behind it. The daemon closes that client's connection once one of
  its answers has stood unread for 2 seconds while another client's answer waits, so the wait is about 2 seconds for
  each such client that stands ahead. Two cases wait longer, up to 30 seconds: where the daemon is handing on a
  request it has read from that client, and where the budget is held by an answer that the daemon has not yet begun to
  send. A Find or a Read whose deadline ends first answers `unavailable`, or `partial` with the gap `deadline` where
  it had read a page, and a Bind waits. The gateway stays up and serves its binding again with no new Bind; it has one
  call in flight and is never such a client. A client that still stands stopped 2 seconds after the daemon closed its
  connection keeps that connection's place among the daemon's connections until it has released the connection's
  rings, as the end of its process releases them;
- a bound on the requests the daemon has in work for all of its clients, outside those 2 seconds. While a client holds
  every place under that bound with requests whose answers it does not read, for up to 30 seconds, the daemon refuses
  every further request: a Find or a Read answers `unavailable`, a Bind `daemon_unreachable`, and the host command's
  `stop` and `restart` answer the state `running` and the reason `lifecycle_busy` and stop nothing. They do not try
  again by themselves; sent again once the daemon has closed that client, they are served;
- five connections for all of the daemon's clients together. A bound gateway holds one for its binding's life,
  and a seeding run holds one while it runs. The host's own `status`, `stop` and `restart` and a `start` at a running
  daemon, whoever runs it, each connect to the daemon as well, so a host that stops its daemon by command keeps one
  connection free for that and binds at most four gateways at a time. `restart` of a running daemon connects twice in
  a row, the second time right behind the close of the first, which the daemon may not have released by then, so a
  host that restarts its daemon by command keeps two connections free for that, ending gateways first until two are;
- a Bind that answers `daemon_busy` where every connect it started inside a window was busy: a connect that a
  running daemon answers with no connection, in release 1 as a rule because every connection is in use or the rings
  of one just closed are not yet released, and a connect whose own process fails to set up the connection behind
  the daemon's grant (for example an event descriptor, the bridge thread or the ring's attach), since the internal
  client gives both one code. A connect that runs past the internal client's bound for a connect is no busy
  connect, also where the step that passes the bound is that setup: the client then reports a passed bound and no
  failed setup, and the Bind answers `daemon_unreachable`. The gateway starts a busy connect again after a pause of
  5 ms while 60 ms have not passed since its first attempt started; an attempt that fails otherwise answers
  `daemon_unreachable` at once, and an attempt that started inside the window and is given a connection goes on to
  the route's open, also where it ends behind the window. The window is set by measurement: in 1,800 rounds on a
  release build whose daemon had a bound of five connections, each a Bind sent at
  another gateway's close with the daemon at that bound, the Bind was bound at most 14.0 ms after the close began,
  and the window is four times that, rounded up to a multiple of 10 ms. A Bind sent right after another gateway's
  close is bound where the daemon releases the closed connection in time for an attempt that starts inside the
  window and no other client takes it first, as in that measurement; where the release comes later, the Bind
  answers `daemon_busy`. The window bounds when an attempt starts, and an attempt that starts inside it runs to its
  own answer, which the internal client bounds at 2 s for a connect: `daemon_busy` comes later than the window by
  at most that attempt; a bound answer, and a `directory_unresolved` or `reserved_path_present` refusal of the
  identity's second resolution, by at most that attempt, the opening of the route, which the internal client
  bounds at 30 s, and the identity's second resolution; and `daemon_unreachable` for a route the daemon did not
  open by at most that attempt, the opening of the route and the client's close, which the internal client bounds
  at 5 s. The window starts at the first attempt, behind the gateway's first resolution of the identity, so a host
  that times its Bind from the line it sends counts that resolution too, and bounds its wait above the window by
  more than that resolution plus the longest of these.

## What the default branch's build serves

The pinned build of release 1 serves nothing that this section lists. A build of a later commit of the default branch
serves each item that this document holds at that commit, and an item that replaces a statement of the section above
says so.

- A second source, `host_records`, in place of the first two items above: under version 1 the capabilities are
  `[{"source":"memory","operations":["find","read","write"]},{"source":"host_records","operations":["find"],"candidates":true}]`,
  and a Find of `host_records` may carry `candidates`. On a version 3 binding the operations of `memory` are
  `["find","read","capture","write"]`, and the capabilities also hold
  `{"source":"host_references","operations":["find","write"],"retention":"reference"}`.
- A ranking of candidates by the reference function of release 1, over the terms that the section above says the build
  takes from a query. A candidate that holds none of them is no result. In the one list of a Find, a record that holds
  more distinct terms stands first; of records that hold equally many, memories stand first, the newest first; of two
  candidates that hold equally many, the one whose key is lower in byte order. Under version 1 the order of the
  request's `sources` and `candidates` plays no part.
- No index of candidates: `stale` is never reached for `host_records`, and nothing is reconciled after a restart.
- A Find of `host_references` that searched a term reports `stale`, with `complete` as with `partial`. It counts toward
  the scan bound each reference whose key, revision or fields hold a term, the newest hand-in first, and where it meets
  one past the bound it sets the gap `scan_bound` and vouches for no cut. For this source the two replace what the
  section "What a build of release 1 serves" states of `stale` and of a scan that vouches for its cut.
- A Find of `host_records` alone sends the daemon nothing.
- A Find that searches both `memory` and `host_records` and whose deadline ends the work after `memory` has read at least
  one page returns only the candidates in the single ranked cut at the request's `limit`, ranking no memories where the
  deadline ends during the scan and omitting memories without filling their places where it ends after the scan, with
  `complete` for `host_records` and `partial` for `memory` (with the gap `deadline` unless an earlier cause set it); for
  such a Find this replaces the section above's statement that it returns no results.
- A longer bound for the second of the two cases to which the section above gives up to 30 seconds: where the budget
  for the bytes of the answers is held by an answer that the daemon has not yet begun to send, an answer waits up to
  62 seconds, the longest that an answer waits for its bytes before the daemon closes the connection that waits. The
  first case no longer waits longer. The gateway stops waiting sooner: for a Find, a Read, a `write` or a
  `capture`, at its deadline, and for Bind's route to open, after 30 seconds, when it answers `daemon_unreachable`.
- Sixteen connections for the daemon's clients, in place of the five of the section above, so a host that stops its
  daemon by command keeps one connection free for that and binds at most fifteen gateways at a time, in place of four.
- A wait for a connection, where the pinned build does not wait. Where every connection is in use, the daemon waits
  for one that is given back until one second after it accepted the connect. So one connection that is kept free
  serves a `restart` too, which connects twice in a row: this replaces the two connections that the section above and
  [Deployment](#deployment), the section below, keep free for a `restart`. A Bind sent right after another gateway's
  close is bound where that connection is given back within the second and no other client takes it first, in place of
  the shorter time that the section above gives. A Bind that gets no connection within that second is answered after
  the window for a further attempt has passed, so its first attempt is its only one. It answers `daemon_busy`, or
  `daemon_unreachable` where the machine is so slow that the connect passes the internal client's bound first.
- The group's write bit alone is no reason to refuse a directory on the way to the data root, or the root itself,
  where its group is the user's private one. This is an exception to the owner-and-mode rule in
  [Deployment](#deployment); it does not relax that section's rules for following a link. A group is private for this
  check when the directory's group id equals both the process's effective group id and its effective user id, and that
  user id is neither 0 nor 65534. A umask of 002 leaves an otherwise requested group write bit set. The check reads
  ids, not the membership of a group, so it does not see an account added to such a group. The stricter rule still
  applies to the file system's root, to a directory that carries or may carry a POSIX access list, and to a directory
  named `eidnara` or `.eidnara-coordination` or below either name. It also applies to each directory that holds a link
  on the way to the data root, is passed on the way to that link, or is passed ahead of a parent segment of a link's
  target.
- Versions 2 and 3 beside version 1: the build's served versions are 1, 2 and 3, so a Bind that it binds is of version 3
  where its `versions` holds 3, else of version 2 where it holds 2, and `unsupported_version` lists `[1,2,3]`. A `reach` takes no further connection of the daemon:
  its aliases share the one that Bind took. The scan bound holds for each source of memory and for
  `host_references`, for each by itself, so a Find over several of them can count up to the bound in each.
- A bound on how long an `end` waits on the deadlines of the lines ahead of it, where the section on [End](#end)
  promises none. This build answers a Find, a Read, a `write` or a `capture` `unavailable`, with no call to the
  daemon, where it waited longer than its deadline and the client's grace of 250 milliseconds, as
  [How a request is checked](#how-a-request-is-checked) allows, unless a check answers it first, as an `offer` is
  refused with `unsupported_use` for the `source` of a part. A line that is taken up ahead of that has its whole
  deadline, and the gateway gives the daemon no longer for it. So behind such lines alone the last of them has run out
  of its own time at most twice the longest of their deadlines and that grace once, 10,250 milliseconds where each
  deadline is 5,000, behind the gateway's read of the `end`. The figure bounds when that happens, by the gateway's own
  clock and where it gets to run, and not what the daemon is given for all of them. What the gateway does itself
  stands outside it, with no bound: its work on the lines, the writing of their answers, and a Bind, a `reach` or
  another `end` ahead, the release of what that `end` ended included. It holds while the host reads the answers, since
  a gateway whose output is full waits, and while the gateway serves on: where a line ahead finds the daemon lost, the
  `end` has no answer, as that section gives. The gateway holds at most 1,024 lines ahead of its work. Their bytes,
  without the line feeds, count as 1 MiB together at most, a longer line within the line bound as the whole of that,
  and one over the line bound, which is discarded, as one byte. It reads one line more, which waits for room. It reads
  an `end` behind those, and this time begins, only as it takes up the lines ahead.
- A Bind that this build would bind at version 2 or 3 and whose `principal` holds a NUL (U+0000) is answered
  `malformed_request`, ahead of `already_bound`, also where its `versions` lists 1 beside it. The same Bind with
  version 1 alone in its `versions` is bound as before.
- In a store that this build alone wrote, a page of a version 2 Find on a binding whose principal holds records of its
  own, a reference of `host_references` among them, tests the text of the workspace's shared records and of that
  principal's own records, counts those records alone, and passes over no record of another workspace or of another
  principal. Beside those records a page reads two things that others wrote, and no text of either: the short entries
  of the scopes of its own workspace, which are one for its shared records and one for each principal that holds
  records of its own, and the index entries of one commit, the newest at or before the page's position, whoever wrote
  it. So a Find's time can grow with the number of those principals and with the size of that one commit. A Find for
  a principal for whom no such record was ever written, and one under version 1, scans as the section above states,
  with the same two reads. Where more than 512 scopes may name the binding's project or hold no project term, the
  build keeps no list of them, as the section above states; a workspace's shared records, once one was ever written,
  are one such scope, and each of its principals with records of its own is one. Each page of a Find of that
  workspace then reads short entries of every scope that the store holds, so its time can grow with the number of
  scopes, and it passes over no record of another all the same. In a store written otherwise a page steps over the
  records of every workspace, and reads no text of another's, in two cases: where three or more scopes can name the
  binding's project for the binding, in place of the second such scope of the section above; and where it finds a record
  out of the order of its commits. A Find's time can then grow with the whole store. Where its time grows with what
  others wrote, a caller may tell from it roughly how many such principals, scopes or records there are, and neither
  whose they are nor what they hold.
- A `write` of `memory`: the capability of `memory` lists `write` under each version, and the build serves `write` of
  `memory` on a binding of version 2 whose Bind listed `write` and `memory` among its `operations` and `sources`,
  respectively. A record that a `put` writes has the source kind `assistant` and the lineage `eidnara_memory`, those of
  a record that the product's explicit memory tools write, and the label `inferred` from its write on, or `outdated`
  where its `rationale` has the form of a record of ended work, or of a statement that a later one replaced or made moot,
  that this section's item on that label names.
  The product's integrations do not place a record that a `put` wrote as a line of its own in the memory that a session is given
  without asking. A session finds it by a search of the explicit memory tools, with its label. Where the product finds
  that such a record contradicts a statement of the user, the line of that statement in the memory that a session is
  given can quote up to 240 characters of the record's summary. The build protects a record approved as the user's own
  statement and a record that an approval stands behind: a `correct` and a `retire` of one are refused with
  `record_protected`. It also protects each record of scope `workspace` whose lineage is not `eidnara_memory`,
  and each record that an integration or a `capture` stored for the binding's principal alone. Where a `capture`
  stored the record, a later part of `user` can correct it, if the output of that part's work names the record as the
  one it replaces; the operator's erase that Deployment describes, with the principal that the record is kept for,
  takes it out. A `correct` is also refused with
  `record_protected` if the build cannot keep the current record's source kind or its `applies_to`, or if the record
  has had 65,000 corrections or more on the way from its first version in the store;
  those facts alone do not prevent a `retire`. A host that may not read cannot tell by a Read whether a `correct` whose
  answer it lost went in, and sends a new one only on a person's word. A `put` or a `correct` whose binding names a
  principal that the store's
  scan flags can answer `unavailable` without writing a revision, while an otherwise allowed `retire` can still take
  effect. Where the `rationale` that a `put` or a `correct` stored is a JSON object whose member `source` is the string
  `memory_capture`, the form of the record that the product's capture writes, Read answers in its place that object's
  `lead` and `quote`, each where it is a string, joined by ` […] ` where both are, and the empty string where neither is;
  Find matches the summary and that text, and no other word of the object. So a host that reads such a record back does
  not get the `rationale` it sent, and a `correct` that sends back what Read answered stores that text in the object's
  place. The pinned build
  refuses a `write` line with `malformed_request` and echoes the request id when
  the line yields one.
- A `capture` of `memory` from version 3 on: the capability of `memory` lists `capture` under that version alone, and
  under none `select`, `summarize` or `edit`, which this build does not serve. A binding of version 2 is answered with no
  `unsupported`, and a `capture` on it with `denied`, as by the product's release `eidnara-2026.12.29`. A binding of version 3 whose Bind listed `capture` and `infer` among its
  `operations` and `memory` among its `sources` is served it; one whose Bind listed `capture` and not `infer` is
  answered with `capture` under `unsupported` and `needs_inference`. Behind Bind, where the build checks again whether
  capture is on, it goes by the user's file and does not read the project's own file again. A binding stays without
  capture if the configuration read at Bind turned it off. Memory turned off turns capture off too. Where the user's
  file holds `history_summarizer.disable` with `true`, a host is given no work for its own model either: an `offer` is
  still `accepted` and its parts wait, a `work` answers `idle`, and the parts that still wait are handed out once the
  setting is gone. Whether Bind came before or during the archive, a `capture`
  that finds its workspace is archived answers `denied` without ending a lease; restore lifts only that refusal.
  Neither Bind nor an answer to a `capture` tells the host when capture was turned
  off or came on again. An `offer` that is `denied` for the time of a part tells that the latest of the four times is no
  earlier, and not which of them it is. The four times to which the build holds each part are the last change of the
  user's file or of a link on the way to it, whatever changed, with a margin of 20 milliseconds, and of a second more where
  the file system keeps whole seconds alone; the time capture came on again; the bound project's last restore from an
  archive; and the last deletion of the session that the gateway derives. Nothing dates the change that turned capture on
  again where the user's file was taken away, or where an `eidnara.jsonc` that said no gave its place to an
  `eidnara.json`. Until the daemon has opened the store that keeps the restores, an `offer` with a part to keep is
  `denied` where the user's file turns capture off and else `unavailable`, and a `work` is `idle`. Behind
  a clock that was set back ahead of one of the four times an `offer` is `denied` until that clock has passed it. The
  build keeps nothing of a part of `tool`. It stores a text with each secret that its scanner finds masked, so two parts of one
  `id` and `by` whose texts differ in such a secret alone have one stored text: both are taken in, and a `work` holds that
  text once. A part of white space alone holds nothing to read, so its work is done with
  the `accepted`. Where the user's file lists a tool under `retention.transient_tools`, or holds a list there that the
  build cannot read, as Bind read it or as it stands at the `offer`, an `offer` with a part of `assistant` that holds more
  than white space is refused with `unsupported_use`. As a rule the build
  makes one piece of work of the parts that wait, with at most 32 parts and 65,536 bytes of their texts in a piece;
  the user's file can ask for further readings. What a `capture` stores is a record of scope `principal`, kept for the
  binding's principal: no binding of another principal and no binding of version 1 finds or reads it.
  A piece of this build holds at most 12,288 bytes of `system` and 245,760 bytes of `prompt`, and its
  `max_output_tokens` is at most 8,192. The build fits no piece to the host's model, and a host learns a piece's size
  only with its lease. It divides no part: a host whose model takes less than one part with the `system` hands that
  text in as smaller parts, each with its own `id`.
  A lease lasts at most 180 seconds. The build holds one lease at a
  time for the bindings of one workspace and principal, and at most sixteen for all workspaces of one daemon, those of
  the product's integrations among them. At most 1,024 parts wait for one workspace and principal, those of all its
  host sessions and of the product's integrations together, and 8,192 for all workspaces of one daemon. An `offer` that
  meets either bound has handed in its parts up to it and answers `unavailable`.
  The build gives a part up at the ninth counted extraction failure; an unusable
  extraction output counts, and so does a `refused` behind an extraction, and a `cancelled`, a `failed` and a lease that
  lapses without a `result` do not. The wait before a part is handed out again for extraction grows with each time it was
  handed out, from one second to 128 seconds; behind a counted failure or a `failed` the part can rest for up to six
  hours. A start of the daemon ends such a rest, and the same part handed in again does not. The same text under another
  `id` is a part of its own, which waits for no rest of the first. An `output` is usable
  only where it is the JSON document that `system` asks for, alone or inside one code fence, with nothing but white
  space ahead of it and behind it; the fence is a first line of exactly three backticks, bare or with `json` directly
  behind them, that ends in a line feed, and a closing three backticks, and the build takes no other. The part can
  come back alone or beside other parts than before.
  The parts of an extraction that ends with `cancelled` come again, as a rule in one piece and as often as it is called
  off, until they expire. Behind a `failed`, a `refused` or an unusable `output` they come as a rule one to a piece,
  each with the whole `system`; behind the third such end of a part it can come beside others again. Such a `refused`
  is a counted failure of every part of its piece. A part that is given up comes in no later `work`, and handed in
  again unchanged it is `accepted` and not read while the build knows it.
  A part that
  has waited more than seven
  days for extraction can expire unread. Where the model gives no output to hand back, the host can hand back the
  `outcome` that the section on Capture gives for the cause, or hand back no `result` and let the lease end. The build
  knows a part that is handed in again for at least 30 days from the first `offer` that queued it, unless a deletion of
  its session in the daemon takes the record of it first. The tool mode has no tool for a `capture`, whatever its launch
  lists. The pinned build
  refuses the line with `malformed_request` and the request id the line yields.
- The host command's `start` and `restart` name on standard error the cause of each refusal with the reason
  `native_payload_invalid`. Where they name no payload and, for `start`, no daemon runs, under a data root whose
  current payload is whole and was staged by a build whose `release/host-release.json` or locked inputs are not the
  launcher's own, they answer the reason `native_payload_missing` and the remediation `install_native_payload`, and
  name that cause on standard error. The pinned build answers `native_payload_invalid` and `reinstall_eidnara` there,
  and names a cause only for a `--payload-dir` without its digest. `eidnara-host --version` prints a second line:
  `sha256:`, a space, and the SHA-256 of the program file that ran, in 64 lowercase hexadecimal digits. It says
  nothing of the daemon that runs. Where it cannot read that file, it prints the first line alone and exits 1. The
  pinned build prints the first line alone.
- Where the running user may not open the data root or a directory on the way to it, the host command's `start`,
  `stop`, `restart` and `status` answer the state `unavailable`, the reason `data_dir_insecure` and the remediation
  `secure_data_directory` and name that directory on standard error, in place of what [Deployment](#deployment) says of
  a build of release 1, and they leave the mode of the data root and of every directory on the way to it as they found
  it and write nothing below the one that did not open. The pinned build's `start`, `stop` and `restart` set such a
  directory to mode 0700 and go on where the running user owns it and it is closed to group and others too.
- Where the selected absolute data root is spelled with a `..` component, the host command's `start`, `stop`, `restart`
  and `status` refuse it before checking its length, answer `unavailable` with the reason `data_dir_insecure` and the
  remediation `secure_data_directory`, and name the variable on standard error in place of the length diagnostic in
  [Deployment](#deployment); the gateway's Bind refusal is unchanged.
- A tool mode. A gateway started in it reads no line of this contract on its standard input and writes none on its
  standard output. Its one binding is made at its launch, from the fields of Bind's request that the host gives
  there, and a launch that cannot bind ends the gateway. Each call of its tools is one Find, without
  `candidates`, one Read or, where the launch's binding serves `write`, one `write`, without `refer`, under that binding,
  and returns that request's answer whole. Where the answer reports `host_records` and not as `denied`, the mode says
  beside it that no call carries a record of that source and that none was searched. No host stands between a reference and the
  tool caller, so the launch's Bind is checked and answered as the host gave it, and its binding then does not hold
  `host_references`: a Find of that source reports it `denied`. What
  this document says of the Bind that a host sends, of a caller's handle and of the lines on standard input and output
  is said of a gateway started otherwise; every rule on Bind's values and on what a Find or a Read answers holds in
  both. So does every rule on what a `write` answers. The
  README's section [The gateway's tool mode](../README.md#the-gateways-tool-mode) holds its launch.
- On a version 2 binding, Bind's answer adds `"retention":"durable"` to the capability for `memory` and
  `"retention":"transient"` to the capability for `host_records`. On a version 1 binding this build omits `retention`,
  as does the pinned build. Behind a `retire` of a reference this build keeps the order of the last hand-in that took
  effect and a digest of
  the key for as long as the store stands, and a workspace's delete takes a reference as it takes a memory, and an
  archive withholds one as it withholds a memory. A `retire` overwrites the key and the fields, and a newer `refer` the
  fields of the one before it; the store's file or its log can hold the earlier text until the store next empties that
  log, the answer does not say whether it does, and the overwrite reaches no copy that [Deployment](#deployment) says an
  erase does not reach. It answers `denied` to a `refer` in whose key, in one of whose fields or in whose fields side by
  side as it stores them its scanner reads a secret, as it can in a link that carries a password or a token, to one
  whose key holds a mark that its store puts in a secret's place, and to each `refer` that would write under a principal
  whose name it reads so, and keeps nothing of it. Its tool mode serves no `reference` source. For a candidate returned
  from `host_records`, Find returns the key and revision as sent, and the host rereads a selected record through its own
  access.
- Where the path of the directory under which the daemon looks for the user's file, its absolute `XDG_CONFIG_HOME`,
  else the `.config` of its absolute `HOME`, holds U+FFFD or goes up with `..` from a directory that is not there,
  the daemon reads no file under that directory, neither the `eidnara.jsonc` nor the `eidnara.json` beside it,
  whether or not one stands there, and the user's file counts as one that the daemon cannot read whole, as
  [Bind's request](#binds-request) states of a file whose absence the daemon cannot establish.
- In place of the release 1 integrations' offer of the typed command line, the native integrations offer the words
  behind a name they recognize as described in section 7.9 of the host wire protocol; this is no proof of who typed a
  captured memory.
- Automatic memory capture can write a record from a message the user typed only after it accepts an extraction answer
  for that message. Until capture writes that record, no Find or Read serves it, and no answer of this build's gateway
  reports that a message is waiting to be read for memory.
- A Read whose first lookup shows that there is no record, no live head, or a head hidden on explicit search sends the
  daemon no further request, where the record's id holds nothing that the build's scanner takes for a secret.
- One class of confidentiality for the same bytes of evidence, by their digest, inside one workspace, in place of the section above's one class across the whole store. One workspace is here one memory that a Bind or an entry of `reach` can name: the memory of the existing project that a statement maps, whatever workspace ids map it, or the memory of a workspace that no statement maps. The strictest class carried by evidence of the workspace that still names those bytes, live or ended and under any of its principals, governs a record of the workspace where the record names those bytes as its evidence, an accepted review recorded them as its support, or they stand behind the observation that admitted it. Where that class is `secret` the record is hidden, so it is no result of a Find and a Read of its key answers `missing`. The same rule governs a record the workspace gains on those bytes later. Where an erase overwrites the digest of evidence that the daemon published from a record's own text, that evidence no longer counts for those bytes. A captured memory's citation of its message is none of the three and hides nothing. A class that the same bytes have in another workspace governs no record of this one and changes no answer about it, with four exceptions. Where the request that stored bytes under an earlier build is repeated and this build finds a secret in them, they are `secret` in every workspace that holds them. Where an earlier build put another workspace's class on bytes that this workspace held, that class stays under the same rule, for the records it hid and for each later record of this workspace on those bytes. A class whose workspace the build cannot tell from the store governs in every workspace. And where an earlier build let a record rest on another workspace's evidence in any of the three ways above, that evidence's class governs the record too, also where that workspace makes it stricter later. No content is disclosed by any of the four. The section on what no answer reveals and the paragraph on an unmapped workspace under Bind hold but for these four. No request of this contract gives bytes a class or tells one, so a host cannot bar bytes through it, and a class given in one workspace does not bar the same bytes in another. The scan for secrets is no promise that every confidential byte is known.
- The label `outdated` also for work that was ended and for a statement that a later one replaced or made moot: a
  memory that the product captured as work in progress of the user's own and that a later statement of the user ended
  while it was approved, as a remark that it is finished or a cancellation, is served with `outdated` and not with
  `inferred`, and so is a statement of the user that was approved until the product's review of a session recorded
  that a later message of the user replaced it or made it moot. The gateway decides this label from the record's own
  stored text, by the form of the record that the product's capture writes, behind the lookup of its key. For such a
  memory this replaces what the sections above say of `inferred` for an approval that was withdrawn and of `outdated`
  as the mark of a stale record; the caller's action for the word stands: use it as history, and look for the current
  fact. Its key stays its own: a Read of it gives the ended work or that statement and names no record that took its
  place, so a caller that meets the label looks for the current fact with a Find.

## Deployment

- How a gateway is started, and how it is given its data root and its scan bound, is no part of the contract:
  the release's install text, the README's section
  [The contract release's pinned build](../README.md#the-contract-releases-pinned-build), holds it.
- The gateway connects to a daemon that already runs. It never starts a daemon and sends no start request, and
  it binds the daemon's routes as a command-line client that takes no part in background work.
- The daemon admits a bounded number of connections for all of its clients: the integrations, each bound gateway
  and seeding run, and the host's own commands that reach it. A gateway holds one connection while it is bound, so
  a host that runs gateways beside the integrations ends each gateway it no longer needs, keeps one connection
  free where it stops the daemon by command, and two where it restarts it by command.
- A start of the daemon reads the whole kernel database at most once for each try of its open, to check its structure,
  before the store is ready. Until then a Bind is bound, and each Find and Read that reads the store answers
  `unavailable`. On a build that serves `write`, a `write` that needs the store before it is ready answers
  `unavailable`. The time grows with the size of the database, and where its file is not in the machine's memory, as
  after a reboot, it can be minutes.
- A daemon whose store is not open answers `unavailable` to each Find and Read that reads the store. A `write` that
  needs the store while it is not open answers `unavailable` as well. While it waits on
  a lease of the store that another process holds, or tries again an open that failed for a cause that may pass, it
  may still open the store; once it no longer tries, it answers so until it is started again. It tries each of its two
  stores, one after the other, for about 60 seconds from the first attempt at that store, and an attempt that has
  begun by then may still open it. It tries the second store only after the first has opened. Bind still binds such a
  daemon, and a request that reads no record, such as a Find with no term, does not show the failure. The daemon keeps
  two stores: it opens the one that Find and Read are served from only once the other is open. Where the first of them
  to be opened did not open, an operator sees it, once the daemon no longer tries, as the failing check
  `readiness.storage` of the host's `status` command, whose reason is `storage_unavailable`, and as a line of the
  daemon's log that holds the words `store open failed`; where that store is of another baseline, the line names its
  file. Where only the second did not open because this build cannot use it, `status` shows the failing check
  `readiness.kernel`, whose reason is `kernel_unavailable`; for every cause, once the daemon no longer tries, the
  daemon's log has a line that holds the words `kernel store open failed`. The daemon can lose a line of its log;
  neither a missing line nor the lack of a failing check shows that a store opened. Release 1's pinned build tries
  again only an open that failed because another process held the store's lease.
- A daemon that starts behind one that ended with no teardown inspects on a private copy the store that it opens first
  and each of its search databases, where the ended daemon held that store or database open, before it opens it, and
  removes the copy when the inspection ends; it reads the store that Find and Read are served from in place and makes
  no copy of it. Such a start needs free room in the own directory of each store or database so inspected for one more
  copy of its database file and of the files that stand beside it under its name, its write-ahead log among them;
  where the copy is refused for lack of that room, the store or database does not open, and does not open at a further
  try or start until the room is there, and the line of the daemon's log that says the store's open failed names the
  store's file and the bytes the copy needed. A start that is cut off inside the inspection, or that cannot remove the
  copy, leaves it beside the store or database; a later start that opens that store or database tries to remove it.
- The host command's `start` copies the files of the build it is to start only where the copy it keeps is missing,
  damaged or of another build. A start that copies, run under a limit on file size below the size of one of those
  files, answers the state `stopped`, the reason `native_payload_invalid` and the remediation `reinstall_eidnara`,
  though the installed files are whole: the limit refused the copy of that file. What helps is to raise or lift the
  limit where the command is run; a reinstall changes nothing while the limit stands.
- Its memory is the daemon's: a workspace mapped to an existing project reaches the memory of the project that
  Bind selects, under that project's identity: the memory that the product's explicit memory tools use for a
  session started in that directory. Memory that an integration captured under another root is not reached, as
  the section on Bind states. A mapped workspace names that project only where the gateway and the daemon see one
  file system, and a host that cannot ensure that maps no directory. An unmapped workspace is apart from every
  project and from every other workspace only where the daemon sees the kernel's process file system at `/proc`,
  or nothing at `/proc/eidnara-workspace`, as the section on Bind states; mapping no directory does not ensure that.
  A binding to a project or to an unmapped workspace for which the configuration sets `memory.enabled` to `false`
  reaches none of its memory, as the section on Bind states, with when the configuration is read and what a host
  does to follow a change of it. A binding made while the daemon cannot read an existing configuration file whole
  and holds no whole version of it reaches none of its memory either, as the section on Bind states. A seeding run
  stands outside that switch: it is no operation of this contract, it writes only under a data root whose managed
  directory holds the seeding marker, and there it writes also into a project or a workspace whose memory is turned off,
  where only a binding made while memory is on finds or reads what it wrote, but not into an archived workspace. The
  import of a workspace's memory, which this section describes below, stands outside that switch too: it needs no
  seeding marker, and it writes also into a project or a workspace whose memory is turned off, where only a binding made
  while memory is on finds or reads what it wrote, but not into an archived workspace. A host
  that is to have memory
  although its user turned the product off by its switch `enabled` starts a daemon of its own, with a data root
  of its own and an `XDG_CONFIG_HOME` of its own, each an absolute path: a daemon reads the user's configuration
  of the environment it was started with, and one daemon serves a data root. That daemon holds none of the
  memory stored under another data root but what an operator imported, and a project's own file turns that project's
  memory off there too. The
  pinned build of release 1 follows `memory.enabled` alone, and a host of it needs no such start.
- On builds that support it, an operator uses `eidnara-host workspace erase-record`, as
  [Erasing one memory](../README.md#erasing-one-memory) describes. It is not an operation of this contract and works
  even where memory is turned off. Both `done` and `pending` mean the erase committed: it replaces the record's stored
  summary and rationale in every revision and retires the record. It removes the stored `author` and `applies_to` of
  every revision with them. The command reaches the records of scope `workspace`, and where `--principal` names a
  principal, as its host names it in Bind, the records kept for that principal too. For the key of a record kept for a
  principal that the command does not name, it answers as for a key that no record has, and the text stands.
  `done` means that this call's checkpoint was not held back, the Kernel's write-ahead log is empty, this call emptied the
  Memory Store's write-ahead log, the daemon can tell that every search projection file under the data root was built from Kernel state at or after the erase
  commit, no registered claim consumer of the daemon has yet to pass that commit, and no artifact that the daemon
  published from the record still stands, unless other live evidence names the same bytes. If any of those checks
  fails or a retirement behind the erase's own commit failed, the erase result is `pending`, with the first cause
  that applies: `search_projection` for the projection check, `claim_artifacts` for the claim consumer or artifact
  check or that retirement, and `write_ahead_log` otherwise. A repeat of the same request under the same operation
  key, with the same `--principal` as the first, or with none where the first had none, makes no further commit of
  the request and checks again. On a build whose host wire overwrites the address and byte length of retired
  evidence, the operator's `done` and `pending` follow Sections 7.16 and 7.17 of the host wire protocol, including
  the address overwrite, its waits and the limits of what `done` says; neither word is a portable answer.

  Neither answer certifies that the text is absent from every file. The erase does not reach copies in store pages
  freed by earlier builds or in gaps left by moved rows, the Memory Store's capture queue, stored
  histories or prompts of sessions that were shown the record, a cited source message while a live source descriptor or
  another live row still cites it, staged review facts, review proposals that wrote no revision of the record, a
  statement record (the store's own record of words that it approved as the user's own statement) that stands under
  another scope than the record and on whose approval a revision of the record was admitted, host copies such as
  backups, or the memory of a daemon, a gateway or a harness that still runs. A source message here is a message, or the result of a tool call, that source capture stored. One that the
  record cited and that no live row cites when the call looks is retired by that call, in a commit behind the erase's
  own; where that commit fails the answer is `pending`, and from the retirement on the store answers no read of it.
  The erase does not reach a copy made by the host through Find and Read or a separate record the host wrote from that copy; Find and Read do not report whether a key that disappears was erased or only retired. The store keeps object ids, source
  kind, source id, decision kind and links, the record's scope, which for a record kept for one principal holds a digest
  of that principal's name, and each commit's operation key, `request_digest`, `actor` and `cause`. The operation key of
  a commit that names a principal holds a digest of that name too, so a party that holds the store's file can confirm a
  guess of a principal's name by either digest, also behind an erase. The `actor` of a `write`'s commit is the name of
  the binding's principal itself, with each secret that the store's scan finds in it masked; such a party reads it there,
  also behind an erase. A party that holds the store's file can confirm a
  guess of an erased text by that `request_digest`, where the writer made it over the text; the id of a captured memory
  is a digest too, over the text it was taken from among other members. Where the daemon published an erased
  text as an artifact, the SHA-256 of the published bytes can still stand in a search projection's receipt for the
  removal of an earlier family until a rebuild behind the overwrite described in Section 7.16 of
  `docs/host-wire-protocol.md`. A party
  that holds the daemon's key and not the file is never answered that `request_digest`. A build whose host wire refuses
  a `kernel.commit` sent again behind the erase of the text it wrote, as Section 7.16 of `docs/host-wire-protocol.md`
  states, answers it no receipt of that commit. Each build from `eidnara-2026.12.27.2` on whose Section 7.16 does not
  state that refusal still answers that receipt where the write is sent again under its operation key, so there such a
  party can confirm such a guess by it.
- On builds that support it, the user's own configuration file can name tools of a harness whose results the daemon
  does not keep, as the README's section [Configuration](../README.md#configuration) describes. This is no part of
  the contract, and no request or answer of it names such a tool. The daemon writes neither the text of such a result
  nor a digest of it under the data root, into a log or into a temporary file; it can keep a token count or byte count
  of the result, and it keeps the call with its arguments as it keeps any call, unless the call is part of a transient
  answer. A transient answer is what the model says or calls in the first step that answers such a result, not every
  step of the message that holds it; where the provider runs the tool within that step, the answer starts behind the
  result. A step that breaks off while the result waits is withheld too, but does not answer it. What it stored before
  the tool was named stays, and the harness's own transcript is outside the store. The daemon writes neither the content
  of a transient answer, including reasoning and call arguments, nor a digest of that content under the data root, into
  a log or into a temporary file; it can keep the answer's size and which tools it called. The exception is a memory or
  note write that a call of the answer makes where Section 7.21 of the host wire protocol does not have the daemon
  refuse it, as while no committed pass has shown the daemon the result, or behind a committed window that later
  messages followed: the daemon can take that write, and it then stores what the call wrote, and of a memory write a
  digest too, as it does for any such write. An answer that first reaches the daemon in a window that no longer holds
  the result can be kept as any message is. A later message or a later tool call that repeats the content is kept as any
  text is if it is not itself withheld, but for the result of a to-do call in the transient answer or of its call of a
  tool named `question`: such a result can repeat what the call was given, and it is withheld with the answer. While a
  tool is listed, or the list is invalid or cannot be read, the daemon writes neither the text of a compaction or branch
  summary it recognizes in the harness's native messages nor a digest of that text under the data root; it can keep the
  summary's size. A client that supplies the daemon's own message form does not withhold a message's text merely by
  marking it as a summary.
- On builds that support it, an operator deletes the memory of one workspace with
  `eidnara-host workspace delete-memory`, as [Deleting one project's
  memory](../README.md#deleting-one-projects-memory) describes. It is not an operation of this contract and works even
  where memory is turned off. A delete is an erase of every record of the workspace, the records that one principal
  alone reads among them: `done` and `pending` mean for all of them what they mean for one, and `done` means also that
  the call cleared the text of each captured message of the workspace that it found waiting to become a record, so
  that none of these becomes one, and that it truncated the Memory Store's write-ahead log. A delete takes each
  reference of the workspace and leaves its order and a digest of its key; an erase of one record takes no reference,
  also where the key of a reference has the same bytes as the record's. Of a delete, `done` means
  also that no live row, of this workspace or of another, cites what the daemon published from the records. `pending`
  with `records` means that the call ended where records or such messages can be left, which a repeat of the same
  request goes on to take. A workspace of which the store holds no record, live or retired, and no waiting message
  answers `done`, unless the call ended with `records`, a log could not be truncated, or a search projection stands that
  the daemon cannot tell to be of the store's present history, as one that is being built, one that another store built,
  or one built from a commit that this store has not reached. An id that was never written is such a workspace, so a
  mistyped id answers in the same way. Behind a restore of the store, a delete of a workspace that the restored store
  holds nothing of can answer `done` while a search projection built from the discarded history still holds that
  workspace's text, once the store has reached that history's commit number again. A delete leaves for every record what
  an erase leaves, but for the statement records, which it takes under every scope of the workspace, and the text of each
  captured message that it cleared.
  Of a captured message whose text it cleared, it can leave a copy of that text in a gap left by a
  moved row in the Memory Store's file. For a workspace mapped to a project, the delete does not take what the
  harness's sessions stored outside the Kernel: their histories and summaries and the project's notes. The delete
  retires the source descriptors published from the deleted records' text and follows the rule above for source messages
  that those records cited; it leaves other observations, every other source retained by source capture, and the records
  of which memories a session was served.
  It stops no writer: a write that lands behind it is
  stored as any first write, a message that is captured behind it can become a record as any other, and a `kernel.commit`
  repeated under an operation key that was used before the delete stores no record: where the delete or another erase
  overwrote the text of a revision that the commit wrote, or folded another record into, it is refused as a reused key,
  and otherwise it is answered from its stored receipt, as Sections 7.16 and 7.17 of `docs/host-wire-protocol.md` give.
  The workspace's id stays in use. On builds that support it, `eidnara-host workspace show` tells the holder of the
  daemon's key how many live memories a workspace holds and how many are kept for one principal, both zero if the store
  that it reads holds none, and how many messages and parts of an `offer` wait there to become memories, under every
  principal and host session, where the store that holds those answers; it is not an operation of this contract, prints no text or key of a memory and names no
  principal, but with `--directory` it counts the resolved project and prints its `root`. On builds that support it,
  each `eidnara-host workspace` command refuses, with nothing written, a workspace id spelled `project:` and 64
  lower-case hexadecimal digits where no `--directory` stands beside it: under that spelling `eidnara projects` lists
  a project whose path the store does not keep, and `show` prints it as `project` beside the `root`. Beside a
  `--directory` each of those commands but `show` refuses an id of that spelling that is not the resolved project's
  own name. A Bind takes such an id as any other, and those commands then reach no unmapped workspace that has one.

  The memory of an unmapped workspace is created by the first write under its id, and no request of version 1 creates
  it; a workspace mapped to an existing project has that project's memory. Under version 2 a `put` can be the first write that
  creates the memory of an unmapped workspace; Bind alone still creates none. On builds that support it, `eidnara-host workspace
  archive` keeps the workspace's records but serves its memory as off to every binding that reaches it, including one
  made before the archive; nothing sent to that workspace writes a memory there while it is archived. An erase and a
  delete work on it as on any other, and `eidnara-host workspace show` prints the operator's id and the time of the
  archive. `eidnara-host workspace restore` ends the archive; each binding is then served the records that remain under
  its usual Find and Read rules. Neither is an operation of this contract. A transfer is the host's change of who
  reaches the id, a whole data root moved to another place while its daemon is stopped, or one workspace's memory
  handed to another data root. In the first two, keys and revisions are unchanged, and a mapped workspace is reached
  only while its project keeps its path. After a transfer, a record of scope `principal` is served only to a version 2
  binding of its principal that reaches the workspace's memory through `memory` or a mapped alias. On builds that
  support it, one workspace's memory is handed to another data root by `eidnara-host workspace export` and `workspace
  import`, which are not operations of this contract and which
  [Handing one workspace's memory to another data root](../README.md#handing-one-workspaces-memory-to-another-data-root)
  describes. The export takes an archived workspace alone and leaves out the records that the README's section lists;
  each record carried keeps its revisions. It keeps its key where the file goes to the workspace or the project that it
  was written from: an unmapped workspace of the same id, or a project whose root has the same real path, whatever id
  stands beside it. Under any other, each record carried has a new key, the same at every import of that file there, and
  a captured memory that names another by its key names the new one. A key that a host kept from before does not lead to
  the record there; a Find that returns the record gives the new one. A file that is written from there and comes back gives new keys once
  more. The export neither carries nor counts a reference that a host handed in: the host
  hands in what it still needs on a binding of version 2 for the workspace and the principal that take it under the
  receiving data root. The operator names the workspace or the existing project that takes the
  memory under the receiving data root, and it can have another id, or stand at another path, than the one that the
  memory came from. A record that one principal alone reads is carried only where the operator names its principal under
  the receiving data root, and is that principal's there; every other such record is left behind. No approval is carried:
  a live record that is carried has the label `inferred` from the import's write on, also where it had no label before, or
  `outdated` where it is work that was ended or a statement that a later one replaced or made
  moot.
  An erase of a record reaches neither an exported file that holds it nor a copy of it that was imported from such a file
  under another key or another data root; such a copy is erased where it stands, by the key that it has there. An import
  stops at a record that was erased since in the workspace that it is imported into, under the same data root, where the
  file gives that record the key that was erased; an erase in
  another workspace or under another data root does not reach it, and the import stores the text that the file holds. A
  file that was written in another workspace, behind an import there, gives other keys, so the import stores the text
  that the file holds, also in the workspace that erased it. On a
  build that serves `write`,
  the receiving data root is another store for a `write` of `memory` sent again: a hand-over carries no word of which
  writes took effect, so the same `write` sent there can take effect a second time. A caller can settle a write whose
  outcome it does not know only under the data root that it sent the write to, and there only while the workspace is not
  archived.
- A data root, with the daemon that serves it and that daemon's key, belongs to one organization: within one data root
  the contract keeps workspaces apart and knows no organization, so a host that serves two organizations gives each a
  data root of its own, served by a daemon that runs as a user of that organization alone.
- Within one data root, two hosts that bind one workspace id with no statement, or whose statements map one existing
  project, reach one memory, whichever organization each acts for; and every process that runs as the daemon's user
  can read the daemon's key and with it reach every workspace and every existing project under that root, also where
  that user runs the daemon of another organization's data root.
- A pinned build runs under a data root of its own, never one whose integrations run the installed product.
  Memory under the installed product's data root is reached through the installed product's own gateway.
  A gateway binds only through the publication of its own data root: that publication must name the setup socket
  of the gateway's own runtime directory, by the path under which the gateway resolves it. A publication that
  names another directory's socket, as a copy of a data root holds one while the copied root's daemon runs, is
  dialed by no Bind, and the Bind answers `daemon_unreachable`. A data root that a gateway and its daemon reach
  under two different paths is not supported.
- A launch of a pinned build names its data root as an absolute path; a launch that names none runs under
  `$HOME/.local/share`, the installed product's root. A value that is set and is no absolute path, the empty value
  among them, names no data root: the host command's `start`, `stop`, `restart` and `status` answer the state
  `unavailable`, the reason `no_data_dir` and the remediation `set_data_directory` and name the value on standard
  error, and a gateway binds no request: each Bind that passes the refusals ahead of it in Bind's table answers
  `daemon_unreachable`, and its log says so. The answer says nothing of the daemon: one that runs under another root
  keeps running.
- A data root is accepted only when the path of the daemon's setup socket under it, `<data root>/eidnara/run/setup.sock`,
  fits a Unix socket address: on Linux the data root's path holds at most 84 bytes without a trailing separator, so the
  default root `$HOME/.local/share` serves a home directory of at most 71 bytes, counted the same way. Under a longer
  root the host command's `start`, `stop`, `restart` and `status` answer at once with the state `unavailable`, the
  reason `data_dir_too_long` and the remediation `set_data_directory`, start and write nothing, and state the bound on
  standard error; a gateway under it binds no request: each Bind that passes the refusals ahead of it in Bind's table
  answers `daemon_unreachable`, and its log says so.
- A data root is accepted only when every directory on the way to it, and the root itself, is owned by the running
  user or by root and is either not writable by group or other, or sticky. A symbolic link at the data root or on the
  way to it is followed where the running user or root owns the link, every directory passed on the way to it is
  accepted by the same rule, and the directory that holds the link is writable by its owner alone, sticky or not; the
  data root is then the directory behind its links, for the bound above too. Any other link there is refused, and so is
  each one that the product finds below the data root. Rust keeps the original spelling for the process lifetime
  after a failed lookup. A gateway settles its path at startup; retrying link selection needs a new gateway process,
  also after an owner or mode repair. A data root under a directory of another owner is refused.
  An unmapped parent in a container can show the overflow UID. A process running with that UID sees its own owner
  value for that parent; the mode and link checks still apply.
  Where the rule of owner, mode and link refuses the root or a directory on the way to it, the same commands answer
  the state `unavailable`, the reason `data_dir_insecure` and the remediation `secure_data_directory`, and name the
  refused directory on standard error, or the first link on the way where a link is refused, whether or not a daemon
  runs under the root; a gateway binds no request: each Bind that passes the refusals ahead of it in Bind's table
  answers `daemon_unreachable`, and its log says so. The answer says nothing of the daemon: one that runs keeps
  running, and is reached and stopped again once the directory's owner and mode are put back.
  In a build of release 1, each directory is opened before its owner and mode are read, so where the running user
  may not open the root or a directory on the way to it, the same commands may answer the state `wedged`, the reason
  `internal_error` and the remediation `report_bug` instead of `data_dir_insecure`, naming the path and the operating
  system's error on standard error; and its gateway checks the directories for its log once, at its start and within
  a bounded wait, so its log names a refused root only where that check found one. Neither limit is a rule for
  another provider; while the root or a directory on the way is refused or cannot be opened, each Bind that passes
  the refusals ahead of it in Bind's table still answers `daemon_unreachable`.
  A host that makes the data root itself makes it with mode 0700.

## The line bound

Every answer a build of release 1 can produce fits a line of 16,777,216 bytes. JSON escaping writes at most six
bytes for one byte of text (a control byte becomes `\u00XX`), so a field of `n` bytes takes at most `6n` bytes on
the line.

- **Read's content answer**, the largest: three text fields of at most 524,288 bytes each take at most
  3 × 6 × 524,288 = 9,437,184 bytes. The request id takes at most 6 × 128 = 768, and the source kind and the
  lineage at most 6 × 4,096 = 24,576 each. The field names, the words, the revision of at most 16 digits, the
  punctuation and the newline take under 512. The sum is under 9,487,616 bytes. That is the contract's figure, for a
  record with each field at its bound. A writer of release 1 commits a record in one request of at most 1 MiB, so the
  largest answer of the build, for a record stored as it was written, is about a ninth of it. Under version 2 the
  `author` and the `applies_to` take at most 2 × 6 × 256 = 3,072 bytes more, and their member names stay within the
  512, so the answer is under 9,490,688 bytes.
- **Find's answer**: each of at most 32 results holds a source name of at most 64 unescaped bytes, a key of at
  most 6 × 512 = 3,072 bytes, a revision and a label, under 3,300 bytes; each of at most 16 source reports takes
  under 200. With the request id the answer stays under 32 × 3,300 + 16 × 200 + 1,024 = 109,824 bytes.
  Under version 2 the two names in a result's `provenance` take at most 3,072 bytes more, and the rest of that member
  stays within the 3,300, so a result is under 6,372 bytes and the answer under 32 × 6,372 + 16 × 200 + 1,024 =
  208,128 bytes.
- **Bind's answer**: a handle of at most 6 × 128 = 768 bytes, a scope of at most 2 × 6 × 256 = 3,072 bytes,
  the request id and the capabilities of one source stay under 8,192 bytes; with `unsupported_version`, the
  served versions add under 16 × 11 bytes.

Each sum is below 16,777,216. A request is bounded by the same line: a Find whose 1,024 candidates need heavy
escaping can pass it, and the host then sends fewer candidates.

## Changing this document

This document and the crate `portable-contract` change together, in one pull request: the crate's types, its
constants for every bound above and its tests follow each rule here. A change that adds within version 1 keeps
every rule of the section on evolution; any other change takes a new version, and this document then states that
version beside version 1. The crate at the tag of release 1 keeps neither the rule of "Evolution" on a value outside
its bound nor the rule of "Client rules" on an answer that does not fit its request, so a client built on it keeps
both itself.

The crate's Rust surface follows the same rule. Its answer word enums are open to new variants, so a Rust client
matches them with a fallback arm; an answer field added within version 1 decodes when it is absent, since an
earlier build of the version never sends it; and a release of the crate that adds a public field to a message
type raises the crate's minor version. While the crate stands below 1.0 such a release may break Rust source that
builds or destructures the type, though the wire stays compatible.
