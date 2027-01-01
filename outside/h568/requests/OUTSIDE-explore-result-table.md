OUTSIDE explore: result table, part 1 of 2 (the runs, every row)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h568 (explore, fields), for the source's statement O4.2. Part 2 holds what stands for and against the statement, the sentences, the bet's expectations and what is not established. Every row is of a run on this host; the logs stand under `outside/h568/records/` on `eid-outside/eid-1/outside-h568-fields`, and the commands in `outside/h568/README.md`.

**A. The host, the builds, the method.** x86_64 by `uname -m`, 96 cores, xfs over NVMe. Default branch read at `6925c2742b`. Two builds of `eidnara-host` in the release profile with debug assertions, which the suite's real processes need: the tip (sha256 `422e5cc9...`) and the prototype (the branch's sources, sha256 `f632c947...`). Each run starts the daemon by the suite's `BuildProvider` over a data root of its own and drives `eidnara-host gateway` by lines; the host is made up; no model; no payload built. A write is synced to the disk, so my copies, made sixteen at once, slowed each other about elevenfold (1,000 first hand-ins took 28.9 s beside them and 4.2 to 4.6 s alone); a time of a write stands here only where it was taken with nothing else of mine at work. Spread of the same build against itself: two fresh copies of 10,000 differ by 0.2 to 2.6 percent in their Finds (B); the tip's equal hand-in read 1.92 and 1.98 ms in one hour and 2.90 to 3.09 ms in the others, the prototype's 306 to 338 microseconds in six runs; each arm of J ran twice.

**B. Copies by history, no memory in the workspace** (tip; medians in microseconds; `none` a word no record holds, `memory` a Find of `memory` alone by the references' principal, `p-2` the same by another principal who holds nothing, `own` a record's own word, `every` a word all hold; bytes of `kernel.sqlite`). All 12 copies with records: `keys=32:6c00fb0b`, `wrong=0`, report `[{"freshness":"stale","outcome":"complete","source":"host_references"}]`.

| records | history | rows / live | bytes | none | memory | p-2 | own | every |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | | 0 / 0 | 892,928 | 152 | 151 | 151 | | |
| 1,000 | fresh | 1,000 / 1,000 | 9,310,208 | 969 | 1,025 | 178 | 1,245 | 15,328 |
| 1,000 | changed:1 | 2,000 / 1,000 | 16,297,984 | 1,128 | 1,195 | 180 | 1,448 | 16,440 |
| 1,000 | changed:10 | 11,000 / 1,000 | 93,188,096 | 3,202 | 3,281 | 174 | 3,502 | 20,215 |
| 1,000 | changed:30 | 31,000 / 1,000 | 266,022,912 | 9,262 | 9,243 | 176 | 8,596 | 28,787 |
| 1,000 | deleted:10 | 11,000 / 1,000 | 113,598,464 | 3,243 | 3,322 | 186 | 3,508 | 19,781 |
| 10,000 | fresh | 10,000 / 10,000 | 65,159,168 | 9,213 | 9,354 | 181 | 9,841 | 162,383 |
| 10,000 | fresh (second copy) | 10,000 / 10,000 | 64,720,896 | 9,191 | 9,287 | 177 | 9,624 | 158,241 |
| 10,000 | changed:1 | 20,000 / 10,000 | 150,781,952 | 11,974 | 11,958 | 184 | 12,920 | 170,191 |
| 10,000 | changed:3 | 40,000 / 10,000 | 325,181,440 | 17,480 | 17,332 | 185 | 20,231 | 182,334 |
| 10,000 | deleted:1 | 20,000 / 10,000 | 170,209,280 | 11,727 | 11,788 | 182 | 13,002 | 173,532 |
| 10,000 | deleted:3 | 40,000 / 10,000 | 395,264,000 | 17,746 | 17,749 | 172 | 18,948 | 180,380 |
| 100,000 | fresh | 100,000 / 100,000 | 645,660,672 | 112,050 | 111,468 | 183 | 112,684 | 1,879,220 |

An earlier hour's six copies of 1,000 (`copies-1000-a-tip-6925c2742b.log`), `none`: fresh 1,058 and 1,024, changed:1 1,227, changed:3 1,633, deleted:1 1,218, deleted:3 1,675. The prototype on a fresh 1,000 and a changed:1 reads as the tip (`none` 946 and 1,125 against 956 and 1,161; same keys).

**C. The same stores with memory in the workspace** (`H568_WITH_MEMORY`: `p-2` of the workspace puts one memory and hands in one reference, `p-1` puts one memory, `p-9` of the workspace `ws-h568-far` puts one memory and hands in one reference; then 21 Finds of `memory` alone by each; medians).

| references of `p-1`, standing (and ended) | `p-1` none | `p-1` memory | `p-2` memory | `p-9` memory, other workspace | `p-2` memory where it holds no reference |
| --- | --- | --- | --- | --- | --- |
| 0 | 182 | 180 | 177 | 177 | |
| 1,000 | 1,389 | 1,451 | 548 | 553 | |
| 1,000 (10,000) | 1,879 | 1,949 | 995 | 972 | 187 |
| 10,000 | 14,045 | 14,186 | 4,320 | 4,333 | 188 |
| 10,000 (30,000) | 15,449 | 15,277 | 5,818 | 5,883 | 182 |
| 100,000 | 158,132 | 156,674 | 49,546 | 49,195 | |

Per row, by these tables: in a workspace without memory a standing reference costs its principal's Find 0.8 to 1.1 microseconds and an ended one 0.16 to 0.29, and nobody else pays; with one memory in the workspace a standing one costs its principal 1.2 to 1.6 and an ended one about 0.05, and every reader of the data root that holds a row of its own pays 0.38 to 0.49 for each standing reference of anybody and 0.04 to 0.05 for each ended one.

**D. What a write takes** (tip; median of 30 in milliseconds; quiet). A first hand-in: 4.2 to 4.4 (1,000 in 4,238, 4,348 and 4,377 ms, three copies).

| copy | equal hand-in | hand-in over a standing reference | `retire` |
| --- | --- | --- | --- |
| 1,000 fresh (4 copies) | 2.90 to 2.99 | 12.5 to 12.9 | 9.7 to 9.9 |
| 1,000 changed:1, changed:3, deleted:1, deleted:3 (5 copies) | 2.96 to 3.01 | 12.3 to 12.8 | 9.7 to 9.9 |
| 1,000 changed:10 | 3.06 | 14.2 | 11.4 |
| 1,000 changed:30 | 3.09 | 13.3 | 10.6 |
| 10,000 fresh | 3.03 | 13.0 | 10.0 |
| 10,000 changed:3 | 3.08 | 14.0 | 11.5 |

**E. What a write leaves in `kernel.sqlite`.** A first hand-in 6.4 KB at 10,000 and at 100,000, 8.4 at 1,000; a changed one 7.0 to 8.7; a record handed in and retired 10.4 to 11.0; an equal hand-in 1.55 to 1.61 (G). By `dbstat` on the fresh 10,000 (15,908 pages, 197 free): `change_event` 20.5 MB in 20,005 rows, `operation_receipts` 4.6, `decisions` 4.6, `commit_log` 4.1, `admission_decisions` 3.4, two indexes of operation keys 5.6, `object_registry` 2.1, `idx_decisions_scope_fk` 1.8. On changed:1 of 10,000 (36,812 pages, 0 free): `change_event` 53.4 MB in 60,005 rows, receipts 12.4 in 30,002 rows. The same changed:1 of 1,000 left 16.3 MB made slowly and 22.1 MB made fast, on both builds.

**F. The ways to throw a copy away** (`h568_disposal`, tip, 1,000 records that each changed once; each moment read behind a restart).

| moment | rows / live | commits | bytes | `own`, and how many of 45 it names |
| --- | --- | --- | --- | --- |
| reconciled once in place | 2,000 / 1,000 | 2,020 | 22,122,496 | 1,431; 45 |
| behind `workspace delete-memory` (4.8 s; exit 0; `{"joined":[],"state":"done"}`) | 2,000 / 0 | 2,028 | 26,546,176 | 519; 0 |
| behind a hand-in of every record at the orders from 1 (2.3 s; `{"missing": 1000}`) | 2,000 / 0 | 3,030 | 28,135,424 | 521; 0 |
| made anew in the same workspace, above the last order (5.0 s; `{"written": 1000}`) | 3,000 / 1,000 | 4,032 | 36,651,008 | 1,655; 45 |
| the next generation in a workspace of its own (4.9 s; `{"written": 1000}`) | 4,000 / 2,000 | 5,034 | 45,060,096 | 1,268; 45 |

**G. A pass of equal hand-ins** (`h568_equal_pass`; each record handed in again as it stands; `each` median, least, most in microseconds). Every hand-in `written`; `keys=32:6c00fb0b` behind each pass.

| build | records | pass ms | each | commits | bytes | bytes each |
| --- | --- | --- | --- | --- | --- | --- |
| tip | 1,000 | 2,230 | 1,922 / 1,389 / 11,746 | 1,002 -> 2,004 | 9,330,688 -> 10,878,976 | 1,548 |
| prototype | 1,000 | 324 | 315 / 298 / 1,605 | 1,002 -> 1,004 | 9,318,400 -> 9,318,400 | 0 |
| tip | 10,000 | 23,704 | 1,976 / 1,338 / 20,814 | 10,002 -> 20,004 | 73,641,984 -> 89,747,456 | 1,610 |
| prototype | 10,000 | 3,257 | 319 / 291 / 1,567 | 10,002 -> 10,004 | 74,436,608 -> 74,436,608 | 0 |

The prototype's read stands ahead of every `refer`, so one that is not equal pays it too: 1,000 first hand-ins took 4,555 ms on the prototype against 4,238 to 4,377 on the tip, and a hand-in over a standing reference 12.7 and 12.9 ms against 12.3 and 12.5 (`copies-proto2-1000-q1.log`, `copies-tip-1000-q1.log`).

**H. The cases of a host that keeps no list and no journal** (`h568_cases`, twelve records; the host's count at a record's last change is the order of its hand-in; "level": the Find of the word all hold names the host's keys and no other, and each record's own word names it alone).

| case | as found | behind a hand-in of every record (both builds) | behind a pass with its end (prototype) |
| --- | --- | --- | --- |
| `level` | level | level, `{"written": 12}` | level, `written/written` |
| `away` | differs | differs: `rec-000002 stands and the host has no such record` | level |
| `lost-retire` | differs | differs: `rec-000003 stands and the host has no such record` | level |
| `rolled-back` | differs | differs: `rec-000002 stands and the host has no such record` | level |
| `emptied` | differs | level, `{"written": 12}` | level |
| `deleted` | differs | level, `{"missing": 12}` and each again at a new count | level |
| `second-writer` | differs | differs: `rec-000099 stands and the host has no such record` | level |
| `restart-inside-pass` | | | the end answers `missing`, the copy differs; behind a pass made again: level |

On the tip the two ends of a pass answer `missing/missing` and the third moment reads as the second.

**I. What a pass costs, and where one commit no longer carries its end** (prototype; the hand-ins are equal ones).

| records | named | gone | hand-in ms | end | end ms | stand behind it |
| --- | --- | --- | --- | --- | --- | --- |
| 1,000 | 990 | 10 | 327 | `written` | 12 | 990 |
| 1,000 | 890 | 100 | 294 | `written` | 19 | 890 |
| 1,000 | 390 | 500 | 129 | `written` | 42 | 390 |
| 10,000 | 9,900 | 100 | 3,274 | `written` | 46 | 9,900 |
| 10,000 | 8,900 | 1,000 | 2,946 | `written` | 112 | 8,900 |
| 10,000 | 3,900 | 5,000 | 1,291 | `written` | 461 | 3,900 |
| 10,000 | 5,000 | 5,000 | 1,598 | `written` | 467 | 5,000 |
| 100,000 | 50,000 | 50,000 | 16,472 | `unavailable` | 5,001 | 50,000 at once and behind a restart; the end again: `missing` |

The three ends of 1,000 taken while my copies were being written beside them: 98, 64 and 226 ms.

**J. One restart of 10,000 records, of which 100 changed, 100 were deleted and 100 are new while the daemon was down** (`h568_restart`; two runs; the second word for word, the first's milliseconds behind it).

| build | way | requests | ms | commits | bytes added | level |
| --- | --- | --- | --- | --- | --- | --- |
| tip | `journal`: the host kept a journal and a list | 300 | 2,736 (2,712) | 10,003 -> 10,309 | 2,785,280 | level |
| tip | `again`: every record handed in as it stands | 10,000 | 25,261 (24,729) | 10,003 -> 20,007 | 18,038,784 | differs: `10100 references stand for 10000 records` |
| prototype | `journal` | 300 | 2,813 (2,790) | 10,003 -> 10,310 | 2,830,336 | level |
| prototype | `again` | 10,000 | 5,166 (5,032) | 10,003 -> 10,207 | 2,187,264 | differs: `10100 references stand for 10000 records` |
| prototype | `pass` | 10,002 | 5,125 (4,857) | 10,003 -> 10,210 | 2,633,728 | level, `written/written` |

**K. What the prototype must not do, and the landed suites on it.** `h568_guards`: a pass of `p-1` beside two references of `p-2` of the same workspace: `written/written`, `p-1: level`, `p-2 finds 2 of 2`; behind `workspace archive` (`{"state":"archived",...}`): `an equal hand-in: denied the pass's beginning: denied its end: denied`, on the tip as on the prototype; behind `workspace restore` (`{"state":"open"}`): `an equal hand-in: written`. Suites on the prototype: `portable_build host_references` 6 passed; `portable_gateway host_references` 21 passed, 1 failed (`a_hand_in_is_told_by_its_order_and_leaves_a_digest_of_its_operation_key_alone`: `left: 9 right: 10`, "a send is a commit of its own"); `workspace_lifecycle` 258 passed; `--lib kernel_routes` 201 passed. At the branch's head: `cargo fmt --all -- --check`, `scripts/forbid-comment-markers.sh`, `scripts/forbid-tool-literals.sh`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` and `cargo doc --workspace --no-deps --all-features --locked` under `-D warnings`, each exit 0.

**Added 17:45 UTC, two rows behind the table's first form.** G at 100,000, over the stores of the fresh copy (17:38 to 17:44 UTC): tip `pass_ms=247261 each_us 2032 1040 36600 commits 100002 -> 200005 store_bytes 645660672 -> 807735296 bytes_each=1620`; prototype `pass_ms=31508 each_us 312 255 32591 commits 100002 -> 100005 store_bytes 645660672 -> 645660672 bytes_each=0`; `keys=32:6c00fb0b` on both. I on the prototype's last build, whose end of a pass retires 10,000 references a commit at most and answers `changed` while more stand unnamed: `pass-limit 100000 named=50000 gone=50000 hand_in_ms=16319 begin=written end=written ends=5 end_ms=6508 longest_ms=1331 rows_live at once=50000 the end again=missing behind a restart=50000`; the smaller rows read 13, 20, 45 ms (1,000) and 51, 139, 404 and 419 ms (10,000), one end each; the cases of H, the guards of K and the `pass` of J (5,127 ms, level) read as on the build before. The rows of H to K above are of the build at `08c1aac1bb`.

**Added 18:08 UTC: B read a second time.** The thirteen stores of B, taken up again from new copies and read with nothing else of mine at work (`measure-final-q2.log`, 18:06 to 18:08 UTC), in the table's order, `none`: 154; 942; 1,139; 3,215; 9,123; 3,233; 9,212; 9,095; 11,761; 17,415; 11,663; 17,532; 110,990; `memory`: 152; 1,004; 1,211; 3,310; 9,212; 3,324; 9,240; 9,326; 11,809; 17,576; 11,820; 17,481; 110,308; `own`: 1,225; 1,419; 3,505; 8,626; 3,515; 9,748; 9,802; 13,044; 20,488; 12,867; 19,131; 110,697; `every`: 14,889; 16,268; 19,184; 28,899; 20,435; 158,551; 157,854; 171,019; 187,241; 169,320; 183,790; 1,870,117; `p-2`: 152 to 187. Every cell stands within 3.3 percent of its first reading, but `every` at 1,000 changed:10 (5.1 percent), and no cell changes its place.
