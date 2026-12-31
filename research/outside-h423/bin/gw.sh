#!/bin/bash
# Seat h423: one gateway process, each line of a file sent in turn, with @H@ in the handle's place once a Bind is bound.
# gw.sh <tag> <lines file>   ROOT (data root) and GW (the eidnara-host to run) and S come from the environment; GWARGS are extra gateway arguments.
OUT=$S/out
tag=$1; lines=$2
coproc G { HOME="$S/home" XDG_CONFIG_HOME="$S/home/.config" XDG_DATA_HOME="$ROOT" EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 "$GW" gateway $GWARGS 2> "$OUT/$tag.gwlog"; }
handle=
: > "$OUT/$tag.answers"
while IFS= read -r line; do
  [ -z "$line" ] && continue
  printf '%s\n' "${line//@H@/$handle}" >&"${G[1]}"
  if IFS= read -r -t 70 answer <&"${G[0]}"; then
    h=$(printf '%s' "$answer" | jq -r '.handle // empty' 2>/dev/null)
    if [ -n "$h" ]; then handle=$h; answer=${answer//$h/@H@}; fi
    printf '> %s\n< %s\n' "$line" "$answer" >> "$OUT/$tag.answers"
  else
    printf '> %s\n< (no answer line)\n' "$line" >> "$OUT/$tag.answers"
    break
  fi
done < "$lines"
exec {G[1]}>&-
wait "$G_PID"
echo "gateway exit=$?" >> "$OUT/$tag.gwlog"
cat "$OUT/$tag.answers"
