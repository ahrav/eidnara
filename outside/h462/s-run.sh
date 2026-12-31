#!/usr/bin/env bash
# Outside seat h462 (use, ergonomics; O5.3): `eidnara setup --harness opencode` in one state of a second editor.
# Usage: s-run.sh <state-id>
# A fresh home with nothing of Eidnara in it; the state is laid, then setup runs at a pseudo-terminal and is
# answered as a person answers who names a summarizer model and presses Enter at every other question.
set -u
trap "" PIPE
S=/data/tsw/tmp/h462.zUcEEk
R=/home/tsw/research/outside/h462/s
TIP=$S/tip
DCP='@tarquinen/opencode-dcp'
id=$1
W=$S/s/$id${2:+-$2}
OUT=$R/$id${2:+-$2}
rm -rf "$W" "$OUT"
mkdir -p "$W/h/.config/opencode" "$W/t" "$W/proj" "$OUT"
(cd "$W/proj" && git init -q .)
CWD="$W/proj"
EXTRA=()
PREP_CMD=()
sub() { mkdir -p "$W/proj/packages/app"; CWD="$W/proj/packages/app"; }
case "$id" in
  s00) : ;;
  s01) printf '%s\n' '{"compaction": {"auto": true, "prune": true}}' > "$W/proj/opencode.json"; sub ;;
  s02) printf '%s\n' '{"plugin": ["oh-my-opencode"]}' > "$W/h/.config/opencode/opencode.json" ;;
  s03) sub; PREP_CMD=(opencode plugin "$DCP@latest") ;;
  s04) mkdir -p "$W/h/.opencode"; printf '%s\n' '{"compaction": {"auto": true}}' > "$W/h/.opencode/opencode.json" ;;
  s05) printf '%s\n' '{"compaction": {"auto": true, "prune": true}}' > "$W/h/.config/opencode/opencode.json" ;;
  s07) printf "%s\n" "{\"plugin\": [\"oh-my-opencode\"]}" > "$W/h/.config/opencode/opencode.json"; FIX_ANSWER=y ;;
  s08) sub; PREP_CMD=(opencode plugin "$DCP@latest"); DCP_ANSWER=y; FIX_ANSWER=y ;;
  s09) PREP_CMD=(opencode plugin -g "$DCP@latest"); DCP_ANSWER=y; FIX_ANSWER=y ;;
  s06) printf '%s\n' '{"compaction": {"auto": true}}' > "$W/proj/opencode.json" ;;
  *) echo "unknown state $id" >&2; exit 2 ;;
esac
ENVS="PATH=/opt/node/line-24/bin:/home/tsw/.local/bin:/usr/local/bin:/usr/bin:/bin HOME=$W/h XDG_CONFIG_HOME=$W/h/.config XDG_DATA_HOME=$W/h/.local/share XDG_CACHE_HOME=$S/cache XDG_STATE_HOME=$W/h/.local/state TMPDIR=$W/t NO_COLOR=1 TERM=dumb"
E=(env -i $ENVS "${EXTRA[@]}")
printf '%s\n' "cwd=${CWD#$W/}" "${EXTRA[@]/#/env }" | sed "s|$W|<W>|g" > "$OUT/state.txt"
if [ ${#PREP_CMD[@]} -gt 0 ]; then
  (cd "$CWD" && timeout 240 "${E[@]}" "${PREP_CMD[@]}" > "$OUT/prep.raw" 2>&1; echo "exit=$?" >> "$OUT/prep.raw")
  { echo "prep: ${PREP_CMD[*]}"; sed "s|$W|<W>|g; s/\x1b\[[0-9;?]*[a-zA-Z]//g" "$OUT/prep.raw"; } > "$OUT/prep.txt"; rm -f "$OUT/prep.raw"
fi
snap() {
  (cd "$W" && find h/.config/opencode h/.config/eidnara h/.opencode proj -maxdepth 4 \
     \( -name node_modules -o -name .git \) -prune -o -type f -print 2>/dev/null | sort | while read -r f; do
     printf '%s  %s\n' "$(sha256sum < "$f" | cut -c1-16)" "$f"; done) > "$OUT/$1.sha"
  mkdir -p "$OUT/$1.files"
  (cd "$W" && cut -c19- "$OUT/$1.sha" | while read -r f; do mkdir -p "$OUT/$1.files/$(dirname "$f")"; cp "$f" "$OUT/$1.files/$f"; done)
}
occonf() {
  rm -rf "$W/t/eidnara-$(id -u)"
  (cd "$CWD" && timeout 240 "${E[@]}" opencode debug config --print-logs --log-level INFO > "$OUT/$1.json" 2> "$OUT/$1.err"; echo "exit=$?" > "$OUT/$1.exit")
  {
    cat "$OUT/$1.exit"
    echo "effective compaction: $(tr -d '\n' < "$OUT/$1.json" | grep -o '"compaction": *{[^}]*}' | tr -s ' ')"
    echo "plugin origins: $(tr -d '\n' < "$OUT/$1.json" | grep -o '"plugin_origins": *\[[^]]*\]' | tr -s ' ')"
    echo "plugin's log at this start:"
    grep -h -E 'conflict|fold_authority|fact configuration|disabled' "$W/t/eidnara-$(id -u)/opencode/eidnara.log" 2>/dev/null | grep -v 'Desktop' | cut -c28-
  } | sed "s|$W|<W>|g; s|$S|<S>|g" > "$OUT/$1.txt"
  sed -i "s|$W|<W>|g; s|$S|<S>|g" "$OUT/$1.json" "$OUT/$1.err"
}
snap before
# The answers of a person: "Choose a summarizer model", a model id, then Enter at every question,
# but for the question on conflict fixes where the state says yes (FIX_ANSWER=y).
rm -f "$W/in"; mkfifo "$W/in"
(cd "$CWD" && timeout 240 script -qfec "stty cols 200 rows 60; env -i $ENVS ${EXTRA[*]} node $TIP/packages/cli/dist/index.js setup --harness opencode" /dev/null < "$W/in" > "$OUT/setup.raw" 2>&1; echo "exit=$?" >> "$OUT/setup.raw") &
SETUP_PID=$!
exec 9> "$W/in"
waitfor() { local i; for i in $(seq 1 300); do grep -q "$1" "$OUT/setup.raw" 2>/dev/null && return 0; kill -0 "$SETUP_PID" 2>/dev/null || return 1; sleep 0.5; done; return 1; }
if waitfor 'Keep the existing summarizer'; then sleep 1; printf '\033[B' >&9; sleep 1; printf '\r' >&9; fi
if waitfor 'type a provider/model id'; then sleep 1; printf 'anthropic/claude-haiku-4-5' >&9; sleep 1; printf '\r' >&9; fi
answered=0
for i in $(seq 1 40); do
  sleep 3
  kill -0 "$SETUP_PID" 2>/dev/null || break
  if [ "$answered" = 0 ] && [ "${FIX_ANSWER:-}" = y ] && grep -q 'Apply automatic conflict fixes' "$OUT/setup.raw"; then printf 'y' >&9; answered=1; sleep 1; printf '\r' >&9; continue; fi
  if [ "${DCP_ANSWER:-}" = y ] && [ "${dcp_done:-0}" = 0 ] && grep -q 'Remove opencode-dcp from your config' "$OUT/setup.raw"; then printf 'y' >&9; dcp_done=1; sleep 1; printf '\r' >&9; continue; fi
  printf '\r' >&9
done
exec 9>&-
wait "$SETUP_PID" 2>/dev/null
sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' "$OUT/setup.raw" | tr -d '\r' | grep -v '^│ *$' | grep -v '█' | awk '!seen[$0]++' | sed "s|$W|<W>|g; s|$S|<S>|g" > "$OUT/setup.txt"; rm -f "$OUT/setup.raw"
snap after
diff "$OUT/before.sha" "$OUT/after.sha" > "$OUT/written.diff"
(cd "$OUT" && diff -ruN before.files after.files > written-files.diff)
occonf oc
(cd "$CWD" && "${E[@]}" node "$TIP/packages/cli/dist/index.js" doctor --harness opencode 2>&1; echo "exit=$?") | sed "s|$W|<W>|g; s|$S|<S>|g" | grep -v '^│ *$' > "$OUT/doctor.txt"
echo "done $id"
