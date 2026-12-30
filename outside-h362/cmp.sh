#!/usr/bin/env bash
# Compares two leaf sets as multisets: prints "<|> key<TAB>value" for each line that one side has more often.
# usage: cmp.sh LEFT.set RIGHT.set
set -euo pipefail
export LC_ALL=C
comm -3 "$1" "$2" | sed -E 's/^\t/> /; t; s/^/< /'
