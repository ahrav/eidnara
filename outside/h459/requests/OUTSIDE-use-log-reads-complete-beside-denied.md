OUTSIDE use: in seven of 49 printed lines the host's log reads `complete` where the line says `denied` or `partial` of the live source

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h459 (use, ergonomics, for the source's statement O3.4), x86_64, 17:03 to 17:57 UTC on 31 December; the default
branch at `d515c65a30`; the example `live_question` on a daemon and gateway built from that commit, against the
seat's own service. Each case ran once, and 37 of them a second time.

**What I saw.** The example passes the gateway's log through to its own standard error, and the head comment calls
it the host's ("The log is the host's alone, since it tells of each Find"). It is the one stream an operator of
such a host can watch, since standard output is the answer. Its line for a Find holds one word, the least coverage
among the sources of that Find, and the gateway knows the candidates it was handed and nothing of the service. So
wherever the host's own word for its service is not `complete`, the log's word can still be:

| cases | the printed line says of `host_records` | the log's line of the last Find says | why |
| --- | --- | --- | --- |
| c09, c10, a15 | `denied` | `"outcome":"complete"` | the Find named `memory` alone |
| c11 | `denied` | `"outcome":"complete"`, twice | a first Find with her records, a second of `memory` alone |
| c12 | `partial` (the service said `all: false`) | `"outcome":"complete"` | every candidate handed over was searched |
| c13, c14 | `partial` (the host dropped 1 of 3, 3 of 5 records) | `"outcome":"complete"` | the dropped records were never handed over |

That is 7 of the 49 lines that the states printed (the five repeats behind the keeping gateway left out). In each of
the seven the example of the default branch writes no line of its own on standard error either, so that stream
holds no sign that her access was refused or that a part of the records is missing. In the other direction the log
does speak, by its own rule: where the service gave nothing and the Find names `host_records` without a
`candidates` member, the log's word is `unavailable` (c02 and the like), beside a memory that was searched whole.

**The command that counts it**, over `~/research/outside/cases/` (the records hold both streams):

```
for f in [abcm]*.txt; do   # the printed line's word for host_records against the last Find's word in the log
  hr=$(sed -n '/^--- standard output/{n;p}' $f | jq -r '.sources[] | select(.source=="host_records") | .outcome')
  log=$(sed -n '/^--- standard error/,/^--- status/p' $f | grep '^{"event":"answered"' | jq -r 'select(.outcome=="complete" or .outcome=="partial" or .outcome=="unavailable" or .outcome=="denied") | .outcome' | tail -1)
  [ "$log" = complete ] && [ "$hr" != complete ] && echo "${f%%-*}: $hr against $log"
done
a15: denied against complete … c14: partial against complete        (7 of 49 printed lines)
```

**Where it stands.** The gateway's log line is the gateway's (`docs/portable-contract.md` and the README's bullet
"The gateway": "the least coverage word among the sources that a Find asks for and the binding serves"); seat h431
filed its one word for a whole Find this morning (`OUTSIDE-use-log-one-word-for-all-sources`). This finding is the
host's half: the example in `crates/portable-conformance/examples/live_question.rs` writes the service's outcome to
standard output alone.

**What it does to the statement.** O3.4: freshness is reported for each source. It is, on the printed line. On the
stream that the operator of the host reads, the live source has no report at all, and the only word there says
`complete`.

**What I would change.** One line of the example's own on standard error for the service's outcome where it is not
`complete`, in the manner of its other lines: `live_question: the service denied the person`, `live_question: the
service gave a part`. Neither holds a text, a key, a query or a handle. The seat's prototype (`cfaa9198cc`) already
says the dropped records (c13, c14) and every cause of `unavailable`; these two are not in it, since the ticket's
test holds the silence beside `denied` and `partial` on purpose.

**Added at 18:19 UTC.** Ticket #2602 holds that nothing of a record that the person may not read is "printed,
counted or hinted at beyond the word `denied`" (its I2). The two lines proposed above say that word, and the word
`partial`, on the other stream and nothing more; a line with a count would break it beside `denied`.
