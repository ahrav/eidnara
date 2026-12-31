#!/bin/bash
# byhand.sh LABEL BIN ORG_A ORG_B
# The README's walk of the contract ("To see Bind, Find and Read answer, write one test memory and run the reference
# client"), taken by two organizations on ONE data root and ONE daemon. Both send the same lines: the workspace `ws-1`,
# the note name `first`, the reference client's principal and host session. ORG_A and ORG_B are the values of
# EIDNARA_ORGANIZATION in the launches of the two, or "-" for a launch that names none.
# BIN is a debug-profile eidnara-host; the daemon is started with a development payload, as the tree's tests start one.
set -u
label="$1"; bin="$2"; orga="$3"; orgb="$4"
S=/data/tsw/tmp/h443.hxwF8f
W="$S/bh/$label"
rm -rf "$W"
mkdir -p "$W/payload/bin" "$W/home" "$W/config"
mkdir -m 700 "$W/data"
printf '#dev-binary-bytes' > "$W/payload/bin/tool"
chmod 700 "$W/payload/bin/tool"
printf 'dev notices' > "$W/payload/notices.txt"
base=(env -i "XDG_DATA_HOME=$W/data" "XDG_CONFIG_HOME=$W/config" "HOME=$W/home" EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1)
as() {
  local org="$1"
  shift
  if [ "$org" = "-" ]; then
    "${base[@]}" "$@"
  else
    "${base[@]}" "EIDNARA_ORGANIZATION=$org" "$@"
  fi
}
statement() {
  printf '{"workspace":"ws-1","existing_project":false,"write":{"put":{"name":"first","memory":{"category":"FACT","summary":"%s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' "$1"
}
echo "## build: $(sha256sum "$bin" | cut -c1-16) $bin"
echo "## organizations: A=$orga B=$orgb; data root $W/data"
echo "## host start"
"${base[@]}" "$bin" start --payload-dir "$W/payload"
echo "exit=$?"
touch "$W/data/eidnara/portable-seeding.marker"
echo "## A seeds the note first (sent again while the store starts)"
for try in $(seq 1 60); do
  out=$(as "$orga" "$bin" gateway --seed "$(statement 'acme: the harbor opens at six')" 2>&1)
  status=$?
  case "$out" in
    *store_starting*) sleep 1 ;;
    *) break ;;
  esac
done
echo "$out"
echo "exit=$status tries=$try"
echo "## B seeds the note first, with its own text"
as "$orgb" "$bin" gateway --seed "$(statement 'globex: the harbor opens at nine')" 2>&1
echo "exit=$?"
echo "## A runs the reference client: ws-1 harbor"
as "$orga" "$S/bin/reference_client" ws-1 harbor "$bin" gateway 2>&1
echo "exit=$?"
echo "## B runs the reference client: ws-1 harbor"
as "$orgb" "$S/bin/reference_client" ws-1 harbor "$bin" gateway 2>&1
echo "exit=$?"
echo "## host stop"
"${base[@]}" "$bin" stop
echo "exit=$?"
rm -rf "$W/data" "$W/payload"
