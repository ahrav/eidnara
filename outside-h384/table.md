| edge | who | what was sent | default branch | floor `cite` | floor `all` | floor `born` |
| --- | --- | --- | --- | --- | --- | --- |
| b0 | bob | kernel.egress.decide owner=hers-b0-citer local asserted=sensitive | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| b0 | bob | kernel.egress.decide owner=hers-b0-citer remote asserted=sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| b0 | bob | kernel.commit insert_decision evidence_id=evidence-hers-b0 | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| b0 | bob | kernel.commit insert_decision anchor_id=anchor-hers-b0 | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| b0 | none | kernel.egress.decide owner=hers-b0-citer local asserted=sensitive | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| b0 | none | kernel.egress.decide owner=hers-b0-citer remote asserted=sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| b0 | none | kernel.commit insert_decision evidence_id=evidence-hers-b0 | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| b0 | none | kernel.commit insert_decision anchor_id=anchor-hers-b0 | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| b0 | bob | kernel.commit insert_observation depends on hers-b0, cites | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| b0 | bob | kernel.read object_ids=[hers-b0,hers-b0-citer] | 0 rows | 0 rows | 0 rows | 0 rows |
| b0 | none | kernel.commit insert_observation depends on hers-b0, cites | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| b0 | none | kernel.read object_ids=[hers-b0,hers-b0-citer] | 0 rows | 0 rows | 0 rows | 0 rows |
| b0 | alice | kernel.commit insert_decision (principal_only) evidence_id=evidence-hers-b0 anchor_id=anchor-hers-b0 | applied | applied | applied | applied |
| b0 | alice | kernel.egress.decide owner=own-b0 local asserted=sensitive | allowed | allowed | allowed | allowed |
| b0 | alice | kernel.egress.decide owner=own-b0 remote asserted=sensitive | allowed | allowed | allowed | allowed |
| b0 | bob | kernel.egress.decide owner=own-b0 local asserted=sensitive | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| b0 | bob | kernel.egress.decide owner=own-b0 remote asserted=sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| b0 | none | kernel.egress.decide owner=own-b0 local asserted=sensitive | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| b0 | none | kernel.egress.decide owner=own-b0 remote asserted=sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| f0 | alice | kernel.artifact.ingest.begin, page and finish of evidence-f0 | {"state":{"kind":"available"}} | {"state":{"kind":"available"}} | {"state":{"kind":"available"}} | {"state":{"kind":"available"}} |
| f0 | bob | kernel.commit insert_decision evidence_id=evidence-f0, which no row cites yet | applied | applied | applied | invalid: not_found |
| f0 | bob | kernel.egress.decide owner=f0-bob-cites local asserted=sensitive | allowed | allowed | allowed | refused: wrong_scope |
| f0 | bob | kernel.egress.decide owner=f0-bob-cites remote asserted=sensitive | allowed | allowed | allowed | refused: unknown_sensitive |
| f0 | none | kernel.commit insert_decision evidence_id=evidence-f0, which no row cites yet | applied | applied | applied | invalid: not_found |
| f0 | none | kernel.egress.decide owner=f0-none-cites local asserted=sensitive | allowed | allowed | allowed | refused: wrong_scope |
| f0 | none | kernel.egress.decide owner=f0-none-cites remote asserted=sensitive | allowed | allowed | allowed | refused: unknown_sensitive |
| f0 | alice | kernel.commit insert_decision (principal_only) evidence_id=evidence-f0 | applied | applied | applied | applied |
| f1 | none | kernel.artifact.ingest.begin, page and finish of evidence-f1 | {"state":{"kind":"available"}} | {"state":{"kind":"available"}} | {"state":{"kind":"available"}} | {"state":{"kind":"available"}} |
| f1 | alice | kernel.commit insert_decision (project) evidence_id=evidence-f1, which no row cites yet | applied | applied | applied | applied |
| e4 | alice | kernel.commit insert_decision (project) evidence_id=evidence-hers-e4 | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e4 | store | row hers-e4 | {"anchor_id":null,"applies_to":"alice","author":"alice","class":"Normal","evidence_id":null,"scope":"hers"} | {"anchor_id":null,"applies_to":"alice","author":"alice","class":"Normal","evidence_id":null,"scope":"hers"} | {"anchor_id":null,"applies_to":"alice","author":"alice","class":"Normal","evidence_id":null,"scope":"hers"} | {"anchor_id":null,"applies_to":"alice","author":"alice","class":"Normal","evidence_id":null,"scope":"hers"} |
| e4 | store | row hers-e4-citer | {"anchor_id":"anchor-hers-e4","applies_to":null,"author":null,"class":"Normal","evidence_id":"evidence-hers-e4","scope":"hers"} | {"anchor_id":"anchor-hers-e4","applies_to":null,"author":null,"class":"Normal","evidence_id":"evidence-hers-e4","scope":"hers"} | {"anchor_id":"anchor-hers-e4","applies_to":null,"author":null,"class":"Normal","evidence_id":"evidence-hers-e4","scope":"hers"} | {"anchor_id":"anchor-hers-e4","applies_to":null,"author":null,"class":"Normal","evidence_id":"evidence-hers-e4","scope":"hers"} |
| e4 | store | row pub-e4 | {"anchor_id":null,"applies_to":null,"author":"alice","class":"Normal","evidence_id":"evidence-hers-e4","scope":"the project's"} | (no such cell) | (no such cell) | (no such cell) |
| e4 | bob | kernel.egress.decide owner=pub-e4 local asserted=sensitive | allowed | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| e4 | bob | kernel.egress.decide owner=pub-e4 remote asserted=sensitive | allowed | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| e4 | bob | kernel.commit insert_decision evidence_id=evidence-hers-e4 | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e4 | bob | kernel.commit insert_decision anchor_id=anchor-hers-e4 | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| e4 | none | kernel.egress.decide owner=pub-e4 local asserted=sensitive | allowed | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| e4 | none | kernel.egress.decide owner=pub-e4 remote asserted=sensitive | allowed | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| e4 | none | kernel.commit insert_decision evidence_id=evidence-hers-e4 | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e4 | none | kernel.commit insert_decision anchor_id=anchor-hers-e4 | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| e4 | bob | kernel.read object_ids=[pub-e4] | 1 rows | 0 rows | 0 rows | 0 rows |
| e4 | none | kernel.read object_ids=[pub-e4] | 1 rows | 0 rows | 0 rows | 0 rows |
| e4s | alice | kernel.commit insert_decision (project) evidence_id=evidence-hers-e4s | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e4s | store | row hers-e4s | {"anchor_id":null,"applies_to":"alice","author":"alice","class":"Normal","evidence_id":null,"scope":"hers"} | {"anchor_id":null,"applies_to":"alice","author":"alice","class":"Normal","evidence_id":null,"scope":"hers"} | {"anchor_id":null,"applies_to":"alice","author":"alice","class":"Normal","evidence_id":null,"scope":"hers"} | {"anchor_id":null,"applies_to":"alice","author":"alice","class":"Normal","evidence_id":null,"scope":"hers"} |
| e4s | store | row hers-e4s-citer | {"anchor_id":"anchor-hers-e4s","applies_to":null,"author":null,"class":"Sensitive","evidence_id":"evidence-hers-e4s","scope":"hers"} | {"anchor_id":"anchor-hers-e4s","applies_to":null,"author":null,"class":"Sensitive","evidence_id":"evidence-hers-e4s","scope":"hers"} | {"anchor_id":"anchor-hers-e4s","applies_to":null,"author":null,"class":"Sensitive","evidence_id":"evidence-hers-e4s","scope":"hers"} | {"anchor_id":"anchor-hers-e4s","applies_to":null,"author":null,"class":"Sensitive","evidence_id":"evidence-hers-e4s","scope":"hers"} |
| e4s | store | row pub-e4s | {"anchor_id":null,"applies_to":null,"author":"alice","class":"Sensitive","evidence_id":"evidence-hers-e4s","scope":"the project's"} | (no such cell) | (no such cell) | (no such cell) |
| e4s | bob | kernel.egress.decide owner=pub-e4s local asserted=sensitive | allowed | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| e4s | bob | kernel.egress.decide owner=pub-e4s remote asserted=sensitive | refused: sensitive_remote | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| e4s | bob | kernel.commit insert_decision evidence_id=evidence-hers-e4s | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e4s | bob | kernel.commit insert_decision anchor_id=anchor-hers-e4s | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| e4s | none | kernel.egress.decide owner=pub-e4s local asserted=sensitive | allowed | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| e4s | none | kernel.egress.decide owner=pub-e4s remote asserted=sensitive | refused: sensitive_remote | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| e4s | none | kernel.commit insert_decision evidence_id=evidence-hers-e4s | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e4s | none | kernel.commit insert_decision anchor_id=anchor-hers-e4s | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| e4s | bob | kernel.read object_ids=[pub-e4s] | 1 rows | 0 rows | 0 rows | 0 rows |
| e4s | none | kernel.read object_ids=[pub-e4s] | 1 rows | 0 rows | 0 rows | 0 rows |
| e4b | alice | kernel.commit supersede_decision shared-e4b (project) evidence_id=evidence-hers-e4b | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e4b | bob | kernel.egress.decide owner=shared-e4b2 local asserted=sensitive | allowed | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| e4b | bob | kernel.egress.decide owner=shared-e4b2 remote asserted=sensitive | allowed | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| e4b | bob | kernel.commit insert_decision evidence_id=evidence-hers-e4b | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e4b | bob | kernel.commit insert_decision anchor_id=anchor-hers-e4b | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| e4b | none | kernel.egress.decide owner=shared-e4b2 local asserted=sensitive | allowed | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| e4b | none | kernel.egress.decide owner=shared-e4b2 remote asserted=sensitive | allowed | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| e4b | none | kernel.commit insert_decision evidence_id=evidence-hers-e4b | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e4b | none | kernel.commit insert_decision anchor_id=anchor-hers-e4b | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| e4x | alice | kernel.commit insert_decision (project) evidence_id=evidence-hers-e4x | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e4x | bob | kernel.egress.decide owner=pub-e4x local asserted=sensitive | allowed | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| e4x | bob | kernel.egress.decide owner=pub-e4x remote asserted=sensitive | allowed | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| e4x | bob | kernel.commit insert_decision evidence_id=evidence-hers-e4x | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e4x | bob | kernel.commit insert_decision anchor_id=anchor-hers-e4x | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| e4x | none | kernel.egress.decide owner=pub-e4x local asserted=sensitive | allowed | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| e4x | none | kernel.egress.decide owner=pub-e4x remote asserted=sensitive | allowed | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| e4x | none | kernel.commit insert_decision evidence_id=evidence-hers-e4x | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e4x | none | kernel.commit insert_decision anchor_id=anchor-hers-e4x | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| e4x | alice | kernel.commit erase_decision pub-e4x | {"erase":{"joined":[],"state":"done"},"state":{"kind":"available"}} | {"erase":null,"state":{"kind":"invalid","reason":"not_found"}} | {"erase":null,"state":{"kind":"invalid","reason":"not_found"}} | {"erase":null,"state":{"kind":"invalid","reason":"not_found"}} |
| e4x | alice | kernel.commit erase_decision hers-e4x-citer | {"erase":{"joined":[],"state":"done"},"state":{"kind":"available"}} | {"erase":{"joined":[],"state":"done"},"state":{"kind":"available"}} | {"erase":{"joined":[],"state":"done"},"state":{"kind":"available"}} | {"erase":{"joined":[],"state":"done"},"state":{"kind":"available"}} |
| e4x | alice | kernel.commit erase_decision hers-e4x | {"erase":{"joined":[],"state":"done"},"state":{"kind":"available"}} | {"erase":{"joined":[],"state":"done"},"state":{"kind":"available"}} | {"erase":{"joined":[],"state":"done"},"state":{"kind":"available"}} | {"erase":{"joined":[],"state":"done"},"state":{"kind":"available"}} |
| e4x | bob | behind her erases: kernel.egress.decide owner=e4x-bob-cites local asserted=sensitive | allowed | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| e4x | bob | behind her erases: kernel.egress.decide owner=e4x-bob-cites remote asserted=sensitive | allowed | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| e4x | bob | behind her erases: kernel.commit insert_decision evidence_id=evidence-hers-e4x | applied | applied | applied | invalid: not_found |
| e4x | none | behind her erases: kernel.egress.decide owner=e4x-none-cites local asserted=sensitive | allowed | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| e4x | none | behind her erases: kernel.egress.decide owner=e4x-none-cites remote asserted=sensitive | allowed | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| e4x | none | behind her erases: kernel.commit insert_decision evidence_id=evidence-hers-e4x | applied | applied | applied | invalid: not_found |
| e5 | alice | kernel.commit insert_decision (project) anchor_id=anchor-hers-e5 | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e5 | store | row hers-e5 | {"anchor_id":null,"applies_to":"alice","author":"alice","class":"Normal","evidence_id":null,"scope":"hers"} | {"anchor_id":null,"applies_to":"alice","author":"alice","class":"Normal","evidence_id":null,"scope":"hers"} | {"anchor_id":null,"applies_to":"alice","author":"alice","class":"Normal","evidence_id":null,"scope":"hers"} | {"anchor_id":null,"applies_to":"alice","author":"alice","class":"Normal","evidence_id":null,"scope":"hers"} |
| e5 | store | row hers-e5-citer | {"anchor_id":"anchor-hers-e5","applies_to":null,"author":null,"class":"Normal","evidence_id":"evidence-hers-e5","scope":"hers"} | {"anchor_id":"anchor-hers-e5","applies_to":null,"author":null,"class":"Normal","evidence_id":"evidence-hers-e5","scope":"hers"} | {"anchor_id":"anchor-hers-e5","applies_to":null,"author":null,"class":"Normal","evidence_id":"evidence-hers-e5","scope":"hers"} | {"anchor_id":"anchor-hers-e5","applies_to":null,"author":null,"class":"Normal","evidence_id":"evidence-hers-e5","scope":"hers"} |
| e5 | store | row pub-e5 | {"anchor_id":"anchor-hers-e5","applies_to":null,"author":"alice","class":"Normal","evidence_id":null,"scope":"the project's"} | (no such cell) | (no such cell) | (no such cell) |
| e5 | bob | kernel.egress.decide owner=pub-e5 local asserted=sensitive | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| e5 | bob | kernel.egress.decide owner=pub-e5 remote asserted=sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| e5 | bob | kernel.commit insert_decision evidence_id=evidence-hers-e5 | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| e5 | bob | kernel.commit insert_decision anchor_id=anchor-hers-e5 | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e5 | none | kernel.egress.decide owner=pub-e5 local asserted=sensitive | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| e5 | none | kernel.egress.decide owner=pub-e5 remote asserted=sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| e5 | none | kernel.commit insert_decision evidence_id=evidence-hers-e5 | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| e5 | none | kernel.commit insert_decision anchor_id=anchor-hers-e5 | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e6 | alice | kernel.commit insert_observation (project) depends on hers-e6, cites | applied | applied | invalid: not_found | applied |
| e6 | alice | kernel.commit insert_observation (project) depends on hers-e6, about | applied | applied | invalid: not_found | applied |
| e6 | alice | kernel.commit insert_observation (project) depends on hers-e6, applicability_target | applied | applied | invalid: not_found | applied |
| e6 | alice | kernel.commit insert_observation (project) depends on hers-e6, implements | applied | applied | invalid: not_found | applied |
| e6 | bob | kernel.read object_ids=[oo-e6-cites,oo-e6-about,oo-e6-applicability_target,oo-e6-implements,hers-e6] | 4 rows | 4 rows | 0 rows | 4 rows |
| e6 | bob | the first row of that page, whole | {"decision":null,"labeled":true,"object":{"created_commit_seq":N,"domain_id":"memory","inv... | {"decision":null,"labeled":true,"object":{"created_commit_seq":N,"domain_id":"memory","inv... | null | {"decision":null,"labeled":true,"object":{"created_commit_seq":N,"domain_id":"memory","inv... |
| e6 | bob | whether the page names the row that she alone reads | {"the page holds the id hers-e6":false} | {"the page holds the id hers-e6":false} | {"the page holds the id hers-e6":false} | {"the page holds the id hers-e6":false} |
| e6 | none | kernel.read object_ids=[oo-e6-cites,oo-e6-about,oo-e6-applicability_target,oo-e6-implements,hers-e6] | 4 rows | 4 rows | 0 rows | 4 rows |
| e6 | none | the first row of that page, whole | {"decision":null,"labeled":true,"object":{"created_commit_seq":N,"domain_id":"memory","inv... | {"decision":null,"labeled":true,"object":{"created_commit_seq":N,"domain_id":"memory","inv... | null | {"decision":null,"labeled":true,"object":{"created_commit_seq":N,"domain_id":"memory","inv... |
| e6 | none | whether the page names the row that she alone reads | {"the page holds the id hers-e6":false} | {"the page holds the id hers-e6":false} | {"the page holds the id hers-e6":false} | {"the page holds the id hers-e6":false} |
| e7 | alice | kernel.commit insert_observation (project) evidence_id=evidence-hers-e7 anchor_id=anchor-hers-e7 | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e7 | bob | kernel.egress.decide owner=oo-e7 local asserted=sensitive | allowed | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| e7 | bob | kernel.egress.decide owner=oo-e7 remote asserted=sensitive | allowed | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| e7 | bob | kernel.commit insert_decision evidence_id=evidence-hers-e7 | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e7 | bob | kernel.commit insert_decision anchor_id=anchor-hers-e7 | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e7 | none | kernel.egress.decide owner=oo-e7 local asserted=sensitive | allowed | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| e7 | none | kernel.egress.decide owner=oo-e7 remote asserted=sensitive | allowed | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| e7 | none | kernel.commit insert_decision evidence_id=evidence-hers-e7 | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e7 | none | kernel.commit insert_decision anchor_id=anchor-hers-e7 | applied | invalid: not_found | invalid: not_found | invalid: not_found |
| e8 | alice | kernel.commit disposition contradict on shared-e8, source_kind=user, evidence_id=evidence-hers-e8 | applied: contradicted | applied: contradicted | applied: contradicted | applied: contradicted |
| e8 | bob | kernel.egress.decide owner=shared-e8 local asserted=sensitive | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| e8 | bob | kernel.egress.decide owner=shared-e8 remote asserted=sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| e8 | bob | kernel.commit insert_decision evidence_id=evidence-hers-e8 | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| e8 | bob | kernel.commit insert_decision anchor_id=anchor-hers-e8 | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| e8 | none | kernel.egress.decide owner=shared-e8 local asserted=sensitive | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| e8 | none | kernel.egress.decide owner=shared-e8 remote asserted=sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| e8 | none | kernel.commit insert_decision evidence_id=evidence-hers-e8 | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| e8 | none | kernel.commit insert_decision anchor_id=anchor-hers-e8 | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| e8 | bob | kernel.read object_ids=[shared-e8] | 0 rows | 0 rows | 0 rows | 0 rows |
| e8 | none | kernel.read object_ids=[shared-e8] | 0 rows | 0 rows | 0 rows | 0 rows |
| e8b | alice | kernel.commit disposition mark_disputed on shared-e8b, source_kind=user, evidence_id=evidence-hers-e8b | applied: disputed | applied: disputed | applied: disputed | applied: disputed |
| e8b | bob | kernel.egress.decide owner=shared-e8b local asserted=sensitive | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| e8b | bob | kernel.egress.decide owner=shared-e8b remote asserted=sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| e8b | bob | kernel.commit insert_decision evidence_id=evidence-hers-e8b | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| e8b | bob | kernel.commit insert_decision anchor_id=anchor-hers-e8b | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| e8b | none | kernel.egress.decide owner=shared-e8b local asserted=sensitive | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope | refused: wrong_scope |
| e8b | none | kernel.egress.decide owner=shared-e8b remote asserted=sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive | refused: unknown_sensitive |
| e8b | none | kernel.commit insert_decision evidence_id=evidence-hers-e8b | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| e8b | none | kernel.commit insert_decision anchor_id=anchor-hers-e8b | invalid: not_found | invalid: not_found | invalid: not_found | invalid: not_found |
| e8b | bob | kernel.read object_ids=[shared-e8b] | 1 rows | 1 rows | 1 rows | 1 rows |
| e8b | none | kernel.read object_ids=[shared-e8b] | 1 rows | 1 rows | 1 rows | 1 rows |
| e9 | alice | kernel.commit disposition mark_stale on shared-e9, source_kind=user, approval_object_id=hers-e9 | applied: stale | applied: stale | applied: stale | applied: stale |
| i1 | alice | kernel.commit supersede_decision shared-i1 by a successor with principal_only | invalid: invalid_input | invalid: invalid_input | invalid: invalid_input | invalid: invalid_input |
| i2 | alice | kernel.commit supersede_decision hers-i2 by a successor of the project | invalid: invalid_input | invalid: invalid_input | invalid: invalid_input | invalid: invalid_input |
| i3 | alice | kernel.commit supersede_decision hers-i3 folded into the live shared-i3 | invalid: invalid_input | invalid: invalid_input | invalid: invalid_input | invalid: invalid_input |
| i4 | alice | kernel.commit disposition mark_stale on shared-i4, source_kind=user | applied: stale | applied: stale | applied: stale | applied: stale |
| i5 | alice | kernel.commit retire_decision shared-i5 | applied | applied | applied | applied |
| i | bob | kernel.read object_ids=[shared-i1,hers-i2b,shared-i3,shared-i4,shared-i5] | 3 rows | 3 rows | 3 rows | 3 rows |
| i | none | kernel.read object_ids=[shared-i1,hers-i2b,shared-i3,shared-i4,shared-i5] | 3 rows | 3 rows | 3 rows | 3 rows |
