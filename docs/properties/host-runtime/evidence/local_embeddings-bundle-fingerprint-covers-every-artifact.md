# local_embeddings-bundle-fingerprint-covers-every-artifact

## Discovery trigger

The fingerprint pre-image's first line was renamed at U3 to
`eidnara-synapse-fingerprint-v1`, which the current tree spells
`eidnara-local-embeddings-fingerprint-v1`, so the committed tiny fixture's manifest
fingerprint was regenerated once. The fingerprint is the lane identity under
which embeddings are served and stored, so it must change whenever any input
that can change a served vector changes. The threat is an artifact that is
verified by its own SHA-256 at load but omitted from the fingerprint
pre-image: a swapped artifact would then serve different vectors under an
unchanged identity. The audit traced the pre-image line by line against its
Python mirror, traced load-time verification of each artifact, and checked
what the fixture tests actually assert.

## Evidence trail

All references are at `572315a`, except in entries labelled "Current note
(after `572315a`)", which cite the current tree. At `572315a`,
`crates/host-runtime/src/local_embeddings/` was
`crates/host-runtime/src/synapse/`, `tests/local_embeddings_bundle.rs` was
`tests/synapse_bundle.rs`, and the fixture directory was `synapse-tiny`.

Pre-image. `canonical_fingerprint` (`local_embeddings/bundle.rs:566-614`) starts the
pre-image with `eidnara-synapse-fingerprint-v1` (`:577`) and appends
newline-separated `key=value` lines (`:578-583`): `model_file` sha256
(`:584`), one `external_initializer` line per initializer as
`{name_len}:{name}:{sha256}` (`:585-594`), the four tokenizer artifact
hashes `tokenizer`, `config`, `special_tokens_map`, `tokenizer_config`
(`:595-604`), then `pooling`, `quantization`, `output`, `max_tokens`,
`dims`, `table_epoch` (`:605-611`), and `corpus` sha256 (`:612`), and hashes
with SHA-256 (`:613`). The output selector is rendered as `name:`, `index:`,
`only_one`, or `unselected` (`:567-576`). The doc comment at `:563` states
that `model`, `provenance`, and `recommended_batch` are excluded because
they cannot change a served vector. Length-prefixing initializer names
(`:565`) stops a filename containing `:` from forging a field.

Python mirror. At `572315a`, `tests/fixtures/generate-synapse-tiny.py` defined
`canonical_fingerprint` at lines 115-157 of that revision with the same lines
in the same order, and its docstring at lines 118-125 named the crate's function
as the source of truth. The generator wrote the result into the manifest at
lines 235-244.

Current note (after `572315a`). `tests/local_embeddings_fixture.rs` replaces
the Python generator. Its `canonical_fingerprint`
(`crates/host-runtime/tests/local_embeddings_fixture.rs:586-631`) builds the
pre-image for a manifest that selects its output by name and panics on any
other selector; reading it beside the crate's function
(`crates/host-runtime/src/local_embeddings/bundle.rs:682-730`) finds the same
lines in the same order for that selector.
`the_committed_local_embeddings_tiny_bundle_is_the_generated_bundle`
(`crates/host-runtime/tests/local_embeddings_fixture.rs:189-196`) regenerates
every fixture artifact, the manifest and its fingerprint included, and compares
the bytes with the committed files; it does not call the crate. The committed
manifest selects its output by name and lists one initializer with an ASCII
name, so this comparison and the bundle load together confirm agreement on that
one manifest. Both run whenever CI runs the Rust test jobs: every push to
`main`, merge-group, scheduled, or dispatched run, and a pull request whose
changed paths match the `test` or `rust` filter, which every path under
`crates/**` does.

Fixture. At `572315a` the tiny fixture's `manifest.json` carried `fingerprint`
`2bba4ff1399076304377c063fbccac0709daf89d183ab90e712a36c06ae42b5f`, under the
`eidnara-synapse-fingerprint-v1` prefix, and listed seven artifacts:
`model.onnx`, `embedding.bin`, the four tokenizer files, and `corpus.json`. The
audit reproduced that fingerprint in Python from the manifest's fields following
the Rust layout, and confirmed each of the seven files' SHA-256 matches its
manifest entry. Current note (after `572315a`):
`crates/host-runtime/tests/fixtures/local_embeddings-tiny/manifest.json:13`
carries `3e126b1b83f890470fd871a3b65a9d6cc7ad4924b986e703b3f30795f0da9afc`
under the `eidnara-local-embeddings-fingerprint-v1` prefix, and the Python
reproduction was not repeated for that value.

Load-time verification. `load_bundle` (`:175-281`) optionally checks the
manifest bytes against a generation-committed digest (`:188-194`), rejects
duplicate artifact names and unlisted directory entries (`:203-214`), reads
every artifact through `read_verified_open` (`:683-697`), which returns
`artifact hash mismatch: {name}` when the bytes' SHA-256 differs from the
manifest entry (`:693-695`), and only after all artifact and field checks
compares `manifest.fingerprint` to `canonical_fingerprint` (`:262-268`). The
fingerprint string's shape is validated at `:297`. The production caller is
`LocalEmbeddingsComponent::activate` at `local_embeddings/mod.rs:1025-1029`, with the
generation's committed digest passed as `bundle_manifest_sha256`.

Existing checks, verified, in `tests/local_embeddings_bundle.rs`, a default-harness
binary CI runs via `cargo test --workspace --all-targets`
(`.github/workflows/ci.yml:118`):

- `the_committed_fixture_carries_its_canonical_fingerprint` (`:375-389`)
  loads the fixture with `load_bundle` and asserts
  `bundle.manifest.fingerprint == canonical_fingerprint(&bundle.manifest)`
  (`:384-388`). Because `load_bundle` already enforces that equality at
  `:262-268`, a successful load implies the assertion, and a stale
  fingerprint fails at the load before the assertion's fixture-specific
  message can print. It does not compare the hex literal. Current note (after
  `572315a`): the test prints the regeneration hint on the load failure
  (`crates/host-runtime/tests/local_embeddings_bundle.rs:416-417`) and pins the
  literal (`crates/host-runtime/tests/local_embeddings_bundle.rs:427-431`).
- `a_bundle_manifest_outside_the_committed_digest_does_not_load`
  (`:395-417`) loads with the fixture manifest's own digest (`:401`) and
  then with a different digest, asserting the rejection text (`:404-416`).
- `one_bit_changes_to_each_artifact_disable_the_lane` (`:282-305`) flips the
  last byte of each of the seven artifacts in a copy of the fixture and
  asserts the lane is disabled with `hash mismatch` (`:293-303`). The helper
  `expect_disabled_with` (`:105-116`) uses a nonexistent ORT library path
  (`:79-84`), so the check does not depend on a native runtime.
- `a_stale_fingerprint_disables_the_lane` (`:358-372`) edits `fingerprint`
  to a well-formed wrong value and, separately, edits `table_epoch` without
  updating `fingerprint`, asserting the canonical-fingerprint rejection in
  both cases. The record does not list this test.
- `fingerprint_binds_initializer_names_to_their_hashes`
  (`local_embeddings/bundle.rs:898-923`) swaps two initializer names while keeping
  their hashes and asserts the fingerprint changes.

## Failure scenario

1. A new tokenizer side file is added to the manifest and verified by SHA-256
   at load, but no line is added to `canonical_fingerprint`.
2. A bundle author swaps that file for one that changes tokenization. Every
   artifact hash matches its own entry, the fingerprint is unchanged, and the
   lane serves different vectors under the same identity.
3. As written, the pre-image covers all seven artifact hashes and every
   embedding-space scalar. A one-bit change to any artifact is caught first
   by its own hash at load. A manifest edit that changes an artifact hash
   without updating `fingerprint` fails that artifact's own hash check
   (`:693-695`) while the file keeps its bytes; the fingerprint comparison at
   `:262-268` catches the edit only when the file is also replaced with bytes
   that match the new hash.

The exposure the record names is real for any future artifact: nothing but
review of `canonical_fingerprint` against the manifest struct enforces that
a new `ArtifactRef` field is folded in.

## Timing windows and dependencies

None. Both the fingerprint and the artifact checks are synchronous inside
`load_bundle`, which runs on a blocking task during activation
(`local_embeddings/mod.rs:1024`). The generator's mirror must move in the same edit
as the crate's function.

Current note (after `572315a`). The blocking load is at
`crates/host-runtime/src/local_embeddings/mod.rs:1714-1720`. The bundle tests
detect a crate-side change that moves the committed manifest's pre-image,
because that manifest then fails to load. The fixture test compares its
independently generated manifest with the committed bytes and does not call the
crate, so it detects a generator-side change that moves those bytes. The two
tests meet only through the committed `manifest.json`, whose output selector is
a name and whose one initializer has an ASCII name. Neither covers the `index`
or `only_one` encodings, a multibyte initializer name, or more than one
initializer. The crate's mutation test runs on one synthetic manifest with two
initializers, changes the `index` and `only_one` selectors and a multibyte
name alone there, and shows that the fingerprint moves; it never calls
`load_bundle`, and no test pins an exact digest for those inputs. Both tests
run whenever CI runs the Rust test jobs, as the current note after the Python
mirror paragraph states.

## What a test must construct

Two checks test the pre-image in code rather than by reading the function
against its generator mirror. The mutation test establishes participation only
for the inputs it varies:

- Current note (after `572315a`):
  `every_artifact_hash_and_embedding_scalar_participates_in_the_fingerprint`
  (`crates/host-runtime/src/local_embeddings/bundle.rs:1114`) builds one
  synthetic manifest with two external initializers and, as its stored
  fingerprint, a well-formed digest that is not the canonical fingerprint. It
  changes each artifact `sha256` of that manifest alone (`model_file`, both
  `external_initializers`, the four tokenizer artifacts, `corpus`), each
  external-initializer `name` alone (one rename to `wëights.bin`, whose byte
  length differs from its character count, so a character-counted length
  prefix diverges), and each embedding-space scalar alone (`pooling`,
  `quantization`, each `output` selector form and the numeric `output.index`
  value under an unchanged tag, `max_tokens`, `dims`, `table_epoch`). It
  requires each mutated manifest to pass `validate_manifest`, which checks
  manifest fields only, and asserts `canonical_fingerprint` changes and that
  no two mutations produce the same fingerprint. It does not call
  `load_bundle`, change the initializer count, or change an initializer past
  the second, although `validate_manifest` admits up to 16 initializers. An
  input added to `BundleManifest` but omitted from the pre-image fails the
  test once its mutation is listed.
  `fingerprint_binds_initializer_names_to_their_hashes`
  (`crates/host-runtime/src/local_embeddings/bundle.rs:1087`) covers one more
  structural case: a swap of the two initializer names with every hash held
  fixed. The pre-image binds `name.len():name:sha256` per initializer in the
  loop at `crates/host-runtime/src/local_embeddings/bundle.rs:701-711`,
  mirrored at `crates/host-runtime/tests/local_embeddings_fixture.rs:600-610`.
  Neither test changes the initializer count or an initializer past the second
  slot, so the participation of those inputs rests on reading that loop.
- `the_committed_fixture_carries_its_canonical_fingerprint` at `572315a`
  pinned no literal. Current note (after `572315a`): the test pins
  `3e126b1b83f890470fd871a3b65a9d6cc7ad4924b986e703b3f30795f0da9afc` at
  `crates/host-runtime/tests/local_embeddings_bundle.rs:427-431`, for the
  committed manifest with a name-selected output and one ASCII-named
  initializer. `load_bundle` reads the manifest in the fixture directory. A
  regenerated fixture whose data changed, with both encoders computing the
  same new digest, loads and fails at the literal. A regenerated manifest
  whose stored fingerprint the crate's encoding does not reproduce fails at
  the load, before the literal is compared.

The per-artifact file test still works at the file level and is intercepted
by the artifact hash check before the fingerprint comparison; it proves
artifact integrity, not fingerprint coverage.

## Investigation log

### Q: Does any Rust test compare the fingerprint to an external literal?

- Sources examined: at `572315a`, lines 375-389 and 395-417 of the bundle test
  and lines 262-268 of `bundle.rs`; the fixture manifest. Current note (after
  `572315a`): `crates/host-runtime/tests/local_embeddings_bundle.rs:410-432`,
  `crates/host-runtime/tests/local_embeddings_fixture.rs:189-196`, and
  `crates/host-runtime/src/local_embeddings/bundle.rs:285-291`.
- Findings: at `572315a` the test compared the stored fingerprint with the
  crate's recomputation and pinned no literal; the audit's Python
  reproduction confirmed that revision's value
  `2bba4ff1399076304377c063fbccac0709daf89d183ab90e712a36c06ae42b5f` under the
  `eidnara-synapse-fingerprint-v1` prefix. Current note (after `572315a`): the
  fixture test regenerates the manifest byte for byte with its own
  `canonical_fingerprint` and does not call the crate. The bundle test loads
  the committed manifest, which `load_bundle` admits only when the crate
  recomputes the same fingerprint, and pins
  `3e126b1b83f890470fd871a3b65a9d6cc7ad4924b986e703b3f30795f0da9afc`, so a
  fixture regenerated by an edited generator alongside an edited crate function
  cannot move the value silently. The Python reproduction was not repeated for
  this value.
- Missing evidence: none.
- Conclusion: resolved. At `572315a` agreement rested on the fixture load and
  the audit's Python reproduction. In the current tree it rests on the fixture
  comparison, the fixture load, and the pinned literal, for the committed
  manifest's shape.

### Q: Does the one-bit artifact test prove the pre-image covers each artifact?

- Sources examined: `tests/local_embeddings_bundle.rs:282-305`;
  `local_embeddings/bundle.rs:230-257`, `:262-268`, `:683-697`.
- Findings: each artifact is read through `read_verified_open` before the
  fingerprint comparison, so the disabling reason is `hash mismatch`, which
  the test asserts. The fingerprint line for that artifact is never reached.
  The test proves load-time artifact integrity, not pre-image coverage.
- Missing evidence: none for this question; the initializer gap is the next
  question.
- Conclusion: resolved. The one-bit test proves load-time artifact integrity,
  not pre-image coverage.

### Q: Which tests show that every initializer position and the initializer count enter the fingerprint?

- Sources examined: current note (after `572315a`):
  `crates/host-runtime/src/local_embeddings/bundle.rs:1114` (the mutation
  test), `crates/host-runtime/src/local_embeddings/bundle.rs:1087` (the name
  swap), `crates/host-runtime/src/local_embeddings/bundle.rs:701-711` (the
  initializer loop), and
  `crates/host-runtime/tests/local_embeddings_fixture.rs:600-610` (its mirror).
- Findings: current note (after `572315a`): the mutation test changes, in one
  synthetic manifest with two initializers, each `sha256` field, each
  initializer name, and each embedding-space scalar alone and asserts that the
  fingerprint moves. The name-swap test swaps the two names with every hash
  held fixed. The loop emits one `external_initializer` line per manifest
  entry, and the mirror emits the same line for the committed manifest's one
  initializer.
- Missing evidence: no test changes the name or the hash of an initializer
  past the second slot, or adds or removes an initializer, and checks that the
  fingerprint moves.
- Conclusion: unresolved, needs a mutation test over a manifest with at least
  three initializers that changes a slot past the second and changes the
  initializer count. Until then the participation of those inputs rests on
  reading the loop at
  `crates/host-runtime/src/local_embeddings/bundle.rs:701-711` against the
  mirror at `crates/host-runtime/tests/local_embeddings_fixture.rs:600-610`.
