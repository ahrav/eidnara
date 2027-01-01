#!/bin/bash
# Outside seat h582: the session n on a data root of its own: what a Find matches a reference by, a refer and a retire at
# a deadline of 1 ms, both behind a stop of the daemon under the binding, then, on the daemon started again, an
# operator's archive, export and restore of the workspace, and a search of the data root, the gateway's log and the
# exported file for the session's markers. Usage: run-n.sh <eidnara-host> <scratch dir of this run> <out dir>
set -u
host=$1; scratch=$2; out=$3
here=$(cd "$(dirname "$0")" && pwd)
root=$scratch/root; cfg=$scratch/cfg; home=$scratch/home; payload=$scratch/payload
mkdir -p "$cfg" "$home" "$payload/bin" "$out/op" || exit 1
mkdir -m 700 "$root" || exit 1
printf '#dev-binary-bytes' > "$payload/bin/tool"; chmod 700 "$payload/bin/tool"; printf 'dev notices' > "$payload/notices.txt"
# A release build takes a payload with its digest alone: H582_PAYLOAD_DIR and H582_PAYLOAD_DIGEST name one, as the
# README's block for the pinned build passes them, and the development payload is then left unused.
launch=(--payload-dir "$payload")
[ -n "${H582_PAYLOAD_DIR:-}" ] && launch=(--payload-dir "$H582_PAYLOAD_DIR" --payload-manifest-digest "$H582_PAYLOAD_DIGEST")
e() { env -i PATH=/usr/bin:/bin HOME="$home" XDG_CONFIG_HOME="$cfg" XDG_DATA_HOME="$root" "$@"; }
start() { e EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 "$host" start "${launch[@]}" < /dev/null > "$out/op/$1.out" 2> "$out/op/$1.err"; }
start start || exit 1
"$here/drive.sh" "$host" "$root" "$cfg" "$home" "$here/cases/n.tsv" "$out/n" 2> "$out/n.driver.stderr"
start start-again || exit 1
e "$host" workspace archive --workspace ws-n --operator op-1 > "$out/op/archive.out" 2> "$out/op/archive.err"
e "$host" workspace export --workspace ws-n --operator op-1 --to "$out/ws-n.export" > "$out/op/export.out" 2> "$out/op/export.err"
e "$host" workspace restore --workspace ws-n --operator op-1 > "$out/op/restore.out" 2> "$out/op/restore.err"
e "$host" stop > "$out/op/stop.out" 2> "$out/op/stop.err"
mkdir -p "$out/logs"; cp "$out/n.gateway.stderr" "$out/logs/"
"$here/scan.sh" "$here/markers-n.tsv" "$root" "$out/logs" "$out/ws-n.export" | sed "s|$scratch/||g; s|$out/||g" > "$out/scan-behind-the-stop.tsv"
sed "s|$root|<data root>|g" "$out/n.table.tsv" > "$out/table.tsv"
wc -l < "$out/table.tsv"
