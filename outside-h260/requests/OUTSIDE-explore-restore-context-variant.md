OUTSIDE explore: the restore beside an admitted search, second part: a copy of `eidnara/context` put back ends the same way, and here the daemon names it `Corruption`

## What I need

Nothing. This is an outside seat's finding for the lead. It adds the README's second unit of a copy to `OUTSIDE-explore-restore-leaves-search-dead`; read the two together.

## What I have

Seat h260 (explore, fields), build of the default branch at `6b2eedd55`, host x86_64. Branch `eid-outside/eid-1/outside-h260-fields`. Driver: `outside-h260/drivers/roads2/restore-context.ts` (the first part's driver with `eidnara/context` in the place of `eidnara`); log `outside-h260/evidence/logs/restore-context.log`; roots `/data/tsw/tmp/h260.FVfAD5/x/rsc-later`, `rsc-pre-start`, `rsc-after`.

**Why.** The README names two units of a copy: `$XDG_DATA_HOME/eidnara` (README.md:232-233, the first part) and, for the pinned build's way back, `eidnara/context` whole (README.md:825: "copy `$contract/data/eidnara/context` whole with `cp -a`"). With `context` alone the search profile is not rolled back, so the selected family keeps its file and stands ahead of the kernel that came back. That is the state the first part named as not run.

**The run.** As the first part: search admitted, 120 memories, caught up, stop, copy; start, 120 more, 20 retired, 10 corrected, caught up (`checkpoint 288, tip 288`), stop; `context` moved away and the copy put in its place; start.

The checker on the root before the start (`rsc-pre-start`):

```
BAD  S04 search: the projection's checkpoint is not beyond the kernel's tip ...: breaks 1 (checkpoint 288, tip 125, behind by -163)
BAD  S05 search: each live row of the search names a kernel object that still stood at the projection's checkpoint ...: checked 440, breaks 260
BAD  S06 search: each kernel descriptor that stood at the projection's checkpoint has its live row in the search ...: checked 240, breaks 60
BAD  S07 search: each row's evidence exists in the kernel with the digest the row records: checked 500, breaks 260
```

The daemon's log behind the start:

```
daemon: search lifecycle rebuild required: Corruption
daemon: search lifecycle did not advance: outbox consumer has not reached the commit-log tip; reconcile: selected family prefix contradicts the kernel: active checkpoint differs from certified prefix
daemon: search lifecycle did not advance: every episode of the allowance is consumed
```

`search.lifecycle.status` 30 s behind the start, and again behind 60 new memories, a stop and a further start:

```
"admission":{"reason":"no_family","state":"refused"}
"progress":{"blocked":"did not advance: every episode of the allowance is consumed","checkpoint":null,"lag_commits":null,"rebuilds":{"completed":0,"recorded":1,"renewed":0},"tip":127}
"record":{"attempt_id":"rebuild-search-projection-2","cause":"Corruption","consumer_id":"search-projection-2","episodes":{"allowance":3,"consumed":3,...},"state":"intent","transition":"Rebuilding"}
```

`eidnara-host status`: `"ok":true,"state":"running","reason":"healthy"`. The operator's `eidnara-host search rebuild` answered `{"kind":"terminal","terminal":"not_current"}`, and the status 30 s later was the same. The checker behind all of it (`rsc-after`): S04 (checkpoint 288, tip 189), S05 260, S06 180, S07 260, unchanged or grown.

**What this adds.** The daemon does read this state at its start: it calls the family corrupt and records a rebuild, which is the right judgment. The rebuild then spends its three episodes without advancing ("outbox consumer has not reached the commit-log tip") and stops. So for both units of a copy that the README names, a root with an admitted search ends with the search refused, a status that reads healthy, and no `search` command that helps. In this variant the family that stays selected holds 260 rows of memories that the kernel no longer has; the search is refused, so nothing serves them.

**What I would change** is the first part's list, with one line more: a rebuild that a start records for `Corruption` or for a missing selection should be able to seed a family from the kernel as a first build does, whatever the old consumer's position was; today the old family's bookkeeping outlives the store it described.

**Limits.** One run. The search is admitted only where an operator installed admission records; a default install has no family. Not run: the same with a kill in the place of the clean stop before the copy.
