#!/bin/bash
# Seat h375: one gateway, one Bind, then each line of a case file, with @H@ in the handle's place.
# gw-lines.sh <tag> <bind line> <case file>      ROOT and GW come from the caller's environment.
# Answers go to $OUT/<tag>.answers (one line each, the Bind's first with its handle cut), the gateway's log to $OUT/<tag>.gwlog.
. /data/tsw/tmp/h375.Hpt5ex/env.sh
OUT=$S/out
tag=$1; bind=$2; cases=$3
coproc G { HOME="$S/home" XDG_CONFIG_HOME="$S/home/.config" XDG_DATA_HOME="$ROOT" "$GW" gateway 2> "$OUT/$tag.gwlog"; }
printf '%s\n' "$bind" >&"${G[1]}"
IFS= read -r answer <&"${G[0]}"
handle=$(printf '%s' "$answer" | jq -r '.handle // empty')
printf '%s\n' "$answer" | sed "s/$handle/@H@/" > "$OUT/$tag.answers"
if [ -n "$handle" ]; then
  while IFS= read -r line; do
    [ -z "$line" ] && continue
    printf '%s\n' "${line//@H@/$handle}" >&"${G[1]}"
    IFS= read -r answer <&"${G[0]}"
    printf '%s\n' "$answer" >> "$OUT/$tag.answers"
  done < "$cases"
fi
exec {G[1]}>&-
wait "$G_PID"
echo "gateway exit=$?" >> "$OUT/$tag.gwlog"
cat "$OUT/$tag.answers"
