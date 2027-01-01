#!/bin/sh
# side-count.sh <cache dir>: for each side store of one gateway's program, the texts (Read contents) and result pairs it
# held of a source at the moment the host's own `end` of that source, or of the whole binding, answered `ended`.
dir=$1
for f in "$dir"/side-*.jsonl; do
  jq -s -r --arg f "$(basename "$f")" '
    . as $all
    | [range(0; length) | select($all[.].ended != null)] as $ends
    | if ($ends|length) == 0 then empty else
        [ $ends[] as $i | $all[$i].ended as $what
          | [$all[0:$i][] | select(.ended == null) | select($what == "*" or .source == $what)] as $held
          | {what: $what, texts: ([$held[] | select(.text != null)] | length), pairs: ([$held[] | select(.text == null)] | length)} ]
        | .[] | [$f, .what, .texts, .pairs] | @tsv
      end' "$f"
done
