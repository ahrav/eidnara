#!/usr/bin/env bash
# Outside seat h523: builds the build runner against the crates of one commit and runs case directories on the unpacked
# host package of the release eidnara-2026.12.29, one daemon at a time, each run under a data root of its own.
# usage: probe-build.sh <label> <commit> <name=dir>...
set -u
S=$(cat ~/research/outside/scratch-path)
R=~/research/outside/${H523_RECORDS:-probe-build}
label=$1
commit=$2
shift 2
src=$S/src/$label
out=$R/$label
package=${H523_PACKAGE:-$S/pkg-1229/package}
digest=$(head -c -1 "$package/payload-manifest.json" | sha256sum | cut -d' ' -f1)
rm -rf "$src"
mkdir -p "$src" "$out"
cd /data/tsw/checkout || exit 2
git archive "$commit" Cargo.toml Cargo.lock rust-toolchain.toml crates packages | tar -x -C "$src" || exit 2
conf=$src/crates/portable-conformance
mkdir -p "$conf/examples"
awk -v l="const BUILT_FOR: &str = \"$label\";" '{ if ($0 ~ /\/\/LABEL/) print l; else print }' ~/research/outside/h523_build.rs.tmpl > "$conf/examples/h523_build.rs"
find "$conf" "$src/crates/portable-contract" -type f -exec touch {} +
(cd "$src" && CARGO_TARGET_DIR="$S/target" cargo clean --locked -q -p portable-conformance -p portable-contract) > "$out/clean.log" 2>&1
(cd "$src" && CARGO_TARGET_DIR="$S/target" cargo build --locked -q -p portable-conformance --example h523_build) > "$out/build.log" 2>&1
status=$?
bin=$S/target/debug/examples/h523_build
if [ "$status" -eq 0 ] && [ "$("$bin" which)" != "$label" ]; then status=stale; fi
printf 'commit\t%s\ncommitted\t%s\nbuild_status\t%s\n' "$commit" "$(git log -1 --format=%cI "$commit")" "$status" > "$out/meta.tsv"
if [ "$status" = 0 ]; then
  for entry in "$@"; do
    name=${entry%%=*}
    dir=${entry#*=}
    case $dir in own:*) dir=$conf/${dir#own:} ;; esac
    [ -d "$dir" ] || { echo "no directory $dir" > "$out/$name.stderr"; continue; }
    data=$S/d/$label-$name
    config=$S/c/$label-$name
    rm -rf "$data" "$config"
    mkdir -p "$S/d" "$S/c" && mkdir -m 700 "$data" && mkdir -m 700 "$config"
    start=$(date +%s)
    TMPDIR="$S" "$bin" "$package" "$digest" "$data" "$config" "$dir" h523-host > "$out/$name.report.json" 2> "$out/$name.stderr"
    code=$?
    printf '%s\texit=%s\tseconds=%s\n' "$name" "$code" "$(( $(date +%s) - start ))" >> "$out/runs.tsv"
    state=$(env -i XDG_DATA_HOME="$data" "$package/payload/bin/eidnara-host" status 2>/dev/null | head -c 300)
    printf '%s\tstate_behind\t%s\n' "$name" "$state" >> "$out/runs.tsv"
    case $state in *'"state":"stopped"'*) rm -rf "$data" "$config" ;; esac
    [ -s "$out/$name.stderr" ] || rm -f "$out/$name.stderr"
  done
fi
rm -rf "$src"
echo "$label $commit build=$status"
