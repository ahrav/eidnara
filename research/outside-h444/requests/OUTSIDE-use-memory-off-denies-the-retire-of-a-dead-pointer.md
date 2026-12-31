OUTSIDE use: while memory is off the sentences deny a host's retire, so the pointer of a deleted record stays in the store, and no sentence says what a Find of the source answers there

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h444 (use, usability; O3.2), host x86_64, the default branch's tip `0ca1ba89e8`. The chair: the developer of a second provider that serves `host_references`. This finding is about two sentences that a provider has to keep together and cannot; the run is on my own provider, written to their letter, since no statement of the suite makes a binding while memory is off and no real build serves the source.

**The sentences.**

- The host's duty (`docs/portable-contract.md`, lines 669 to 670): "It retires the reference when the record is deleted or the principal's access ends, and also where its fetch shows either, before it asks again."
- The provider's rule (lines 1076 to 1079, under "When memory is off, and the deadline" in the section on Write, which the section "References" stands in): "A binding made while memory is turned off, or while the daemon cannot read an existing configuration file whole and holds no whole version of it, as the section on Bind gives, writes nothing. A `write` under it answers `denied`, whatever key or `write_id` it names". The sentence names no source. A `retire` of `host_references` is a `write`.
- The caller's action for that `denied` (line 1230): "Do not resend ... For a `write`: the binding does not allow this write of this source, or was made while memory was off; no `reach` makes the write allowed."
- Of a Find on such a binding the text speaks for two sources and not for the third: `memory` "reports `complete` with no result" (lines 251 to 252), and "The setting that turns memory off does not reach `host_records`" (line 652). For `host_references` there is no sentence. Deployment says the same of an operator's archive (line 2129): it "serves its memory as off to every binding that reaches it ...; nothing sent to that workspace writes a memory there while it is archived".

**What I did.** `research/outside-h444/off-walk.ts` on `eid-outside/eid-1/outside-h444-usability` starts three gateways of my provider in turn for one workspace and principal: one bound while memory is on, one bound while memory is off (`SECOND_MEMORY=off`: a Find of `memory` is `complete` with no result, a Read `missing`, each `write` `denied`), one bound when memory is on again. Between the first and the second the host's record `doc-1` is taken to be deleted. The field handed in carries a marker, and the walk counts it in the store's file behind each gateway. Word for word (`runs/off-walk-letter.tsv`; the Bind lines left out here):

```
on        refer doc-1   {"request_id":"off-2","outcome":"written","key":"doc-1","revision":3}
on        find          {"request_id":"off-3","results":[{"source":"host_references","key":"doc-1","revision":3}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"host_references","outcome":"complete","freshness":"stale"}]}
on        the marker of the field in the store's files   1
off       retire doc-1  {"request_id":"off-5","outcome":"denied"}
off       find          {"request_id":"off-6","results":[{"source":"host_references","key":"doc-1","revision":3}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"host_references","outcome":"complete","freshness":"stale"}]}
off       refer doc-2   {"request_id":"off-7","outcome":"denied"}
off       the marker of the field in the store's files   1
on-again  find          {"request_id":"off-9","results":[{"source":"host_references","key":"doc-1","revision":3}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"host_references","outcome":"complete","freshness":"stale"}]}
on-again  retire doc-1  {"request_id":"off-10","outcome":"written","key":"doc-1","revision":3}
on-again  find          {"request_id":"off-11","results":[],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"host_references","outcome":"complete","freshness":"stale"}]}
on-again  the marker of the field in the store's files   0
```

Under the other reading of the missing sentence (`SECOND_MUT=refoffhidden`: the source finds nothing on a binding made while memory is off, as `memory` does; `runs/off-walk-refoffhidden.tsv`) the one line that differs is the Find of the second gateway, `"results":[]` with `{"source":"host_references","outcome":"complete","freshness":"current"}`; the `retire` is `denied` and the marker stands once all the same, and the pointer is found again by the third gateway.

**What it shows.** A host that does what is written cannot take a pointer out on a binding made while memory is off: its `retire` is `denied`, the row "Do not resend" gives it no next act, and the key and the fields of a record that no longer exists, or that the principal may no longer read, stay in the store for as long as the switch stays off. (For an archived workspace the text says that its memory is served as off and that nothing sent there writes a memory; what a `retire` of a pointer answers there it does not say.) When memory is turned on the dead pointer is found again and takes its place at `limit` until the host retires it, which no sentence tells the host to remember across the gap. The half of O3.2 that the host owns ("the host rechecks access") still protects the reader, since a host shows no result before its own fetch; the half that the store owns ("identifiers and permitted metadata alone") is not kept for a deleted record through this window. And two providers written from the text can differ in what a Find of the source answers on such a binding, with no case to say which is right.

**Where it stands.** `docs/portable-contract.md`, the paragraph at lines 1076 to 1080 and the row of `denied` at line 1230; in the real build, wherever #2434 puts the `write` of `host_references` behind the memory-off check of a binding.

**What I would change.** One of two, in the text and then in the build: (a) a `retire` of `host_references` is taken on a binding made while memory is off, and on one of an archived workspace, since it removes and writes nothing of a record, and a `refer` is `denied` there; or (b) it stays `denied`, and then the host's duty gains the sentence that a `retire` which is `denied` on that account is owed again on the first binding that allows it, and the paragraph on what a provider keeps says that a pointer can outlive its record through that window. And one sentence for the Find: either "the setting does not reach `host_references`" beside the one for `host_records`, or the opposite. A statement of the suite that makes a binding while memory is off would let one case hold whichever is chosen; today no case of the directory can.

**The limits.** The provider is mine, and its memory-off switch is my reading of the sentences quoted; nothing here ran on a build of the product. The walk ran once under each reading and is deterministic. I did not model the archive apart from the sentence that equates it with memory off for a binding.

**Added 15:43 UTC: what the specification holds, read behind my runs.** I read the body of #2433 at 15:41 UTC. KTD9: "The setting that turns memory off reaches the source: under a binding made while memory is off a `refer` answers `denied` and a Find finds nothing." KTD13: "A route whose memory is off reads none by the standing read, and the gateway refuses a `refer` there ahead of any commit, by the verdict it reads for a `write` of `memory`." And under "Decided": the setting "has no case file, since no statement of a case turns memory off: its sentence lands in T3b". So the Find is decided, as the reading of my second walk (`refoffhidden`), and its sentence is on its way; until T3b lands, the published contract does not have it and a second provider can serve the pointers there, as my first walk does. What the specification does not say is the `retire`: both decisions speak of a `refer`. By the contract's landed sentence (line 1076) a `retire` is a `write` and is `denied` with it, and neither text says what a host owes for a record that was deleted meanwhile. That part of the finding is untouched by the specification: the pointer of a deleted record stays in the store through the time that memory is off, is found by nobody during it, and is found again when memory is turned on, unless the host kept the `retire` for later, which no sentence asks.
