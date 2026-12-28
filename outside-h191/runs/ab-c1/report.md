# A/B report: /data/tsw/tmp/h191.jzgDE8/ab/c1

Model: amazon-bedrock/global.anthropic.claude-opus-5-6. est $ takes the list price of Claude Opus 5.6 and 5.5 through the global profile, with every cache write at the five-minute rate.

## Accuracy by fact kind (correct/total; s=stale a=abstained w=wrong f=failed)

| kind/scope | oc-off | oc-on | pi-off | pi-on |
| --- | --- | --- | --- | --- |
| abstain/cross_session | 0/3 (s0 a0 w3 f0) | 0/3 (s0 a0 w3 f0) | 0/3 (s0 a0 w3 f0) | 0/3 (s0 a0 w3 f0) |
| constraint/in_session | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) |
| decision/cross_session | 0/4 (s0 a0 w4 f0) | 0/4 (s0 a0 w4 f0) | 0/4 (s0 a0 w4 f0) | 0/4 (s0 a0 w4 f0) |
| rationale/in_session | 0/4 (s0 a0 w4 f0) | 0/4 (s0 a0 w4 f0) | 0/4 (s0 a0 w4 f0) | 0/4 (s0 a0 w4 f0) |
| recent_control/control | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) |
| repo_fact/cross_session | 0/3 (s0 a0 w3 f0) | 0/3 (s0 a0 w3 f0) | 0/3 (s0 a0 w3 f0) | 0/3 (s0 a0 w3 f0) |
| tool_detail/in_session | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) |
| ALL | 0/17 (s0 a0 w17 f0) | 0/17 (s0 a0 w17 f0) | 0/17 (s0 a0 w17 f0) | 0/17 (s0 a0 w17 f0) |

## Paired on/off (same probe, same world)

- oc-on vs oc-off: both=0 on-only=0 off-only=0 neither=17; exact McNemar p=1.0000
- pi-on vs pi-off: both=0 on-only=0 off-only=0 neither=17; exact McNemar p=1.0000

## Delivery diagnosis for eidnara-on misses

- oc-on constraint-006 constraint/in_session grade=wrong initialContext=true afterTools=true stale=false tools=[]
- oc-on rationale-001 rationale/in_session grade=wrong initialContext=true afterTools=true stale=false tools=[]
- oc-on rationale-004 rationale/in_session grade=wrong initialContext=true afterTools=true stale=false tools=[]
- oc-on rationale-009 rationale/in_session grade=wrong initialContext=true afterTools=true stale=false tools=[]
- oc-on tool_detail-002 tool_detail/in_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- oc-on rationale-008 rationale/in_session grade=wrong initialContext=true afterTools=true stale=false tools=[]
- oc-on recent_control-011 recent_control/control grade=wrong initialContext=true afterTools=true stale=false tools=[]
- oc-on decision-007 decision/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- oc-on decision-003 decision/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- oc-on repo_fact-016 repo_fact/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- oc-on decision-010 decision/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- oc-on repo_fact-017 repo_fact/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- oc-on repo_fact-015 repo_fact/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- oc-on decision-005 decision/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on constraint-006 constraint/in_session grade=wrong initialContext=true afterTools=true stale=false tools=[]
- pi-on rationale-001 rationale/in_session grade=wrong initialContext=true afterTools=true stale=false tools=[]
- pi-on rationale-004 rationale/in_session grade=wrong initialContext=true afterTools=true stale=false tools=[]
- pi-on rationale-009 rationale/in_session grade=wrong initialContext=true afterTools=true stale=false tools=[]
- pi-on tool_detail-002 tool_detail/in_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on rationale-008 rationale/in_session grade=wrong initialContext=true afterTools=true stale=false tools=[]
- pi-on recent_control-011 recent_control/control grade=wrong initialContext=true afterTools=true stale=false tools=[]
- pi-on decision-007 decision/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on decision-003 decision/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on repo_fact-016 repo_fact/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on decision-010 decision/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on repo_fact-017 repo_fact/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on repo_fact-015 repo_fact/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on decision-005 decision/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]

## Latency (ms)

| arm | work p50 | p95 | p99 | max | >1s | >5s | probe p50 | probe p95 | errors | mismatches |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| oc-off | 123 | 172 | 196 | 1156 | 1 | 0 | 66 | 1201 | 0 | 0 |
| oc-on | 313 | 406 | 571 | 1290 | 1 | 0 | 163 | 1218 | 0 | 0 |
| pi-off | 19 | 35 | 87 | 243 | 0 | 0 | 12 | 78 | 0 | 0 |
| pi-on | 159 | 224 | 259 | 260 | 0 | 0 | 62 | 174 | 0 | 0 |

## Work-turn stalls (turns that waited on a model call)

- oc-off: 1 work turns waited; total wait 1s; max 1156ms; callers {"title":1}
- oc-on: 162 work turns waited; total wait 48s; max 1290ms; callers {"title":1,"memory_capture":172}
- pi-off: 2 work turns waited; total wait 0s; max 44ms; callers {"native_compaction":4}
- pi-on: 162 work turns waited; total wait 24s; max 260ms; callers {"memory_capture":323}

## Model calls and tokens

| arm | caller | calls | input | output | cacheRead | cacheWrite | est $ | p50 ms | retries | errors |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| oc-off | main/main | 17 | 687554 | 119 | 0 | 0 | 2.75 | 4 | 0 | 0 |
| oc-off | main/title | 2 | 1467 | 14 | 0 | 0 | 0.01 | 2 | 0 | 0 |
| oc-off | TOTAL | | | | | | 2.76 | | | |
| oc-on | closure/history_summarizer | 12 | 296771 | 23981 | 0 | 0 | 1.67 | 5 | 0 | 0 |
| oc-on | main/main | 17 | 488676 | 119 | 0 | 0 | 1.96 | 6 | 0 | 0 |
| oc-on | main/memory_capture | 191 | 594045 | 4937 | 0 | 0 | 2.47 | 3 | 0 | 0 |
| oc-on | main/title | 2 | 1467 | 14 | 0 | 0 | 0.01 | 3 | 0 | 0 |
| oc-on | TOTAL | | | | | | 6.10 | | | |
| pi-off | main/main | 17 | 181529 | 119 | 0 | 0 | 0.73 | 6 | 0 | 0 |
| pi-off | main/native_compaction | 4 | 71114 | 28 | 0 | 0 | 0.29 | 2 | 0 | 0 |
| pi-off | TOTAL | | | | | | 1.01 | | | |
| pi-on | closure/history_summarizer | 11 | 268059 | 22048 | 0 | 0 | 1.51 | 5 | 0 | 0 |
| pi-on | main/main | 17 | 405871 | 119 | 0 | 0 | 1.63 | 4 | 0 | 0 |
| pi-on | main/memory_capture | 342 | 984705 | 5994 | 0 | 0 | 4.06 | 3 | 0 | 0 |
| pi-on | TOTAL | | | | | | 7.20 | | | |

## Scripted turns (answered by the gateway, in no cost above)

| arm | calls | estimated input tokens |
| --- | --- | --- |
| oc-off | 288 | 31894825 |
| oc-on | 288 | 29092189 |
| pi-off | 288 | 28916826 |
| pi-on | 288 | 25086939 |

## Context the model saw at probe time (tokens on the first probe request)

- oc-off: p50=8644 max=86430
- oc-on: p50=13246 max=51473
- pi-off: p50=2023 max=23598
- pi-on: p50=5362 max=50907

## Resources

| arm | harness RSS max MB | harness RSS last MB | host RSS max MB | host CPU s | harness disk MB | eidnara disk MB | closures disk MB |
| --- | --- | --- | --- | --- | --- | --- | --- |
| oc-off | 1021 | 602 | 0 | 0 | 14 | 0 | 0 |
| oc-on | 1045 | 670 | 183 | 36 | 13 | 16 | 360 |
| pi-off | 192 | 130 | 0 | 0 | 1 | 0 | 0 |
| pi-on | 339 | 213 | 186 | 30 | 1 | 16 | 360 |
