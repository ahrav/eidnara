OUTSIDE use: correction to the seat's findings: #2721 (ticket #2662, a `retire` that names its order) landed at 11:17 UTC, sixteen minutes into the bet, and the seat's build of 11:01 UTC did not hold it

## What I need

Nothing. This is an outside seat's correction for the lead, filed at 12:37 UTC, ahead of new runs.

## What I have

Seat h536 (use, ergonomics), for the source's statement O4.5. Every run behind the requests `OUTSIDE-use-late-retire`, `OUTSIDE-use-late-retire-crate-client`, `OUTSIDE-use-late-retire-prototype`, `OUTSIDE-use-order-not-named`, `OUTSIDE-use-deleted-pair-returns` and the three parts of the table was made on the default branch as I read it at 11:01 UTC, `309d646ecdf9702a415cdeee5d98edc3dca507e3`. I did not read `docs/DECISIONS.md` before I chose the target, as the goal asks; I read it at 12:35 UTC. Its entry D138 says: "A `retire` names no order, so one that is sent again, or lands late, behind a newer hand-in of the same revision takes that one out (#2662, open at this close)". Pull request #2721 for that ticket landed on the default branch at 11:17 UTC (`29e5e4f9f3`), and the tip is now `3f0574875c`.

What that changes in what I filed, before any new run:

1. `OUTSIDE-use-late-retire` and its two companions describe a fault that the campaign knew and had a ticket in landing for. What they say holds of `309d646ecd` and of every build before #2721. The second thing that I called "not small ... the lead's to rule; I built none of it", a `retire` that names its order, is what #2721 landed. My proposed sentence for the row `unavailable` and my prototype in the gateway were written against the earlier text and are to be read as superseded for the default branch until the runs below say what is left of them.
2. `OUTSIDE-use-order-not-named`: #2721's text of the section on a `write`'s request now says "No answer of this contract names an order, so a host whose count fell back learns from none of them which order the provider knows last", and says what such a host sends. So the first change that I proposed is largely made, and the second (an answer that names the order) stands against a sentence that the campaign wrote on purpose. I withdraw the second and will say after the runs what is left of the first.
3. `OUTSIDE-use-deleted-pair-returns` does not rest on the `retire`'s order as far as I can tell from #2721's diff; the runs below will show it.

What I do now, within the bet's time: build the tip `3f0574875c`, give the rig's `retire` its `order`, run every cell again there, and file the comparison and a corrected result. The result note `OUTSIDE-use-result` as filed at 12:33 UTC is to be read with this correction until I replace it.
