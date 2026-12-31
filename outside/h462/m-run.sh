#!/usr/bin/env bash
# Outside seat h462 (use, ergonomics; O5.3): one state of "who else edits this history?".
# Usage: m-run.sh <state-id>
# Lays one second editor of OpenCode's session history in a scratch home, then runs, as the
# documents say: eidnara doctor, opencode debug config, eidnara doctor --force, eidnara doctor,
# opencode debug config. Records every output and every file that a command wrote.
set -u
S=/data/tsw/tmp/h462.zUcEEk
R=/home/tsw/research/outside/h462/m
TIP=$S/tip
PLUG="file://$TIP/packages/opencode-plugin"
DCP='@tarquinen/opencode-dcp'
id=$1
W=$S/m/$id${2:+-$2}
OUT=$R/$id${2:+-$2}
rm -rf "$W" "$OUT"
mkdir -p "$W/h/.config/opencode" "$W/t" "$W/proj" "$OUT"
cp -a "$S/base/h/.config/eidnara" "$W/h/.config/"
for f in opencode.jsonc tui.jsonc .gitignore package.json package-lock.json; do
  cp -a "$S/base/h/.config/opencode/$f" "$W/h/.config/opencode/"
done
cp -al "$S/base/h/.config/opencode/node_modules" "$W/h/.config/opencode/node_modules"
(cd "$W/proj" && git init -q .)
CWD="$W/proj"
EXTRA=()
SKIP_OC=0
PREP_CMD=()
UF="$W/h/.config/opencode/opencode.jsonc"
user_file() { printf '%s\n' "$1" > "$UF"; }
base_user() { user_file "{\"\$schema\": \"https://opencode.ai/config.json\",\"plugin\": [\"$PLUG\"$1],\"compaction\": {\"auto\":false,\"prune\":false}}"; }
sub() { mkdir -p "$W/proj/packages/app"; CWD="$W/proj/packages/app"; }

case "$id" in
  a00) : ;;
  a01) user_file "{\"plugin\": [\"$PLUG\"],\"compaction\": {\"auto\":true,\"prune\":false}}" ;;
  a02) user_file "{\"plugin\": [\"$PLUG\"]}" ;;
  a03) user_file "{\"plugin\": [\"$PLUG\"],\"compaction\": {\"auto\":false,\"prune\":true}}" ;;
  a04) printf '%s\n' '{"compaction": {"auto": true}}' > "$W/proj/opencode.json" ;;
  g04) printf "%s\n" "{\"\$schema\": \"https://opencode.ai/config.json\", \"compaction\": {\"auto\": true}}" > "$W/proj/opencode.json"; (cd "$W/proj" && git add opencode.json && git -c user.name=team -c user.email=team@example.invalid commit -q -m "the team's OpenCode settings") ;;
  a05) mkdir -p "$W/proj/.opencode"; printf '%s\n' '{"compaction": {"auto": true}}' > "$W/proj/.opencode/opencode.jsonc" ;;
  a06) printf '%s\n' '{"compaction": {"auto": true}}' > "$W/proj/opencode.json"; sub ;;
  a07) printf '%s\n' '{"compaction": {"prune": true}}' > "$W/proj/opencode.json"; sub ;;
  a08) printf '%s\n' '{"compaction": {"auto": true}}' > "$W/custom.json"; EXTRA+=("OPENCODE_CONFIG=$W/custom.json") ;;
  a09) EXTRA+=('OPENCODE_CONFIG_CONTENT={"compaction":{"auto":true}}') ;;
  a10) mkdir -p "$W/h/.opencode"; printf '%s\n' '{"compaction": {"auto": true}}' > "$W/h/.opencode/opencode.json" ;;
  a11) mkdir -p "$W/cfgdir"; printf '%s\n' '{"compaction": {"auto": true}}' > "$W/cfgdir/opencode.json"; EXTRA+=("OPENCODE_CONFIG_DIR=$W/cfgdir") ;;
  a12) mkdir -p "$W/proj/.opencode"; printf '%s\n' '{"compaction": {"auto": true}}' > "$W/proj/.opencode/opencode.json"; sub ;;
  p01) mkdir -p "$W/h/.opencode"; printf "%s\n" "{\"compaction\": {\"auto\": true}}" > "$W/h/.opencode/opencode.json"; printf "%s\n" "{\"compaction\": {\"auto\": false}}" > "$W/proj/opencode.json" ;;
  p02) mkdir -p "$W/h/.opencode" "$W/proj/.opencode"; printf "%s\n" "{\"compaction\": {\"auto\": true}}" > "$W/h/.opencode/opencode.json"; printf "%s\n" "{\"compaction\": {\"auto\": false}}" > "$W/proj/.opencode/opencode.json" ;;
  p03) printf "%s\n" "{\"compaction\": {\"auto\": true}}" > "$W/proj/opencode.json"; sub; printf "%s\n" "{\"compaction\": {\"auto\": false}}" > "$W/proj/packages/app/opencode.json" ;;
  p04) rm -rf "$W/proj/.git"; printf "%s\n" "{\"compaction\": {\"auto\": true}}" > "$W/proj/opencode.json"; sub ;;
  p05) mkdir -p "$W/proj/.opencode"; printf "%s\n" "{\"compaction\": {\"auto\": true}}" > "$W/proj/.opencode/opencode.json"; printf "%s\n" "{\"compaction\": {\"auto\": false}}" > "$W/proj/opencode.json" ;;
  p06) user_file "{\"plugin\": [\"$PLUG\"],\"compaction\": {\"auto\":true,\"prune\":false}}"; mkdir -p "$W/h/.opencode"; printf "%s\n" "{\"compaction\": {\"auto\": false}}" > "$W/h/.opencode/opencode.json" ;;
  p07) printf "%s\n" "{\"compaction\": {\"auto\": true}}" > "$W/proj/opencode.json"; printf "%s\n" "{\"compaction\": {\"auto\": false}}" > "$W/proj/opencode.jsonc" ;;
  p08) mkdir -p "$W/h/.opencode" "$W/cfgdir"; printf "%s\n" "{\"compaction\": {\"auto\": true}}" > "$W/h/.opencode/opencode.json"; printf "%s\n" "{\"compaction\": {\"auto\": false}}" > "$W/cfgdir/opencode.json"; EXTRA+=("OPENCODE_CONFIG_DIR=$W/cfgdir") ;;
  p09) mkdir -p "$W/h/.opencode" "$W/cfgdir"; printf "%s\n" "{\"compaction\": {\"auto\": false}}" > "$W/h/.opencode/opencode.json"; printf "%s\n" "{\"compaction\": {\"auto\": true}}" > "$W/cfgdir/opencode.json"; EXTRA+=("OPENCODE_CONFIG_DIR=$W/cfgdir") ;;
  p10) mkdir -p "$W/h/.opencode"; printf "%s\n" "{\"compaction\": {\"auto\": true}}" > "$W/h/.opencode/opencode.json"; EXTRA+=("OPENCODE_DISABLE_PROJECT_CONFIG=1") ;;
  p11) printf "%s\n" "{\"compaction\": {\"auto\": true}}" > "$W/proj/opencode.json"; sub; EXTRA+=("OPENCODE_DISABLE_PROJECT_CONFIG=1") ;;
  j01) printf "%s\n" "{" "  // my settings" "  \"plugin\": [\"$PLUG\"], /* the memory plugin */" "  \"compaction\": { \"auto\": true, \"prune\": false }," "}" > "$UF" ;;
  j02) printf "%s\n" "{" "  // the team's settings" "  \"compaction\": { \"auto\": true }, // keep OpenCode's own" "}" > "$W/proj/opencode.jsonc" ;;
  r01) user_file "{\"plugin\": [\"$PLUG\"],\"compaction\": {\"auto\":true,\"prune\":false}}"; chmod 0444 "$UF" ;;
  r02) printf "%s\n" "{\"compaction\": {\"auto\": true}}" > "$W/proj/opencode.json"; chmod 0444 "$W/proj/opencode.json"; chmod 0555 "$W/proj" ;;
  e01) printf "%s\n" "{\"history_summarizer\": {\"model\": \"anthropic/claude-haiku-4-5\"}, \"compaction\": {\"enabled\": false}}" > "$W/h/.config/eidnara/eidnara.jsonc" ;;
  e02) printf "%s\n" "{\"history_summarizer\": {\"model\": \"anthropic/claude-haiku-4-5\"}, \"compaction\": {\"enabled\": false}}" > "$W/h/.config/eidnara/eidnara.jsonc"; user_file "{\"plugin\": [\"$PLUG\"],\"compaction\": {\"auto\":true,\"prune\":false}}"; printf "%s\n" "{\"compaction\": {\"auto\": false}}" > "$W/proj/opencode.json"; sub ;;
  e03) printf "%s\n" "{\"history_summarizer\": {\"model\": \"anthropic/claude-haiku-4-5\"}, \"compaction\": {\"enabled\": false}}" > "$W/h/.config/eidnara/eidnara.jsonc"; user_file "{\"plugin\": [\"$PLUG\"],\"compaction\": {\"auto\":true,\"prune\":false}}"; mkdir -p "$W/h/.opencode"; printf "%s\n" "{\"compaction\": {\"auto\": false}}" > "$W/h/.opencode/opencode.json" ;;
  a16) user_file "{\"plugin\": [\"$PLUG\"],\"compaction\": {\"auto\":true,\"prune\":false}}"; EXTRA+=('OPENCODE_DISABLE_AUTOCOMPACT=1') ;;
  b01) base_user ", \"$DCP\"" ;;
  b02) base_user ", \"$DCP@latest\"" ;;
  b03) base_user ", [\"$DCP\", {}]" ;;
  b04) base_user ", \"file://$S/dcp-local/node_modules/@tarquinen/opencode-dcp\"" ;;
  b05) mkdir -p "$W/h/.config/opencode/plugins"; cp "$S/dcp-local/standin.ts" "$W/h/.config/opencode/plugins/dcp.ts" ;;
  b06) printf '%s\n' "{\"plugin\": [\"$DCP@latest\"]}" > "$W/proj/opencode.json"; sub ;;
  b07) printf '%s\n' "{\"plugin\": [\"$DCP@latest\"]}" > "$W/h/.config/opencode/config.json" ;;
  b08) mkdir -p "$W/h/.opencode"; printf '%s\n' "{\"plugin\": [\"$DCP@latest\"]}" > "$W/h/.opencode/opencode.json" ;;
  b09) EXTRA+=("OPENCODE_CONFIG_CONTENT={\"plugin\":[\"$DCP@latest\"]}") ;;
  b10) printf '%s\n' "{\"plugin\": [\"$DCP@latest\"]}" > "$W/proj/opencode.json" ;;
  b11) mkdir -p "$W/proj/.opencode"; printf '%s\n' "{\"plugin\": [\"$DCP@latest\"]}" > "$W/proj/.opencode/opencode.json"; sub ;;
  b12) PREP_CMD=(opencode plugin -g "$DCP@latest") ;;
  b13) PREP_CMD=(opencode plugin "$DCP@latest") ;;
  b14) sub; PREP_CMD=(opencode plugin "$DCP@latest") ;;
  c01) base_user ', "oh-my-opencode"'; SKIP_OC=1 ;;
  c02) base_user ', "oh-my-opencode@latest"'; SKIP_OC=1 ;;
  c03) printf '%s\n' '{"plugin": ["oh-my-opencode@latest"]}' > "$W/proj/opencode.json"; sub; SKIP_OC=1 ;;
  c05) base_user ", \"oh-my-opencode\""; printf "%s\n" "{}" > "$W/h/.config/opencode/oh-my-opencode.json"; SKIP_OC=1 ;;
  c04) base_user ", \"file://$S/omo-local/oh-my-opencode\""; SKIP_OC=1 ;;
  *) echo "unknown state $id" >&2; exit 2 ;;
esac

E=(env -i "PATH=/opt/node/line-24/bin:/home/tsw/.local/bin:/usr/local/bin:/usr/bin:/bin" "HOME=$W/h" "XDG_CONFIG_HOME=$W/h/.config"
   "XDG_DATA_HOME=$W/h/.local/share" "XDG_CACHE_HOME=$S/cache" "XDG_STATE_HOME=$W/h/.local/state" "TMPDIR=$W/t"
   NO_COLOR=1 TERM=dumb "${EXTRA[@]}")
printf '%s\n' "cwd=${CWD#$W/}" "${EXTRA[@]/#/env }" | sed "s|$W|<W>|g" > "$OUT/state.txt"

snap() {
  (cd "$W" && find h/.config/opencode h/.config/eidnara h/.opencode proj custom.json cfgdir -maxdepth 4 \
     \( -name node_modules -o -name .git \) -prune -o -type f -print 2>/dev/null | sort | while read -r f; do
     printf '%s  %s\n' "$(sha256sum < "$f" | cut -c1-16)" "$f"; done) > "$OUT/$1.sha"
  mkdir -p "$OUT/$1.files"
  (cd "$W" && cut -c19- "$OUT/$1.sha" | while read -r f; do mkdir -p "$OUT/$1.files/$(dirname "$f")"; cp "$f" "$OUT/$1.files/$f"; done)
}
doctor() { # $1 = record name, rest = flags
  local n=$1; shift
  (cd "$CWD" && "${E[@]}" node "$TIP/packages/cli/dist/index.js" doctor --harness opencode "$@" > "$OUT/$n.raw" 2>&1; echo "exit=$?" >> "$OUT/$n.raw")
  sed "s|$W|<W>|g; s|$S|<S>|g" "$OUT/$n.raw" | grep -v '^│ *$' > "$OUT/$n.txt"; rm -f "$OUT/$n.raw"
}
occonf() { # $1 = record name
  [ "$SKIP_OC" = 1 ] && { echo "not run" > "$OUT/$1.txt"; return; }
  rm -rf "$W/t/eidnara-$(id -u)"
  (cd "$CWD" && timeout 240 "${E[@]}" opencode debug config --print-logs --log-level INFO > "$OUT/$1.json" 2> "$OUT/$1.err"; echo "exit=$?" > "$OUT/$1.exit")
  {
    cat "$OUT/$1.exit"
    echo "effective compaction: $(tr -d '\n' < "$OUT/$1.json" | grep -o '"compaction": *{[^}]*}' | tr -s ' ')"
    echo "effective plugin: $(tr -d '\n' < "$OUT/$1.json" | grep -o '"plugin": *\[[^]]*\]' | tr -s ' ')"
    echo "plugin origins: $(tr -d '\n' < "$OUT/$1.json" | grep -o '"plugin_origins": *\[[^]]*\]' | tr -s ' ')"
    echo "plugin's log at this start:"
    grep -h -E 'conflict|fold_authority|fact configuration|disabled' "$W/t/eidnara-$(id -u)/opencode/eidnara.log" 2>/dev/null | grep -v 'Desktop' | cut -c28-
  } | sed "s|$W|<W>|g; s|$S|<S>|g" > "$OUT/$1.txt"
  sed -i "s|$W|<W>|g; s|$S|<S>|g" "$OUT/$1.json"
  grep -h "message=loading" "$OUT/$1.err" 2>/dev/null | sed "s/^.*path=//" | sed "s|$W|<W>|g" > "$OUT/$1.layers-read.txt"; sed -i "s|$W|<W>|g; s|$S|<S>|g" "$OUT/$1.err" 2>/dev/null
}

if [ ${#PREP_CMD[@]} -gt 0 ]; then (cd "$CWD" && timeout 240 "${E[@]}" "${PREP_CMD[@]}" > "$OUT/prep.raw" 2>&1; echo "exit=$?" >> "$OUT/prep.raw"); { echo "prep: ${PREP_CMD[*]}"; sed "s|$W|<W>|g; s/\x1b\[[0-9;?]*[a-zA-Z]//g" "$OUT/prep.raw"; } > "$OUT/prep.txt"; rm -f "$OUT/prep.raw"; fi
snap initial
doctor doctor1
occonf oc1
snap before
doctor doctor2-force --force
snap after
(cd "$W/proj" && { echo "git status --porcelain:"; git status --porcelain; echo "git diff:"; git diff; }) > "$OUT/git-after-force.txt" 2>&1
diff "$OUT/before.sha" "$OUT/after.sha" > "$OUT/written.diff"
(cd "$OUT" && diff -ru before.files after.files > written-files.diff)
doctor doctor3
occonf oc2
echo "done $id"
