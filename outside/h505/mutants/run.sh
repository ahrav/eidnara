# Seat h505: four wrong builds of `place_by_writing`, each run against the three tests of the branch that hold the
# member on the gateway. A line says which tests failed on each. The source file is put back behind every mutant.
cd /data/tsw/checkout || exit 1
export PATH=/opt/node/line-24/bin:$PATH
F=crates/portable-gateway/src/find.rs
OUT=/home/tsw/research/outside/h505/mutants
cp "$F" "$OUT/find.rs.original"
run() {
  name="$1"
  unit=$(cargo test --locked -p portable-gateway --lib the_places_by_writing 2>&1 | grep -c 'test result: FAILED')
  both=$(cargo test --locked -p daemon --test portable_gateway -- a_version_2_result_carries_its_place the_places_by_writing_run_across 2>&1 | tee "$OUT/$name.log" | grep -E '^test .* (ok|FAILED)$' | tr '\n' ';')
  echo "$name: unit test failed=$unit; $both"
  cp "$OUT/find.rs.original" "$F"
}
# M1: the oldest commit gets the place 1.
sed -i 's|result.recency = u32::try_from(commits.range(\*commit..).count()).ok();|result.recency = u32::try_from(commits.range(..=*commit).count()).ok();|' "$F"
git diff --stat -- "$F" | tail -1; run M1-oldest-first
# M2: a place that the answer leaves empty is counted.
sed -i 's|let commits = commits.filter_map(\|(place, commit)\| place.as_ref().and(\*commit));|let commits = commits.filter_map(\|(_, commit)\| *commit);|' "$F"
git diff --stat -- "$F" | tail -1; run M2-counts-a-left-out-place
# M3: the commit's own number is answered.
sed -i 's|result.recency = u32::try_from(commits.range(\*commit..).count()).ok();|result.recency = u32::try_from(*commit).ok();|' "$F"
git diff --stat -- "$F" | tail -1; run M3-commit-number
# M4: each source's results are placed apart.
perl -0pi -e 's|let commits = commits.filter_map\(\|\(place, commit\)\| place.as_ref\(\).and\(\*commit\)\);\n    let commits: std::collections::BTreeSet<u64> = commits.collect\(\);|let commits = commits.filter_map(\|(place, commit)\| Some((place.as_ref()?.source.clone(), (*commit)?)));\n    let commits: std::collections::BTreeSet<(String, u64)> = commits.collect();|; s|result.recency = u32::try_from\(commits.range\(\*commit..\).count\(\)\).ok\(\);|let apart = commits.iter().filter(\|(source, other)\| *source == result.source && other >= commit);\n            result.recency = u32::try_from(apart.count()).ok();|' "$F"
git diff --stat -- "$F" | tail -1; run M4-each-source-apart
git status --short -- "$F"
echo "done $(date -u +%H:%M:%S)"
