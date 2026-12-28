# A/B report: /data/tsw/tmp/h191.jzgDE8/ab/xs1

Model: amazon-bedrock/global.anthropic.claude-opus-5-6. est $ takes the list price of Claude Opus 5.6 and 5.5 through the global profile, with every cache write at the five-minute rate.

## Accuracy by fact kind (correct/total; s=stale a=abstained w=wrong f=failed)

| kind/scope | oc-off | oc-on | pi-off | pi-on |
| --- | --- | --- | --- | --- |
| abstain/cross_session | 0/3 (s0 a0 w3 f0) | 0/3 (s0 a0 w3 f0) | 0/3 (s0 a0 w3 f0) | 0/3 (s0 a0 w3 f0) |
| constraint/cross_session | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) |
| decision/cross_session | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) |
| multi_hop/cross_session | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) |
| rationale/cross_session | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) |
| recent_control/control | 0/2 (s0 a0 w2 f0) | 0/2 (s0 a0 w2 f0) | 0/2 (s0 a0 w2 f0) | 0/2 (s0 a0 w2 f0) |
| repo_fact/cross_session | 0/3 (s0 a0 w3 f0) | 0/3 (s0 a0 w3 f0) | 0/3 (s0 a0 w3 f0) | 0/3 (s0 a0 w3 f0) |
| tool_detail/cross_session | 0/3 (s0 a0 w3 f0) | 0/3 (s0 a0 w3 f0) | 0/3 (s0 a0 w3 f0) | 0/3 (s0 a0 w3 f0) |
| update/cross_session | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) | 0/1 (s0 a0 w1 f0) |
| ALL | 0/16 (s0 a0 w16 f0) | 0/16 (s0 a0 w16 f0) | 0/16 (s0 a0 w16 f0) | 0/16 (s0 a0 w16 f0) |

## Paired on/off (same probe, same world)

- oc-on vs oc-off: both=0 on-only=0 off-only=0 neither=16; exact McNemar p=1.0000
- pi-on vs pi-off: both=0 on-only=0 off-only=0 neither=16; exact McNemar p=1.0000

## Delivery diagnosis for eidnara-on misses

- oc-on recent_control-005 recent_control/control grade=wrong initialContext=true afterTools=true stale=false tools=[]
- oc-on recent_control-010 recent_control/control grade=wrong initialContext=true afterTools=true stale=false tools=[]
- oc-on multi_hop-009 multi_hop/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- oc-on update-004 update/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- oc-on tool_detail-008 tool_detail/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- oc-on repo_fact-015 repo_fact/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- oc-on repo_fact-014 repo_fact/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- oc-on constraint-006 constraint/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- oc-on repo_fact-016 repo_fact/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- oc-on tool_detail-002 tool_detail/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- oc-on decision-003 decision/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- oc-on rationale-001 rationale/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- oc-on tool_detail-007 tool_detail/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on recent_control-005 recent_control/control grade=wrong initialContext=true afterTools=true stale=false tools=[]
- pi-on recent_control-010 recent_control/control grade=wrong initialContext=true afterTools=true stale=false tools=[]
- pi-on multi_hop-009 multi_hop/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on update-004 update/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on tool_detail-008 tool_detail/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on repo_fact-015 repo_fact/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on repo_fact-014 repo_fact/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on constraint-006 constraint/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on repo_fact-016 repo_fact/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on tool_detail-002 tool_detail/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on decision-003 decision/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on rationale-001 rationale/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]
- pi-on tool_detail-007 tool_detail/cross_session grade=wrong initialContext=false afterTools=false stale=false tools=[]

## Latency (ms)

| arm | work p50 | p95 | p99 | max | >1s | >5s | probe p50 | probe p95 | errors | mismatches |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| oc-off | 99 | 147 | 1414 | 1414 | 2 | 0 | 60 | 1159 | 0 | 0 |
| oc-on | 212 | 510 | 1368 | 1368 | 2 | 0 | 91 | 1258 | 0 | 0 |
| pi-off | 11 | 83 | 123 | 123 | 0 | 0 | 10 | 73 | 0 | 0 |
| pi-on | 98 | 212 | 362 | 362 | 0 | 0 | 57 | 168 | 0 | 0 |

## Work-turn stalls (turns that waited on a model call)

- oc-off: 2 work turns waited; total wait 3s; max 1414ms; callers {"title":2}
- oc-on: 43 work turns waited; total wait 11s; max 1368ms; callers {"title":2,"memory_capture":50}
- pi-off: 0 work turns waited; total wait 0s; max 0ms; callers {}
- pi-on: 44 work turns waited; total wait 4s; max 362ms; callers {"memory_capture":84}

## Model calls and tokens

| arm | caller | calls | input | output | cacheRead | cacheWrite | est $ | p50 ms | retries | errors |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| oc-off | main/main | 16 | 186550 | 112 | 0 | 0 | 0.75 | 5 | 0 | 0 |
| oc-off | main/title | 3 | 2117 | 21 | 0 | 0 | 0.01 | 3 | 0 | 0 |
| oc-off | TOTAL | | | | | | 0.76 | | | |
| oc-on | main/main | 16 | 260276 | 112 | 0 | 0 | 1.04 | 5 | 0 | 0 |
| oc-on | main/memory_capture | 69 | 213438 | 1723 | 0 | 0 | 0.89 | 3 | 0 | 0 |
| oc-on | main/title | 3 | 2117 | 21 | 0 | 0 | 0.01 | 3 | 0 | 0 |
| oc-on | TOTAL | | | | | | 1.94 | | | |
| pi-off | main/main | 16 | 78103 | 112 | 0 | 0 | 0.31 | 3 | 0 | 0 |
| pi-off | TOTAL | | | | | | 0.31 | | | |
| pi-on | main/main | 16 | 131164 | 112 | 0 | 0 | 0.53 | 4 | 0 | 0 |
| pi-on | main/memory_capture | 104 | 299413 | 1968 | 0 | 0 | 1.24 | 3 | 0 | 0 |
| pi-on | TOTAL | | | | | | 1.76 | | | |

## Scripted turns (answered by the gateway, in no cost above)

| arm | calls | estimated input tokens |
| --- | --- | --- |
| oc-off | 78 | 2587369 |
| oc-on | 78 | 3188544 |
| pi-off | 78 | 1650058 |
| pi-on | 78 | 2057265 |

## Context the model saw at probe time (tokens on the first probe request)

- oc-off: p50=8603 max=34017
- oc-on: p50=13201 max=38695
- pi-off: p50=1979 max=26052
- pi-on: p50=5316 max=29472

## Resources

| arm | harness RSS max MB | harness RSS last MB | host RSS max MB | host CPU s | harness disk MB | eidnara disk MB | closures disk MB |
| --- | --- | --- | --- | --- | --- | --- | --- |
| oc-off | 746 | 607 | 0 | 0 | 7 | 0 | 0 |
| oc-on | 890 | 686 | 134 | 5 | 7 | 12 | 360 |
| pi-off | 148 | 133 | 0 | 0 | 0 | 0 | 0 |
| pi-on | 228 | 216 | 142 | 5 | 0 | 12 | 360 |
