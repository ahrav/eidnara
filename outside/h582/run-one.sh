#!/bin/bash
# Outside seat h582: one or more sessions of cases/ on a data root of its own, and a search of the data root and the
# gateway's logs for the markers of a markers file, while the daemon runs and behind its stop.
# Usage: run-one.sh <eidnara-host> <scratch dir of this run> <out dir> <markers file> <session>...
set -u
host=$1; scratch=$2; out=$3; markers=$4; shift 4
here=$(cd "$(dirname "$0")" && pwd)
root=$scratch/root; cfg=$scratch/cfg; home=$scratch/home; payload=$scratch/payload
mkdir -p "$cfg" "$home" "$payload/bin" "$out/op" "$out/logs" || exit 1
mkdir -m 700 "$root" || exit 1
printf '#dev-binary-bytes' > "$payload/bin/tool"; chmod 700 "$payload/bin/tool"; printf 'dev notices' > "$payload/notices.txt"
launch=(--payload-dir "$payload")
[ -n "${H582_PAYLOAD_DIR:-}" ] && launch=(--payload-dir "$H582_PAYLOAD_DIR" --payload-manifest-digest "$H582_PAYLOAD_DIGEST")
e() { env -i PATH=/usr/bin:/bin HOME="$home" XDG_CONFIG_HOME="$cfg" XDG_DATA_HOME="$root" "$@"; }
e EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 "$host" start "${launch[@]}" < /dev/null > "$out/op/start.out" 2> "$out/op/start.err" || exit 1
for s in "$@"; do "$here/drive.sh" "$host" "$root" "$cfg" "$home" "$here/cases/$s.tsv" "$out/$s"; cp "$out/$s.gateway.stderr" "$out/logs/"; done
"$here/scan.sh" "$markers" "$root" "$out/logs" | sed "s|$scratch/||g; s|$out/||g" > "$out/scan-while-the-daemon-runs.tsv"
e "$host" stop > "$out/op/stop.out" 2> "$out/op/stop.err"
"$here/scan.sh" "$markers" "$root" "$out/logs" | sed "s|$scratch/||g; s|$out/||g" > "$out/scan-behind-the-stop.tsv"
for s in "$@"; do cat "$out/$s.table.tsv"; done | sed "s|$root|<data root>|g" > "$out/table.tsv"
wc -l < "$out/table.tsv"
