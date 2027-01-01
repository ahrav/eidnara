#!/usr/bin/env bash
# Outside seat h523: builds the scripted runner against the crates of one commit and runs the fixed case directories on it.
# usage: probe.sh <label> <commit>
set -u
S=$(cat ~/research/outside/scratch-path)
R=~/research/outside/${H523_RECORDS:-probe}
label=$1
commit=$2
src=$S/src/$label
out=$R/$label
rm -rf "$src"
mkdir -p "$src" "$out"
cd /data/tsw/checkout || exit 2
git archive "$commit" Cargo.toml Cargo.lock rust-toolchain.toml crates packages | tar -x -C "$src" || exit 2
conf=$src/crates/portable-conformance
mkdir -p "$conf/examples"
modes=""
grep -q 'pub fn both_versions' "$conf/src/scripted.rs" && modes="$modes        \"both\" => ScriptedProvider::both_versions(),\n"
if grep -q 'pub fn optional_operations' "$conf/src/scripted.rs" && grep -q 'pub fn with_write' "$conf/src/scripted.rs"; then
  modes="$modes        \"optional-write\" => ScriptedProvider::optional_operations().with_write(),\n"
fi
awk -v m="$modes" -v l="const BUILT_FOR: &str = \"$label\";" '{ if ($0 ~ /\/\/MODES/) printf "%s", m; else if ($0 ~ /\/\/LABEL/) print l; else print }' ~/research/outside/h523_scripted.rs.tmpl > "$conf/examples/h523_scripted.rs"
find "$conf" "$src/crates/portable-contract" -type f -exec touch {} +
(cd "$src" && CARGO_TARGET_DIR="$S/target" cargo clean --locked -q -p portable-conformance -p portable-contract) > "$out/clean.log" 2>&1
start=$(date +%s)
(cd "$src" && CARGO_TARGET_DIR="$S/target" cargo build --locked -q -p portable-conformance --example h523_scripted) > "$out/build.log" 2>&1
status=$?
built=$(( $(date +%s) - start ))
suite=$(cd "$conf/src" && (export LC_ALL=C; find . -type f -name '*.rs' | sort | xargs sha256sum) | sha256sum | cut -d' ' -f1)
contract=$(cd "$src/crates/portable-contract/src" && (export LC_ALL=C; find . -type f -name '*.rs' | sort | xargs sha256sum) | sha256sum | cut -d' ' -f1)
{
  printf 'commit\t%s\n' "$commit"
  printf 'committed\t%s\n' "$(git log -1 --format=%cI "$commit")"
  printf 'build_status\t%s\n' "$status"
  printf 'build_seconds\t%s\n' "$built"
  printf 'suite_src_tree\t%s\n' "$(git rev-parse "$commit:crates/portable-conformance/src")"
  printf 'contract_src_tree\t%s\n' "$(git rev-parse "$commit:crates/portable-contract/src")"
  printf 'suite_src_sha256\t%s\n' "$suite"
  printf 'contract_src_sha256\t%s\n' "$contract"
  printf 'modes\tnew%s\n' "$(printf '%b' "$modes" | sed -n 's/^ *"\([a-z-]*\)".*/ \1/p' | tr -d '\n')"
} > "$out/meta.tsv"
if [ "$status" -eq 0 ] && [ "$("$S/target/debug/examples/h523_scripted" which)" != "$label" ]; then
  status=stale
  sed -i "s/^build_status\t.*/build_status\tstale/" "$out/meta.tsv"
fi
if [ "$status" = 0 ]; then
  bin=$S/target/debug/examples/h523_scripted
  dirs="release1-fixtures=$S/dirs/release1-fixtures tip-fixtures=$S/dirs/tip-fixtures tip-fixtures-version-2=$S/dirs/tip-fixtures-version-2 own-fixtures=$conf/fixtures"
  [ -d "$conf/fixtures-version-2" ] && dirs="$dirs own-fixtures-version-2=$conf/fixtures-version-2"
  for mode in $(sed -n 's/^modes\t//p' "$out/meta.tsv"); do
    for entry in $dirs; do
      name=${entry%%=*}
      dir=${entry#*=}
      TMPDIR="$S" "$bin" whole "$mode" "$dir" h523-host > "$out/$name.$mode.report.json" 2> "$out/$name.$mode.stderr" || echo "exit $?" >> "$out/$name.$mode.stderr"
      [ -s "$out/$name.$mode.stderr" ] || rm -f "$out/$name.$mode.stderr"
      case $name in own-*) ;; *)
        TMPDIR="$S" "$bin" each "$mode" "$dir" h523-host > "$out/$name.$mode.each.tsv" 2> "$out/$name.$mode.each.stderr" || echo "exit $?" >> "$out/$name.$mode.each.stderr"
        [ -s "$out/$name.$mode.each.stderr" ] || rm -f "$out/$name.$mode.each.stderr"
      ;; esac
    done
  done
fi
rm -rf "$src"
echo "$label $commit build=$status ${built}s"
