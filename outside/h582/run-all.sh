#!/bin/bash
# Outside seat h582: one whole run on a data root of its own. Starts the daemon of a debug build over a development
# payload (a directory with bin/tool and notices.txt, as the daemon crate's own tests make one), drives every session
# of cases/, turns memory off and archives the workspace for the two sessions that need it, reads and deletes as an
# operator, searches the data root and the gateway's logs for the markers, stops the daemon and searches once more.
# Usage: run-all.sh <eidnara-host> <scratch dir of this run> <out dir>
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
e EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 "$host" start "${launch[@]}" < /dev/null > "$out/op/start.out" 2> "$out/op/start.err" || exit 1
drive() { "$here/drive.sh" "$host" "$root" "$cfg" "$home" "$here/cases/$1.tsv" "$out/$1"; }
for s in a b c d; do drive $s; done
mkdir -p "$cfg/eidnara"; printf '{ "memory": { "enabled": false } }\n' > "$cfg/eidnara/eidnara.jsonc"
drive e
rm -f "$cfg/eidnara/eidnara.jsonc"
e "$host" workspace archive --workspace ws-a --operator op-1 > "$out/op/archive.out" 2> "$out/op/archive.err"
drive f
e "$host" workspace restore --workspace ws-a --operator op-1 > "$out/op/restore.out" 2> "$out/op/restore.err"
for s in g h i j; do drive $s; done
for w in ws-a ws-i ws-j ws-never-used; do
  e "$host" workspace show --workspace $w > "$out/op/show-$w.out" 2> "$out/op/show-$w.err"
done
e "$host" workspace delete-memory --workspace ws-never-used --operator op-1 > "$out/op/delete-ws-never-used.out" 2> "$out/op/delete-ws-never-used.err"
e "$host" workspace delete-memory --workspace ws-j --operator op-1 > "$out/op/delete-ws-j.out" 2> "$out/op/delete-ws-j.err"
drive k
mkdir -p "$cfg/eidnara"; printf '{ "memory": { "enabled": false } }\n' > "$cfg/eidnara/eidnara.jsonc"
drive l1
rm -f "$cfg/eidnara/eidnara.jsonc"
drive l2; drive l3
"$here/bisect.sh" "$host" "$root" "$cfg" "$home" "$here/record-port-1234.txt" ws-m "$out/m"
mkdir -p "$out/logs"; cp "$out"/*.gateway.stderr "$out/logs/"
cp "$root/.eidnara-coordination/eidnara.log" "$out/logs/daemon.eidnara.log"
"$here/scan.sh" "$here/markers-1.tsv" "$root" "$out/logs" | sed "s|$scratch/||g; s|$out/||g" > "$out/scan-while-the-daemon-runs.tsv"
"$here/scan.sh" "$here/markers-j.tsv" "$root" "$out/logs" | sed "s|$scratch/||g; s|$out/||g" >> "$out/scan-while-the-daemon-runs.tsv"
"$here/scan.sh" "$here/markers-l.tsv" "$root" "$out/logs" | sed "s|$scratch/||g; s|$out/||g" >> "$out/scan-while-the-daemon-runs.tsv"
e "$host" stop > "$out/op/stop.out" 2> "$out/op/stop.err"
cp "$root/.eidnara-coordination/eidnara.log" "$out/logs/daemon.eidnara.log"
"$here/scan.sh" "$here/markers-1.tsv" "$root" "$out/logs" | sed "s|$scratch/||g; s|$out/||g" > "$out/scan-behind-the-stop.tsv"
"$here/scan.sh" "$here/markers-j.tsv" "$root" "$out/logs" | sed "s|$scratch/||g; s|$out/||g" >> "$out/scan-behind-the-stop.tsv"
"$here/scan.sh" "$here/markers-l.tsv" "$root" "$out/logs" | sed "s|$scratch/||g; s|$out/||g" >> "$out/scan-behind-the-stop.tsv"
find "$root" -type f ! -name connection.json -printf '%s\t%P\n' | sort -k2 > "$out/files-of-the-data-root.tsv"
cat "$out"/[a-k].table.tsv "$out"/l[123].table.tsv "$out"/m.table.tsv | sed "s|$root|<data root>|g" > "$out/table.tsv"
wc -l < "$out/table.tsv"
