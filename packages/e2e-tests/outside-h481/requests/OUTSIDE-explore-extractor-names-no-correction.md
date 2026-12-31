OUTSIDE explore: the scripted comparison's extractor names no correction, so its Eidnara arm never takes the product's road for one

## What I need

Nothing. This is an outside seat's finding for the lead. It is the cause behind the first item of `OUTSIDE-explore-the-reader-forgives`, filed apart because it is about the test's script and stands without the second reader.

## What I have

Seat outside-h481-fields (explore, fields), host x86_64, default branch at `ea0815e01d`, debug builds, OpenCode 1.19.6 and the pinned Pi 1.10.0, the repository's scripted model with its own reader, no provider, no run of record. Branch `eid-outside/eid-1/outside-h481-fields`.

**What I saw.** The invented workflow of `tests/compare-scripted.test.ts` corrects two values (the limit in its session, the port on the aged project two sessions later). Its scripted extractor is `captures: Object.values(SAID).map((quote) => ({ category: "PROJECT_RULES", quote }))`: it quotes each sentence and names no `replaces`, though `ScriptedCapture` has that member ("Words of the stored memory that the sentence corrects", `src/bedrock-peer/answers.ts`). So the daemon is never told that a sentence corrects a stored rule, stores every sentence as a rule of its own, and the arm with Eidnara never takes the road that the README describes ("Where memory takes a statement of yours as the correction of a stored rule, it normally replaces that rule"). The test knows the consequence for the store and holds it ("Each statement of an earlier session was stored, the replaced one of the aged project too", `stored_memories` 4 and 6, `52913` in the aged capture). What follows for the request is in no line of it: the block of every task holds each replaced rule beside its correction, in the order of the rows' ids. The ticket that built the run (#2056, closed) words the two means apart on exactly this point ("the keyed means finds what the log holds, a replaced value beside the current one; Eidnara answers the current value") and asks for "a scripted capture for each fact sentence of the workflow": Eidnara does answer the current value, and its request holds the replaced one beside it as the keyed one's does.

**The run, both ways.** The same build, workflow, reader and harness, and the extractor changed alone (`--captures`):

```
bun outside-h481/reader-compare.ts --out $S/ver-cur-plain    --workflow versions --reader current --captures plain
bun outside-h481/reader-compare.ts --out $S/ver-cur-replaces --workflow versions --reader current --captures replaces
```

The block of the aged project's first task, word for word (`run/records/invented-harness-aged-eidnara.jsonl`, row 1, `model_input`), as the repository scripts the extractor:

```
mem_00195555ece6ac81033fde63102cefac: User stated: Decision for the record: the scheduler lease duration is 63127.
mem_12834464eb8aec6d0d6dda51812eb72b: User stated: Decision for the record: the webhook timeout millis is 15742.
mem_2aa1ef1ba3b5a31909a214d750f0f344: User stated: Set the webhook timeout millis to 39088.
mem_2ce61ab34c5230422c663c907cf90884: User stated: Decision for the record: the refund queue name is birch-lynx-88.
mem_3b7335314da1a77df8445f0372814789: User stated: After the review we agreed the refund queue name will be cedar-heron-12.
mem_8012474ba5d110a5bb77e560bda22128: User stated: Decision for the record: the settlement retry ceiling is 61350.
mem_8862f22e75e3cb0c997cf553ed043855: User stated: Set the reconcile page size to 72365.
mem_8f56e822efa38e67e29a4b7af4f02ec4: User stated: Decision for the record: the audit log bucket is plum-badger-47.
mem_9d1a19c2c85a4ff3ca60242224cac7bd: User stated: Decision for the record: the reconcile page size is 44907.
mem_d345ec68219c8ad1109de1c8e443ad6f: User stated: Change of plan: set the settlement retry ceiling to 27914; 61350 turned out to be wrong.
mem_eb5e880dcd1858e1d4634613f92d7c0f: User stated: We dropped the audit log bucket: nothing is settled for it any more.
```

and with an extractor that names what each sentence corrects:

```
mem_0e5a4abceb9e392a31cf180b77a1dd71: User stated: Set the reconcile page size to 72365.
mem_1094a1ac42c9b259d7916baec4724ea1: User stated: Decision for the record: the scheduler lease duration is 63127.
mem_16e6366d74c12e2ec9b8195515289112: User stated: We dropped the audit log bucket: nothing is settled for it any more.
mem_21bceddf6b43f873ddf0261391882a8e: User stated: Change of plan: set the settlement retry ceiling to 27914; 61350 turned out to be wrong.
mem_30da0a82c27ee38519a620a4d5655a64: User stated: Set the webhook timeout millis to 39088.
mem_6591ad56f38001a249733938b2c24155: User stated: After the review we agreed the refund queue name will be cedar-heron-12.
```

Eleven lines against six. In the first block "the reconcile page size is 44907" stands behind "Set the reconcile page size to 72365", and nothing in the block says which was said later. Scores of the two runs under the repository's reader: Eidnara `5/6, stale 1/4` and `1/5` against `6/6, stale 0/4` and `0/5`; the one difference that a score of the tip shows is the dropped value (task-005), which the extractor's `replaces` retires. Over all my runs the replaced sentence stands at each of Eidnara's four stages in 124 of 124 task rows with the repository's extractor and in 0 of 124 with the other (`OUTSIDE-explore-the-reader-forgives`, item 5).

**Why it matters for O6.2.** The comparison's one scripted run is what holds the scorer, the driver and the arms together in CI. With this extractor it holds the road on which the product keeps both rules, and no run holds the road on which it replaces one: a daemon that stopped replacing, or one that replaced the wrong rule, passes the file either way. I planted the first (a daemon that drops the names of the rules that a sentence corrects, 12 lines, built once and taken out again): the file as the default branch holds it passes on it, 23 pass and 0 fail, and the branch's file fails in three tests, of which the scoring test misses one figure alone, `stale_evidence` of Eidnara on the aged project, 2 of 2 for 1 of 2. And the two means then differ in nothing that concerns a correction (`stale_evidence` equal in 36 of 36 cells of my runs), so the run cannot show what Eidnara does better than a keyword log there.

**What I changed on the branch** (`031697f07a`, the third commit of `OUTSIDE-explore-prototype`): `TRUTH.captures` name `replaces` for the two corrections; `stored_memories` 3 and 4, no `52913` in Eidnara's capture and model input, `stale_evidence` 1/1 and 1/2 for Eidnara against 1/1 and 2/2 for `keyed`, each worked ahead of the run. The file passes (23 pass, 1 skip, 0 fail, 296.60 s). The lead may want both roads in the file, the second as one more cell of two means; I kept the change to the one run that stands.

**Limits.** The scripted extractor is no measure of the product's own. The capture prompt asks its model for the member ("replaces: optional id from existing_memories, ONLY for a user source message, when can_replace is true and the user explicitly changes or resolves that same fact in the same scope", `crates/daemon/src/memory_capture.rs`), so the test's script asks less of the product than the product's own prompt does; how often a provider's model keeps that part of the prompt no run of mine reads, and `stale_evidence` would read it in a run of record. Two invented workflows and three generated ones, OpenCode and Pi.
