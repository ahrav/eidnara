#!/usr/bin/env bash
# Outside seat h523: builds the development-build runner against the crates of one commit, then runs the case
# directories on the tip's own development build (the copy under the scratch directory), each run under a data root of
# its own. The runs go on behind the script's return; `wait` is the caller's.
# usage: probe-dev.sh <label> <commit> <name=dir>...
set -u
S=$(cat ~/research/outside/scratch-path)
R=~/research/outside/${H523_RECORDS:-probe-dev}
label=$1
commit=$2
shift 2
src=$S/src-dev/$label
out=$R/$label
rm -rf "$src"
mkdir -p "$src" "$out" "$S/devbin"
cd /data/tsw/checkout || exit 2
git archive "$commit" Cargo.toml Cargo.lock rust-toolchain.toml crates packages | tar -x -C "$src" || exit 2
conf=$src/crates/portable-conformance
mkdir -p "$conf/examples"
awk -v l="const BUILT_FOR: &str = \"$label\";" '{ if ($0 ~ /\/\/LABEL/) print l; else print }' ~/research/outside/h523_dev.rs.tmpl > "$conf/examples/h523_dev.rs"
find "$conf" "$src/crates/portable-contract" -type f -exec touch {} +
(cd "$src" && CARGO_TARGET_DIR="$S/target-dev" cargo clean --locked -q -p portable-conformance -p portable-contract) > "$out/clean.log" 2>&1
(cd "$src" && CARGO_TARGET_DIR="$S/target-dev" cargo build --locked -q -p portable-conformance --example h523_dev) > "$out/build.log" 2>&1
status=$?
if [ "$status" -eq 0 ] && [ "$("$S/target-dev/debug/examples/h523_dev" which)" != "$label" ]; then status=stale; fi
printf 'commit\t%s\ncommitted\t%s\nbuild_status\t%s\n' "$commit" "$(git log -1 --format=%cI "$commit")" "$status" > "$out/meta.tsv"
rm -rf "$src"
[ "$status" = 0 ] || { echo "$label build=$status"; exit 0; }
bin=$S/devbin/$label
cp "$S/target-dev/debug/examples/h523_dev" "$bin"
(
  for entry in "$@"; do
    name=${entry%%=*}
    dir=${entry#*=}
    data=$S/d/$label-$name
    config=$S/c/$label-$name
    rm -rf "$data" "$config"
    mkdir -p "$S/d" "$S/c" && mkdir -m 700 "$data" && mkdir -m 700 "$config"
    start=$(date +%s)
    TMPDIR="$S" "$bin" "$S/dev/seeding-launcher" "$S/dev/payload" "$data" "$config" "$dir" h523-host > "$out/$name.report.json" 2> "$out/$name.stderr"
    code=$?
    printf '%s\texit=%s\tseconds=%s\n' "$name" "$code" "$(( $(date +%s) - start ))" >> "$out/runs.tsv"
    state=$(env -i XDG_DATA_HOME="$data" "$S/dev/eidnara-host" status 2>/dev/null | head -c 200)
    printf '%s\tstate_behind\t%s\n' "$name" "$state" >> "$out/runs.tsv"
    case $state in *'"state":"stopped"'*) rm -rf "$data" "$config" ;; esac
    [ -s "$out/$name.stderr" ] || rm -f "$out/$name.stderr"
  done
  rm -f "$bin"
  echo done > "$out/done"
) &
echo "$label build=$status runs started"
