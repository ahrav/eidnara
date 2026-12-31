#!/usr/bin/env bash
# Outside seat h483: ordinary edits under the holder of the fault registry (scripts/fault-cases.test.ts), one at a time.
# For each edit: change the tree, run the holder, keep its words, put the tree back (git checkout of the touched files).
# usage: holder-edits.sh   (run in the checkout's root; needs a clean tree)
set -u
cd /data/tsw/checkout || exit 2
export PATH=/opt/node/line-24/bin:$PATH
OUT="${HOLDER_OUT:-$HOME/research/outside/holder}"
mkdir -p "$OUT"
: > "$OUT/summary.tsv"
REG=crates/eval-core/fault-cases.tsv
TAB=$(printf '\t')

hold() { # <id> <what the engineer did> <files to restore...>
  local id="$1" what="$2"; shift 2
  bun test scripts/fault-cases.test.ts -t "the registry of the fault cases names what stands in the tree" > "$OUT/$id.log" 2>&1
  local status=$?
  # the holder's own lines stand in the diff of the two arrays as `+   "<case> <evidence>: <fault>",`
  local said
  said=$(grep -E '^\+ +"' "$OUT/$id.log" | sed -E 's/^\+ +"//; s/",?$//' | tr '\n' '|' | cut -c1-600)
  printf '%s\t%s\t%s\t%s\n' "$id" "$status" "$what" "${said:-<the holder said nothing>}" >> "$OUT/summary.tsv"
  git diff --stat -- "$@" | tail -1 > "$OUT/$id.diffstat"
  git diff -- "$@" > "$OUT/$id.patch"
  git checkout -- "$@"
}

# E01 a Rust test renamed
sed -i 's/^fn an_answer_behind_a_cancel_is_dropped() {/fn a_late_answer_behind_a_cancel_is_dropped() {/' crates/portable-contract/tests/transport.rs
hold E01 "renamed the Rust test an_answer_behind_a_cancel_is_dropped in transport.rs" crates/portable-contract/tests/transport.rs

# E02 a TypeScript title reworded (one comma taken out)
sed -i 's/it("records a tool loop, replays it faithfully, and stops at the first miss"/it("records a tool loop, replays it faithfully and stops at the first miss"/' packages/e2e-tests/tests/cassette-replay.test.ts
hold E02 "took one comma out of the TypeScript title in cassette-replay.test.ts" packages/e2e-tests/tests/cassette-replay.test.ts

# E03 a fixture deleted
rm crates/portable-conformance/fixtures/denied.json
hold E03 "deleted the fixture denied.json" crates/portable-conformance/fixtures/denied.json

# E04 a probe taken out of its case's pinned list
sed -i 's/"5.11", "5.12", "5.13",$/"5.11", "5.12",/' crates/daemon/tests/portable_isolation/case5.rs
hold E04 "took probe 5.13 out of NAMES in case5.rs" crates/daemon/tests/portable_isolation/case5.rs

# E05 a ninth case word
printf 'timeouts\tcrates/portable-contract/tests/transport.rs::an_answer_behind_a_cancel_is_dropped\tgates\tAn invented row.\t-\t-\n' >> $REG
hold E05 "added a row under a ninth case word, timeouts" $REG

# E06 a row typed with spaces between its fields
printf 'replay    crates/portable-contract/tests/transport.rs::an_answer_behind_a_cancel_is_dropped    gates    An invented row.    -    -\n' >> $REG
hold E06 "added a row with spaces between its fields" $REG

# E07 a gates test marked ignored
sed -i 's/^fn an_answer_behind_a_cancel_is_dropped() {/#[ignore = "flaky on my machine"]\nfn an_answer_behind_a_cancel_is_dropped() {/' crates/portable-contract/tests/transport.rs
hold E07 "marked the gates test an_answer_behind_a_cancel_is_dropped #[ignore]" crates/portable-contract/tests/transport.rs

# E08 every row of one case removed
grep -v "^disabled$TAB" $REG > "$OUT/reg.tmp" && cp "$OUT/reg.tmp" $REG
hold E08 "removed the four rows of the case disabled" $REG

# E09 a TypeScript test switched off with it.skip
sed -i 's/    it("records a tool loop, replays it faithfully, and stops at the first miss"/    it.skip("records a tool loop, replays it faithfully, and stops at the first miss"/' packages/e2e-tests/tests/cassette-replay.test.ts
hold E09 "turned the TypeScript test into it.skip in cassette-replay.test.ts" packages/e2e-tests/tests/cassette-replay.test.ts

# E10 the TypeScript suite of a row switched off with describe.skip
sed -i 's/^describe.skipIf(!rustPrereqs.ok)("agent-loop cassette"/describe.skip("agent-loop cassette"/' packages/e2e-tests/tests/cassette-replay.test.ts
hold E10 "turned the suite of the row into describe.skip in cassette-replay.test.ts" packages/e2e-tests/tests/cassette-replay.test.ts

# E11 a gates Rust test compiled out by a cfg on the function
sed -i 's/^fn an_answer_behind_a_cancel_is_dropped() {/#[cfg(target_os = "macos")]\nfn an_answer_behind_a_cancel_is_dropped() {/' crates/portable-contract/tests/transport.rs
hold E11 "put #[cfg(target_os = \"macos\")] on the gates test in transport.rs" crates/portable-contract/tests/transport.rs

# E12 the case module of three rows taken out of its test target
sed -i '/^#\[path = "portable_isolation\/case5.rs"\]$/,/^mod case5;$/d' crates/daemon/tests/portable_isolation.rs
hold E12 "took mod case5 out of tests/portable_isolation.rs (the file case5.rs stays)" crates/daemon/tests/portable_isolation.rs

# E13 a Rust test that returns at its first line
sed -i 's/^fn an_answer_behind_a_cancel_is_dropped() {/fn an_answer_behind_a_cancel_is_dropped() {\n    if std::env::var_os("RUN_SLOW").is_none() { return; }/' crates/portable-contract/tests/transport.rs
hold E13 "made the gates test return at its first line unless RUN_SLOW is set" crates/portable-contract/tests/transport.rs

# E14 a fixture row that says scripted+build for a case the build does not serve
sed -i "s|^stale-updates${TAB}crates/portable-conformance/fixtures/find-stale.json${TAB}scripted${TAB}|stale-updates${TAB}crates/portable-conformance/fixtures/find-stale.json${TAB}scripted+build${TAB}|" $REG
hold E14 "wrote scripted+build in the row of find-stale.json, which the build leaves not served" $REG

# E15 a gates row of a test file that the mode manifest quarantines
sed -i '0,/"path": "tests\/cassette-replay.test.ts",/s//"path": "tests\/cassette-replay.test.ts",\n            "quarantined": "flaky since Tuesday",/' packages/e2e-tests/mode-manifest.json
hold E15 "quarantined cassette-replay.test.ts in the mode manifest" packages/e2e-tests/mode-manifest.json

git status --short | head
cut -c1-400 "$OUT/summary.tsv"
