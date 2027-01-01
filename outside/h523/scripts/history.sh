#!/usr/bin/env bash
# Outside seat h523: for every first-parent commit of the default branch since the conformance crate began, the trees of
# the verdict-making sources and of the two case directories, the case-set digest of each directory as Report::case_set
# defines it, and the digest that the prototype's Report::suite would hold. Output: tables/history.tsv.
set -u
cd /data/tsw/checkout || exit 2
S=$(cat ~/research/outside/scratch-path)
T=~/research/outside/tables
W=$S/history
mkdir -p "$T" "$W"
declare -A CASESET PROTO
: > "$T/history.tsv"
while read -r c; do
  when=$(git log -1 --format=%cI "$c")
  st=$(git rev-parse -q --verify "$c:crates/portable-conformance/src" || echo none)
  ct=$(git rev-parse -q --verify "$c:crates/portable-contract/src" || echo none)
  ab=$(git rev-parse -q --verify "$c:crates/lease/src/ancestry.rs" || echo none)
  f1=$(git rev-parse -q --verify "$c:crates/portable-conformance/fixtures" || echo none)
  f2=$(git rev-parse -q --verify "$c:crates/portable-conformance/fixtures-version-2" || echo none)
  for t in "$f1" "$f2"; do
    if [ "$t" != none ] && [ -z "${CASESET[$t]:-}" ]; then
      rm -rf "$W/cs" && mkdir -p "$W/cs" && git archive "$t" | tar -x -C "$W/cs"
      CASESET[$t]=$(cd "$W/cs" && (export LC_ALL=C; sha256sum *.json) | sha256sum | cut -d' ' -f1)
    fi
  done
  key="$st $ct $ab"
  if [ -z "${PROTO[$key]:-}" ]; then
    rm -rf "$W/src" && mkdir -p "$W/src"
    paths="crates/portable-contract/src crates/portable-conformance/src"
    [ "$ab" != none ] && paths="crates/lease/src/ancestry.rs $paths"
    git archive "$c" $paths | tar -x -C "$W/src"
    operands="portable-contract/src portable-conformance/src"
    [ "$ab" != none ] && operands="lease/src/ancestry.rs $operands"
    PROTO[$key]=$(cd "$W/src/crates" && (export LC_ALL=C; sha256sum $(find $operands -name '*.rs' | sort)) | sha256sum | cut -d' ' -f1)
  fi
  d1=none; [ "$f1" != none ] && d1=${CASESET[$f1]}
  d2=none; [ "$f2" != none ] && d2=${CASESET[$f2]}
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$c" "$when" "$st" "$ct" "$ab" "$f1" "$d1" "$f2" "$d2" "${PROTO[$key]}" >> "$T/history.tsv"
done < ~/research/outside/fp-commits.txt
rm -rf "$W"
wc -l "$T/history.tsv"
