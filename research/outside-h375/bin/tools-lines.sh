#!/bin/bash
# Seat h375: one gateway in its tool mode, the protocol's handshake, then each line of a case file as one call.
# tools-lines.sh <tag> <bind object> <case file>      ROOT and GW come from the caller's environment.
. /data/tsw/tmp/h375.Hpt5ex/env.sh
OUT=$S/out
tag=$1; bind=$2; cases=$3
coproc G { HOME="$S/home" XDG_CONFIG_HOME="$S/home/.config" XDG_DATA_HOME="$ROOT" "$GW" gateway --tools "$bind" 2> "$OUT/$tag.gwlog"; }
printf '%s\n' '{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"h375","version":"0"}}}' >&"${G[1]}"
IFS= read -r -t 20 answer <&"${G[0]}"
printf '%s\n' "$answer" > "$OUT/$tag.answers"
printf '%s\n' '{"jsonrpc":"2.0","method":"notifications/initialized"}' >&"${G[1]}"
while IFS= read -r line; do
  [ -z "$line" ] && continue
  printf '%s\n' "$line" >&"${G[1]}"
  IFS= read -r -t 20 answer <&"${G[0]}"
  printf '%s\n' "$answer" >> "$OUT/$tag.answers"
done < "$cases"
exec {G[1]}>&-
wait "$G_PID"
echo "gateway exit=$?" >> "$OUT/$tag.gwlog"
