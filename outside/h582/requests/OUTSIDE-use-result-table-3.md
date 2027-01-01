OUTSIDE use: result table, part 3 of 4: what each hand-in left, the operator's lines, the prototype, the release build, and the limits

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note.

## What I have

Seat h582 (use, ergonomics; for the source's statement O3.2). Build, branch and scripts as part 1 says (`4660e6fa98`, `eid-outside/eid-1/outside-h582-ergonomics`, `outside/h582/`).

### 1. What a hand-in left in the data root and the logs

`outside/h582/scan.sh` searches files as bytes (`grep -r -a -o -F`) for a marker that stands in one case alone: a word of its key, of a field or of a member beside the form. Searched: every file under the run's data root less `connection.json`, which holds the daemon's key and was left unread (13 files, 3,155,513 bytes in the debug run; 22 in the release run, with the payload's copy), the gateway's log of every session (15 files, 44,598 bytes) and the daemon's log (7 lines). Once while the daemon ran behind the last session and once behind `eidnara-host stop`; the two searches are equal in each run, and equal between the runs `run2`, `run3` and `run5-release` (`cmp`). Rows of `out/run2/scan-behind-the-stop.tsv` and `out/run-n-1/scan-behind-the-stop.tsv`: the marker, whose it is, the count of files that hold it, and the file with the count of places.

| marker | whose | files | where |
| --- | --- | --- | --- |
| `mka01` | written: a first refer (control) | 0 | - |
| `mka03` | changed: a refer at a lower order | 0 | - |
| `mka04` | changed: a refer at the same order with other fields | 0 | - |
| `mka08` | missing: a refer of the retired key at its last order | 0 | - |
| `mka09` | missing: a retire of a key never handed in | 0 | - |
| `mka10` | a refer that holds a member content beside its four | 0 | - |
| `mka12` | a write that holds content beside the form refer | 0 | - |
| `mka13` | a refer of 17 fields | 0 | - |
| `mka14` | a refer whose one field holds 513 bytes | 0 | - |
| `mka15` | a refer at the order 2^53 | 0 | - |
| `mka16` | a refer whose revision is a string | 0 | - |
| `mka17` | a write that holds refer and retire | 0 | - |
| `mka18` | a refer sent to the source memory | 0 | - |
| `mka19` | a write that names a workspace | 0 | - |
| `mka20` | a refer with a deadline of 6000 ms | 0 | - |
| `mka21` | a refer whose key has the form of a cloud key id | 0 | - |
| `mka22` | a refer whose field is a link with a password | 0 | - |
| `mka23` | a refer whose two fields read as a secret side by side | 1 | root/eidnara/context/kernel/kernel.sqlite x1 |
| `mka24` | a refer whose key holds a mark of the store | 0 | - |
| `mka26` | a refer with an empty key | 0 | - |
| `mka27` | a refer whose key holds 513 bytes | 0 | - |
| `mka28` | a refer sent to the source host_records | 0 | - |
| `mka29` | a refer under a handle of no binding | 0 | - |
| `mka30` | a refer whose field is a number | 0 | - |
| `mka31` | a refer with no write_id | 0 | - |
| `mka32` | a refer at order 0 (control: the least order) | 1 | root/eidnara/context/kernel/kernel.sqlite x2 |
| `mka36` | a refer behind the end of the source | 0 | - |
| `mkc01` | a refer on a binding of version 1 | 0 | - |
| `mkc02` | a refer on a binding whose Bind did not list the source | 0 | - |
| `mkc03` | a refer on a binding whose Bind did not list write | 0 | - |
| `mkc04` | a refer on a binding made while memory is off | 0 | - |
| `mkc07` | a refer under an archive of the workspace | 0 | - |
| `mkc10` | a refer under a principal whose name reads as a secret | 0 | - |
| `mkc12` | a refer ahead of any Bind | 0 | - |
| `BODYMARKa10` | the text in the member content of a10 | 0 | - |
| `BODYMARKa11` | the text of the put a11 | 0 | - |
| `BODYMARKa12` | the text in the member content of a12 | 0 | - |
| `AKIAQ7ZXMPLE5KD3WV2N` | the made-up cloud key id (key of a21, principal of c10) | 0 | - |
| `Zq7mK2pX9vR4h582` | the password in the link of a22 | 0 | - |
| `Zq7mK2pX9vR4side23` | the second field of a23 (written) | 1 | root/eidnara/context/kernel/kernel.sqlite x1 |
| `team north` | the second field of a01 (written, then retired by a07) | 0 | - |
| `authority=finance` | a field and a key of ws-j, taken by the delete | 0 | - |
| `vault_path=secret/data/reports` | a field and a key of ws-j, taken by the delete | 0 | - |
| `keyword=harbor` | a field and a key of ws-j, taken by the delete | 0 | - |
| `mkl01f` | the field of the owed refer l01 and l04 (denied while memory was off, written behind it: the control) | 1 | root/eidnara/context/kernel/kernel.sqlite x1 |
| `probe/never-handed-in` | the key of the retire that asks whether the binding takes writes (l02, l03, l06, m) | 0 | - |
| `doc/plain-mkl07` | the key of l07, refused for its principal | 0 | - |
| `issue_key=PORT-1234` | the refused field of the record of m and of j | 0 | - |
| `fixVersion=4.2` | the last field of the record of m (written: the control) | 1 | root/eidnara/context/kernel/kernel.sqlite x1 |
| `mkn01f` | the field of n01 (written: the control) | 1 | root/eidnara/context/kernel/kernel.sqlite x1 |
| `mkn01k` | the key of n01 (written: the control) | 1 | root/eidnara/context/kernel/kernel.sqlite x1 |
| `mkn05` | the key and the field of n05 and n07 (unavailable, then written, then retired by n10) | 0 | - |
| `mkn11` | the key and the field of n11 (unavailable behind the stop of the daemon) | 0 | - |

Counts over the 53 markers: 7 of 7 markers of a reference that stands are found, each in `kernel.sqlite` alone (the control that the search finds what the store holds); 0 of 40 markers of a hand-in that was not taken (`denied`, `malformed_request`, `changed`, `missing`, `unavailable`), the three record texts in a member beside the form and the made-up key id and password among them; 0 of 3 markers of a reference that was handed in and then retired (`team north`, `mka01`, `mkn05`); 0 of 3 fields of the 52 references that the operator's delete took. The gateway's log lines hold `form` and no key, no field and no `write_id`, as the README says, in every run. For the statement: a hand-in that is not taken leaves nothing of itself in the store or the logs, and a `retire` and a delete leave none of the fields.

The limit of this search: it finds bytes as they were sent. It does not find a digest, a length or another encoding of a refused key or field; the contract lets the build keep "a digest of the key" behind a `retire`, and I did not look for one behind a refusal.

### 2. The operator's lines (the finding `OUTSIDE-use-show-reads-zero-over-references`)

| command | over | standard output | status |
| --- | --- | --- | --- |
| `workspace show --workspace ws-i` | 86 references, no memory | `{"memories":0,"kept_for_one_person":0,"state":"open"}` | 0 |
| `workspace show --workspace ws-j` | 52 references, no memory | the same line | 0 |
| `workspace show --workspace ws-never-used` | nothing | the same line | 0 |
| `workspace delete-memory --workspace ws-never-used --operator op-1` | nothing | `{"joined":[],"state":"done"}` | 0 |
| `workspace delete-memory --workspace ws-j --operator op-1` | 52 references | the same line | 0 |
| `workspace export --workspace ws-n --operator op-1 --to <file>` (archived) | 1 reference, no memory | `{"records":0,"revisions":0,"retired":0,"kept_for_one_person":0,"left_out":{…all 0…},"state":"written"}`; the file holds 2 lines, 223 bytes and no byte of the reference | 0 |

Behind the delete a Find for a reference of `ws-j` held no result, the same `refer` at its order 1 answered `missing` and at order 2 `written` (d01 to d04 of part 1). The export and the delete do what the README says of references; `workspace show` and the delete's advice to "check the id" cannot see them.

### 3. What a host has to send to learn the member (the finding `OUTSIDE-use-one-word-for-twelve-causes`)

`outside/h582/bisect.sh` with `record-port-1234.txt` (the key `PORT-1234` and 16 fields, the eleventh `issue_key=PORT-1234`), `out/run2/m.table.tsv`: 10 lines, 7 of them `write` lines behind the first `denied`, 7 orders of the key used, the reference standing with a part of its fields from line 4 to line 9, and a Find with 1 result at the end. The three lines that tell the classes of cause apart and leave nothing: the host's own Bind answer; a `retire` of a key never handed in (`denied`: l02; `missing`: l03, l06); a `refer` of a plain key with no field under the same principal (`denied`: l07).

### 4. The prototype (the request `OUTSIDE-use-prototype-log-names-the-member`)

Commit `654d8a9979` on the branch: the log line of a `denied` `refer` names `"unkept":"key"`, `"fields"` or `"principal"`. `out/run4-prototype`: 39 of 429 table lines differ from `out/run2`, each the log line of a `refer` that the daemon refused for its text (19 `key`, 18 `fields`, 2 `principal`); the 9 that were `denied` for the binding, the memory switch or an archive name none. Tests: 50 of the gateway's crate and 495 of the daemon crate's target `portable_gateway` pass; `fmt` and the crate's `clippy` are clean. Cost on a debug build: 46.9 ms against 2.7 ms for the first refused `refer` of a gateway process, a median 1.70 ms against 1.53 ms for later ones, nothing on a `refer` that is written.

### 5. The same on a release build, installed as a person would

`outside/h582/walk-release.sh` says what was typed, 20:52 to 20:58 UTC on 1 January: the README's Install block (`bun install --frozen-lockfile`, `cargo build --release -p daemon --bin eidnara-host --locked`, `bun run --cwd packages/shm-native build:native`, `bun run build`, `bun run payload:release`; 2 min 9 s and 3 s), a daemon started by the pattern of the README's block for the pinned build over `packages/host-linux-x64-gnu` (the digest of `payload-manifest.json` made that way equals the one that `payload:release` printed), and `eidnara-host gateway`.

**The inputs did not come by `bun run inputs:fetch`, as a person who follows the README takes them.** Five of the eight locked inputs name a site that this host does not ask, so they came by the lead's road: `gh release download eidnara-2026.12.29 --repo ahrav/eidnara` with the tarball `eidnara-host-linux-x64-gnu-0.1.0.tgz` (377,311,794 bytes) and `SHA256SUMS`, the tarball checked with `sha256sum -c --ignore-missing` (OK), each input copied from its `payload/` to `target/host-inputs/<its sha256>`, and all eight checked against `release/production-inputs.lock.json` with `sha256sum -c`: 8 of 8 OK. `bun run payload:release` then built the payload.

On that build: the contract's own example of a `refer` ("Write's request", `docs/plan-7`, revision 4, order 12, the fields `harbor plan` and `team north`), sent word for word with the handle of a Bind of version 2 that I made from the contract's tables, answered `{"request_id":"w-1","outcome":"written","key":"docs/plan-7","revision":4}`, and a Find for `harbor` gave the pair with `complete` and `stale` (`out/walk-release/`). One run of `run-all.sh` and one of `run-n.sh` on it (`out/run5-release`, `out/run-n-3-release`) equal the debug runs in every line of the tables, of the two searches, of the two form tables and of the operator's four lines (`cmp`). The README gives no block that starts a daemon of a build of the checkout for a host that speaks to `eidnara-host gateway` alone; I took the pinned build's block and put the checkout's payload in its place, which worked at the first try.

### 6. Sentences of the documents that a run contradicts, and cases in which the statement was not met

- README, on the gateway's log: "The line of a `refer` or a `retire` of `host_references` also holds `form`". The 14 lines of a `refer` or a `retire` refused with `malformed_request` hold `fault` and no `form`.
- README, "Deleting one project's memory": "read the workspace first with `eidnara-host workspace show`, which prints how many memories it holds: an id under which nothing is stored reads zero there". Not contradicted to the letter; the check that it gives reads zero over 86 stored references as over an id never used.
- `docs/portable-contract.md`: no sentence contradicted in the 442 lines of a run's two tables. Its one example of a `refer` refused for its text, "a link that carries a password or a token", held in 3 of 3 links and does not prepare for 14 of 78 forms with no credential in them.
- The statement O3.2: no case found in which a reference-only source left more in the store than the key, the revision, the order and the fields as handed in, or in which an answer said one thing and the store held another. What a run shows against it is narrower: for 14 of 78 ordinary forms of an identifier or a label the store takes no reference at all, and the host is told `denied` and nothing more, so that the record is never a result until its engineer finds the member by trial.

### 7. What these runs do not establish

One host (x86_64), a daemon with no harness and no model, one gateway at a time, no crash and no two writers at once. The forms are 91 of my own making and no sample of a real host's records, so "14 of 78" is a count over this list and no rate. The scanner's rules were not read beyond their names. The search is for bytes as sent. Times are of a debug build, and the prototype was timed once. Not driven: the gateway's tool mode (the README says it serves no `host_references`), the pinned build of release 1 (it binds version 1 alone), an `unavailable` of a `refer` that overwrote an earlier hand-in past its deadline, and a host's duties behind a store that was put back from a copy. No fresh reader read the proposed sentences: a seat starts no model, so the question "does a host's engineer who reads the row for `denied` with the proposed sentence send the probe `retire` and stop sending a refused `refer`?" is one for the lead to queue.

### 8. Housekeeping

Requests of this seat: `OUTSIDE-use-bet`, the findings `OUTSIDE-use-one-word-for-twelve-causes`, `OUTSIDE-use-labels-the-store-refuses`, `OUTSIDE-use-show-reads-zero-over-references`, `OUTSIDE-use-fault-names-the-form`, `OUTSIDE-use-prototype-log-names-the-member`, the four parts of this table, and `OUTSIDE-use-result`. A script of mine called a model 0 times (0 calls, 0 stops, 0 sent again); no tool or provider stopped a call of mine; no panel, no pull request, no Python. Web: GitHub (`git`, `gh release download`) and the npm registry through `bun install` alone. Node.js 24.24.0 stood first on the PATH of each `bun run` and build. The branch holds four commits above `4660e6fa98` at this writing; the first of them (`2cbbd0279e`) carries the author name of the campaign's bot by my mistake (I passed the name of the last merge commit to `git commit`), the later ones the checkout's own name; I did not rewrite it, since that takes a forced push. No daemon of mine runs; the data roots of the ended cases are deleted and the records stand on the branch.
