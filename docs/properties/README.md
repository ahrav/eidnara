# Property catalogs

Each subdirectory holds one property catalog. Catalogs state what a subsystem
must always hold, what must eventually happen, and which rare situations a test
campaign must reach. `METHOD.md` defines the record contract. It is copied from
the host source repository at `b5273dcb2a76fb0ffe9800b7c54bbd8d1ad98825` and
kept by review; nothing checks it against the source.

## Retired performance artifacts

Benchmark runners, timing reports, and capacity research models are no longer
kept in this repository. References to those artifacts in older catalog records
are historical, not runnable checks or current performance evidence. Correctness
and resource-bound regression tests remain; their fixtures live beside the tests.

## Layout

```text
docs/properties/
  METHOD.md              record contract (copied from the source, kept by review)
  <part>/
    catalog.md           authored records, one `### <slug>` block each
    evidence/<slug>.md   per-record evidence
    relationships.md     shared-mechanism relationships (optional)
    [<area>/]            optional grouping level for the three files below
      existing-checks.md check inventory
      fault-map.md       fault-to-property map
      portfolio-evaluation.md
```

`existing-checks.md`, `fault-map.md`, and `portfolio-evaluation.md` sit at the
part root or under an optional `<area>/` level.

`catalog.md` is the authored source. `Type`, `Reachability`, `Status`,
`Exercised`, `Check` semantics, and `Confidence` use METHOD's enumerated
values. Nothing generates or validates the catalog; the wave that carries a
record reconciles it with METHOD by hand.

## Coverage authority

The on-disk `<part>/` directories are the coverage authority. A status table in
a README is advisory. A record that enters through a wave names its source in
plain words: the source repository and the commit it was read at, for example
"the shared-crate source repository at `89abb40`". Carried-forward records copy
their source status verbatim. Core records carry current discriminating
evidence.

## Parts

| Part | Source | Wave |
| --- | --- | --- |
| `shared-primitives` | the lease property catalog in the shared-crate source repository at `89abb40` plus discovery for cache stability, storage types, non-lease storage | U2 |
| `host-runtime`, `shm-transport`, `tokenizer` | the host source repository's catalogs `part-1-*`, `part-2a` through `part-2f` | U3 |
| `memory-store`, `daemon` | `part-3-store-core` (as `memory-store/`), `part-4a` through `part-4f` (as `daemon/<area>/`), and the `part-4-module` scope lens, all in the host source repository at `eb6da6109` | U4 |
| `authority-transition`, `lkg`, `retrieval`, `memory_classifier`, `embeddings`, `git-ingestion` | `part-5a-storage`, `part-5c-transform-ts`, discovery | U5 |
| `cli`, `history_summarizer-ts` | `part-5d-cli`, `part-5b-history_summarizer-ts` | U7 |
| `search-projection` | the RP2.1 specification ([#347](https://github.com/ahrav/eidnara/issues/347)) and its companion catalogs for embedding, export and recovery, and projection coverage, authored against Eidnara `913234433` | RP2.1 P1 |
| `hot-path-optimization` | the hot-path latency specification ([#350](https://github.com/ahrav/eidnara/issues/350)), whose parent supplement was published under the superseded [#351](https://github.com/ahrav/eidnara/issues/351); the parent supplement and its `latency-audit/` area are authored against Eidnara `913234433` | HP1 M0 |
| `opencode-plugin/transform-edit-responses` | the Transform Edit Responses specification ([#525](https://github.com/ahrav/eidnara/issues/525)); the client execution records TE17 to TE24, TE26, TE27, and TE30 are authored against the #533 change | TE U3 |
| `canonical-positive-claim-projection` | the RP2.4 specification ([#408](https://github.com/ahrav/eidnara/issues/408)) and the slugs its implementation tickets assign; the specification's catalog bundle is unavailable, so records are reconstructed from the specification and verified against the kernel code that implements them | RP2.4 |
| `fusion-routes` | the RP2.7 specification ([#630](https://github.com/ahrav/eidnara/issues/630)) and the slugs its local companion bundle proposed; each implementation ticket lands the records whose checks it makes executable, starting with `fusion/` identity records from [#638](https://github.com/ahrav/eidnara/issues/638) | RP2.7 U1 |
| `dense-rescore` | the RP2.6 specification ([#578](https://github.com/ahrav/eidnara/issues/578)); its companion bundle is unavailable, so each implementation ticket reconstructs the records its change makes executable, starting with the numerical records from [#609](https://github.com/ahrav/eidnara/issues/609), the candidate-pool records from [#610](https://github.com/ahrav/eidnara/issues/610), the pinned-rescore records from [#613](https://github.com/ahrav/eidnara/issues/613), and the request lifetime records from [#620](https://github.com/ahrav/eidnara/issues/620) | RP2.6 U1 to U4 |
| `selection-packing` | the RP2.8 specification ([#629](https://github.com/ahrav/eidnara/issues/629)); each implementation ticket lands the records whose checks it makes executable, starting with `identity/` from [#631](https://github.com/ahrav/eidnara/issues/631); `marker-ledger.md` tracks the precondition markers the packing campaign names | RP2.8 U1 |
| `evidence-backed-memory-review` | the evidence-backed memory review specification ([#709](https://github.com/ahrav/eidnara/issues/709)); the parent's original portfolio is unavailable, so the owner accepted the specification's supplemental slugs as replacement obligations; each residual ticket lands the records whose checks it makes executable, starting with canonical resolution from [#725](https://github.com/ahrav/eidnara/issues/725) | Review U6 |
| `window-protocol` | the window protocol specification ([#824](https://github.com/ahrav/eidnara/issues/824)) and its catalog revision 2 (comments 3 and 4); tickets #826 to #833 land the M1 code, and #833 lands the part, with code references verified against the #833 branch | M1 |
| `summary-supersession` | the summary supersession specification ([#835](https://github.com/ahrav/eidnara/issues/835)), whose 17 proposed records M3 ([#840](https://github.com/ahrav/eidnara/issues/840)) converts after M1 and M2 made them checkable | Supersession M3 |
| `fold-authority` | the fold authority specification ([#834](https://github.com/ahrav/eidnara/issues/834)) and its first comment; tickets #852 to #858 land the M1 and M2 code, and #859 lands the part and the last M2 code in three stacked slices (PR A, PR B, PR C) on `main` at `74e347d9e`, with code references verified at `0ff62b29a`, PR C's code tip, and package references at `d7b330113` | Fold authority M2 |
| `compression-fidelity` | the compression fidelity specification ([#707](https://github.com/ahrav/eidnara/issues/707)) and its 28-record catalog, authored at `99f68bd37`; U1 ([#718](https://github.com/ahrav/eidnara/issues/718)) lands the part with the corpus and re-verifies its code references, and U2 ([#719](https://github.com/ahrav/eidnara/issues/719)) re-verifies them at its branch tip | Fidelity U1 |
| `lexical-retrieval` | the RP2.3 specification ([#348](https://github.com/ahrav/eidnara/issues/348)); its property bundle is unavailable, so the lexical retrieval ticket ([#391](https://github.com/ahrav/eidnara/issues/391)) reconstructs the records its acceptance criteria name, with code references verified against the #391 branch | RP2.3 |
| `credential-refresh` | the AWS credential refresh specification ([#860](https://github.com/ahrav/eidnara/issues/860)) at its approved staging revision; M4 ([#872](https://github.com/ahrav/eidnara/issues/872)) lands the N2, N8, N9, N10, and N13 records its qualification relies on, with code references verified against the #872 branch | M4 |
| `daemon/interpretation-layer` | the generalize-source-context specification ([#1105](https://github.com/ahrav/eidnara/issues/1105)), Part A (existing behavior) and Part B S2 (vocabulary module and gate), authored at `a0e3f2993`; U5 ([#1110](https://github.com/ahrav/eidnara/issues/1110)) lands the part after U4 ([#1107](https://github.com/ahrav/eidnara/issues/1107)), with code references verified at `41d889ea4` and re-checked at `aff5a00e6` | Source context U5 |
| `cited-capture-anchors` | the evidence-cited memory capture specification ([#1130](https://github.com/ahrav/eidnara/issues/1130)); its bundle is unavailable, so U1 ([#1133](https://github.com/ahrav/eidnara/issues/1133)) reconstructs the 14 existing-behavior records and the 14 proposed obligations from the specification body, with code references verified against the #1133 branch; each later ticket, starting with U2 ([#1134](https://github.com/ahrav/eidnara/issues/1134)), U3 ([#1135](https://github.com/ahrav/eidnara/issues/1135)), and U4 ([#1136](https://github.com/ahrav/eidnara/issues/1136)), converts the records its change makes checkable and re-verifies every reference at its branch | Cited capture U1 to U4 |
| `contradiction-report` | the consumer-filed contradiction report specification ([#1159](https://github.com/ahrav/eidnara/issues/1159)) and its `disposition-path/` and `dispute-evidence/` catalogs, authored at `3a3b916b7`; PR A ([#1160](https://github.com/ahrav/eidnara/issues/1160)) lands the part and promotes the nine records its tests make checkable, with code references re-verified at the PR A branch tip (base `6159fd224`, code commit `6c4d445e3`) | Contradiction report PR A |
| `contradiction-candidates` | the write-time contradiction candidates specification ([#1163](https://github.com/ahrav/eidnara/issues/1163)) and its `dependencies/` and `proposed/` catalogs, authored at `3a3b916b7`; the scorer ticket ([#1164](https://github.com/ahrav/eidnara/issues/1164)) lands the part and converts the three scorer records its tests make checkable, with code references re-verified at the #1164 branch tip (base `979fb814e`, scorer commits `05acd0107` and `446c7363f`); #1165 to #1168 convert the rest | Contradiction candidates PR A |
| `attestation-verifier` | the deterministic attestation verifier specification ([#1169](https://github.com/ahrav/eidnara/issues/1169)) and its Property Catalog, authored at `3a3b916b7`; its bundle is unavailable, so U1 ([#1170](https://github.com/ahrav/eidnara/issues/1170)) reconstructs the 23 existing-behavior records and the 18 proposed obligations from the specification body, converts the two verdict-core records its tests make checkable, and re-verifies every reference at the #1170 branch (base `84743e366`); #1171 to #1174 convert the rest | Attestation verifier U1 |
| `kernel-egress` | proof obligation O9 as ruled for [#2163](https://github.com/ahrav/eidnara/issues/2163) under [#1324](https://github.com/ahrav/eidnara/issues/1324): whose references to the same bytes govern them, with code references verified at the #2163 branch | Isolation MI9 |

Part directories do not exist before their assigned waves.
