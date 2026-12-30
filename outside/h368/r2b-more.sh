#!/bin/sh
# Outside seat h368, run 2, second part: the descriptor limit between 64 and 256, runs side by side, and the host's
# tools that the provider starts from PATH. Usage: r2b-more.sh <out dir> <scratch dir>
set -u
out=$1 scratch=$2
here=$(cd "$(dirname "$0")" && pwd)
one=$here/one.sh
mkdir -p "$out" "$scratch"

both() {
  "$one" "$out" "$1-pinned" pinned v1
  "$one" "$out" "$1-real" real v1
}

# --- side by side: k runs of each provider at once, each with a data root of its own ---
side() { # k
  k=$1 i=1
  while [ "$i" -le "$k" ]; do
    "$one" "$out" "side-$k-$i-pinned" pinned v1 &
    "$one" "$out" "side-$k-$i-real" real v1 &
    i=$((i + 1))
  done
  wait
}
side 4
side 16

# --- the host's tools: the provider starts sh, base32, tar (with xz) and sha256sum from PATH ---
tools=$scratch/tools
mkdir -p "$tools/all" "$tools/no-xz" "$tools/no-base32" "$tools/no-sha256sum"
for tool in sh base32 tar xz sha256sum cat mkfifo kill env dirname rm grep tr cut printf; do
  real=$(command -v "$tool") || continue
  case $real in /*) ;; *) continue ;; esac
  ln -sf "$real" "$tools/all/$tool"
  [ "$tool" = xz ] || ln -sf "$real" "$tools/no-xz/$tool"
  [ "$tool" = base32 ] || ln -sf "$real" "$tools/no-base32/$tool"
  [ "$tool" = sha256sum ] || ln -sf "$real" "$tools/no-sha256sum/$tool"
done
for set in all no-xz no-base32 no-sha256sum; do
  ( PATH=$tools/$set; export PATH; both "path-$set" )
done

# --- the descriptor limit ---
for limit in 96 128 160 192 1024; do
  ( ulimit -n "$limit"; both "nofile-$limit" )
done

# --- the temporary directory inside a real repository (run 2's cell made a bare `.git` directory, which is none) ---
git init -q "$scratch/checkout" && mkdir -p "$scratch/checkout/tmp" &&
  ( TMPDIR=$scratch/checkout/tmp H368_DATA_PARENT=$scratch/checkout/tmp both tmpdir-in-a-git-init )
