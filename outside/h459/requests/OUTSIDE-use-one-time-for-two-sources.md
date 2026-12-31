OUTSIDE use: the example's line has a time for one of its two sources, and one `partial` for a service that gave a part and for records the host dropped

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h459 (use, ergonomics, for the source's statement O3.4), x86_64, 17:03 to 17:20 UTC on 31 December. Build: the
default branch at `d515c65a30`; daemon and gateway by `cargo build --release -p daemon --bin eidnara-host --locked`,
the example by `cargo build -p portable-conformance --example live_question`; the seat's own service
(`~/research/outside/svc.ts`). Each case ran once. The clause of O3.4 under it: "freshness is reported for each
source".

**What the example prints where both sources answer whole** (c01, the level state):

```
"sources":[{"freshness":"current","outcome":"complete","source":"memory"},{"fetched_at_ms":1798736624221,"outcome":"complete","source":"host_records"}]
```

So freshness is there for each source, in two forms: a word for the memory, an instant of the host's clock for the
service. Of the 28 lines printed by 17:21 UTC that hold a report of `host_records` with `complete` or `partial`, 28 hold
`fetched_at_ms` and 0 hold `freshness`; of all 52 printed lines, 51 hold `freshness` beside `memory` and 0 hold a time
there (the one without is m02, `unavailable`). `fetched_at_ms` lay between the service's answer to `access` and its
answer to `records` in 28 of 28, by the service's own log. Three things that an engineer who reads or stores the
line meets:

1. **`current` has no instant.** The word speaks of the instant at which the gateway made the Find's answer, and
   the line does not hold that instant, nor one of its own. Case m09: the service takes 3 s for each second reading;
   24 ms behind the Find a memory is written in the same workspace ("the harbor crane is out of order since this
   morning"); the line is printed 6,036 ms after the start, says `{"freshness":"current","outcome":"complete",
   "source":"memory"}`, and lacks that memory, which stands first when the same question is asked again at once
   (m09b). That is the contract's meaning of the word and no fault of the gateway's. But the one time on the line
   is the service's, `fetched_at_ms`, which is earlier than the Find: read side by side, the source with a time
   looks like the older one, and the source that is 6 s behind at the print carries the word `current`. In c22 (a
   service that takes 4.5 s for each of 33 requests, which the wait of 5,000 ms for one request allows) the line is
   printed 148,565 ms after the start with `current` beside the memory, 139 s behind the Find, and nothing on
   either stream between the Find's log line and the end.
2. **`partial` beside the service is one word for two causes and holds no count.** c12: the service says `all:
   false`. c13: the service says `all: true` and gives one key twice; the host drops one record of three. c14: the
   service says `all: true`; the host drops three of five (a key of 513 bytes, a revision of 2^53, a text over 4,096
   bytes). The three lines are the same bytes but for the time (`jq -c 'del(.sources[1].fetched_at_ms)' | sha256sum`:
   `55119edd9aa0f376…` three times), and the example writes no line on standard error in any of them. For the first
   the engineer asks the service for the rest; for the other two he repairs records, or his host, and no further
   fetch will ever make the word `complete`. The head comment states the rule ("is not sent, and the word is then
   `partial` too"); the line gives no way to tell.
3. **`complete` and `current` beside a memory that gave nothing because it is not there.** m05: the daemon's user
   file holds `{ "memory": { "enabled": false } }`, and the daemon's log says "was read whole and turns memory off";
   three memories of the workspace hold a word of the query; the line shows none and says
   `{"freshness":"current","outcome":"complete","source":"memory"}`. a07 and a16: a workspace name that was never
   written (a typing error, a path) gives the same report and the service's records alone. The README says this of
   the reference client ("at `complete`, check for `false` in the `enabled` member"); nothing says it of this
   example, whose reader takes the two words for "searched whole, nothing on this".

**The commands.** Each is `XDG_DATA_HOME=<data root> live_question 127.0.0.1:<port> ada <workspace> 'harbor crane'
<eidnara-host> gateway` against a state of the service; the records hold the state, both streams, the status, the
time and the service's log: `~/research/outside/cases/c01-level.txt`, `c12-a-part.txt`, `c13-a-key-twice.txt`,
`c14-out-of-bounds.txt`, `c22-slow-4500ms-forty-records.txt`, `m05-memory-off.txt`,
`m09-memory-written-during-second-reading.txt`, `m09b-asked-again.txt`, `a07-workspace-space.txt`.

**Where it stands.** `crates/portable-conformance/examples/live_question.rs`: `fetched_at_ms` is taken in `run`
(lines 142 and 143) and written in `answered` (line 298); the memory's report is `report(&reports[0])` (line 302),
the gateway's own; the records are dropped in `run` (lines 152 to 160) and `*all &= records.len() == count` folds
the drop into the service's word.

**What I would change.** (1) One more member on the line, the instant at which the host sent the Find (or one
`asked_at_ms` for the whole line), so that both sources have a time on the host's one clock and a stored line can be
aged. It costs one `SystemTime::now()` and no change to the contract. (2) Beside `partial` for the service, a
count of the records that the host did not send, as a member (`"not_sent":3`) or as a line on standard error in the
manner of the bound's line; a count holds no text and no key. (3) One sentence in the head comment that a memory
which is switched off or a workspace that was never written reads `complete` and `current`, with the README's
remedy.

**Added at 18:19 UTC.** The count of the second change may be said only beside `partial`: ticket #2602 holds that
nothing of a record that the person may not read is counted beyond the word `denied` (its I2), and her access can
end between the fetch and a second reading. The prototype's commit `dfdc9b74de` says it so; its first commit did
not, and the request `OUTSIDE-use-prototype-phrases` tells of the correction.
