OUTSIDE use: prototype: the memory list names by id each rejected approach that it leaves out as expired

## What I need

Nothing. This is an outside seat's prototype for the lead to weigh; it opens no pull request.

## What I have

Seat h439 (use, ergonomics), host x86_64 by `uname -m`, for the source's statement O3.1. One commit on the seat's branch `eid-outside/eid-1/outside-h439-ergonomics`, cut from the default branch at 92e7843059a468ee462ce5c7177fbfa0b19b807f: `663a394c5a`, "Prototype (outside seat h439): the memory list names by id each rejected approach that it leaves out as expired". It is the smaller of the changes that the finding `OUTSIDE-use-an-expired-approach-is-counted-exported-and-read.md` names.

**What it closes.** A project that `eidnara projects` counts at 3 read `2 memories of $W.` in `/eidnara-memory-mark list --all`, with no word of the third, and the id of the expired approach stood in no list, so a person had no documented way to the id that `workspace erase-record` needs.

**What it changes (3 files, 76 lines added, 1 removed).**

- `packages/opencode-plugin/src/shared/memory-list.ts` (23 lines, shared by Pi and OpenCode): `expiredLines` makes one line of the rows of the read that are memories and that `isServedMemoryDecisionRow` leaves out, which today are the rejected approaches past their `Expires at`. The line stands behind the list's count and behind `has no memory to list`: `1 rejected approach is past its expiry and not listed; its text stays in the store: mem_….` With more than eight it prints eight ids and `and N more`. The count, the rows, the pages, the search and the status are as before.
- `packages/opencode-plugin/src/shared/memory-list.test.ts` (49 lines): two tests. One seeds a typed rule, an approach with an expiry ahead, one with none and then one and two with an expiry behind, and holds the listed ids and the line's words and ids to values written in the test; the other holds the line behind `has no memory to list`. Both fail on 92e7843059 (2 fail, 0 pass), where the line is absent; the first also rejects a line that names an approach which has not expired.
- `README.md` (4 lines beside line 77): that an approach which the agent recorded as rejected carries an expiry, 90 days where the agent names none, that the list and the status then show and count it no more, that its text stays stored and `eidnara projects` still counts it, and that the list prints its id.

**What I ran, on this branch.**

- `bun test src/shared/memory-list.test.ts`: 117 pass, 0 fail. `bun run test` of `packages/opencode-plugin`: 7,810 pass, 0 fail, 219 s. `bun test` of `packages/pi-plugin`: 1,830 pass, 0 fail, 93 s. `bun run typecheck` of both packages: exit 0. `bun run lint` of `packages/opencode-plugin`: exit 0 (36 warnings that the default branch has too; the first run named one format error in my lines, which `biome format --write` took). `scripts/forbid-comment-markers.sh`: exit 0.
- The person's seat, once: `rig/roads3.ts` again with the rebuilt plugin (the pinned Pi over the fixture daemon, one typed rule, two seeded rejected approaches of which one expired in 2023). `/eidnara-memory-mark list --all` read (`out/roads3-prototype.log`):

  `2 memories of $W.`
  `1 rejected approach is past its expiry and not listed; its text stays in the store: mem_353f73a1aad93d3236eaea9aecde359a.`

  and `eidnara projects` read `memories stored: 3` beside it, so the two counts can now be laid side by side: 2 listed and 1 named.

**What it leaves.** `eidnara projects`, `workspace show` and `workspace export` still count and write an expired approach as live: those are the daemon's and the gateway's, and a count of expired rows there needs the daemon to read each summary, which is a ticket's work. `/eidnara-status` still reads `Memories: 2`. A search and the block were not changed. The line is not printed where the list answers words that no memory holds. The README's 90 days are those of `ANTI_MEMORY_DEFAULT_TTL_MS`, which the repository's own test of the memory tool runs (`tools.test.ts`, "an omitted or explicit null expiry defaults the anti-memory horizon", 1 pass on this branch); the seat made no memory by the agent's tool itself.

**Not run.** `bun run check:repo` whole (its `build` and the e2e package's tests), the OpenCode road of the list, and a list whose read was cut (`Older ones were not read`), where an expired approach among the older rows is named by no line.
