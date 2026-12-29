#!/usr/bin/env bash
# Seat h247: every class in both harnesses on one build, six at a time. Usage: all.sh <scratch> <build-dir-name> <out-dir>
set -u
scratch="$1"; build="$2"; out="$3"
here="$(cd "$(dirname "$0")" && pwd)"
{
  for klass in control multiblock expanded headless wrapped-lines long-correction field-value unicode-repeat list-correction switch-project switch-user queued fork command-repeat tag-block-rules readme-examples unicode-rejected typographic-repeat; do
    echo "pi $klass"; echo "oc $klass"
  done
  echo "oc unknown-command"
} | xargs -P 6 -L 1 sh -c '"$0" "$1" "$2" "$4" "$5" "$3"' "$here/one.sh" "$scratch" "$build" "$out"
