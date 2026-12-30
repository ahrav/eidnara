#!/bin/bash
# run.sh <tag> <ending> once|restart: one life and its afterlife on a copy of the base snapshot ($SCR/snap/base).
#   1. the copy is started with the first holder's repository at the project path
#   2. the first holder is ended: none | retire | erase | delete | sessiondelete | delete+sessiondelete
#   3. `restart` stops and starts the daemon behind the ending
#   4. the project directory is removed and another repository stands at the same path
#   5. the second holder asks everything and writes under the old names (second.sh), the neighbour is asked (read-only)
#   6. the daemon is stopped; the data root is searched for the first holder's markers; the neighbour's rows are dumped
# What is kept: $SCR/ans/<tag>/ (answers, counts, the scan, the ending's log). The copy of the root is deleted.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
tag="$1"; ending="$2"; when="$3"; root="$tag"
dir="$SCR/w/acme/app"; un=tenant-acme; keys="$SCR/life/b0-acme/keys.tsv"; OP=op-h310
out="$SCR/ans/$tag"; rm -rf "$out"; mkdir -p "$out"; log="$out/ending.log"; : > "$log"
[ -d "$SCR/w/acme/app.first" ] && { echo "the first holder's repository is not at its path" >&2; exit 1; }
rm -rf "$SCR/$root"; cp -a "$SCR/snap/base" "$SCR/$root"
hstart "$root"; sleep 1
mapped="$(jq -cn --arg d "$dir" '{workspace:"acme",directory:$d,existing_project:true}')"
plain="$(jq -cn --arg w "$un" '{workspace:$w,existing_project:false}')"
say() { printf '%s\n' "$*" >> "$log"; }
run() { say "\$ eidnara-host $*"; host "$root" "$@" >> "$log" 2>&1; local code=$?; say "exit=$code"; return $code; }
until_done() { local i; for i in 1 2 3 4 5 6 7 8; do if run "$@"; then return 0; fi; sleep 3; done; return 1; }
end_retire() {
  while IFS=$'\t' read -r road n place key rev; do
    if [ "$place" = mapped ]; then target="$mapped"; else target="$plain"; fi
    st="$(jq -cn --argjson target "$target" --arg k "$key" --argjson r "$rev" --arg road "$road" '$target + {write:{retire:{memory:{object_id:$k,revision:$r}}}} + (if $road == "b" then {author:"pat", own:true} else {} end)')"
    say "retire $road$n $place: $(seed "$root" "$st")"
  done < "$keys"
}
end_erase() {
  while IFS=$'\t' read -r road n place key rev; do
    args=(workspace erase-record --key "$key" --operator "$OP")
    if [ "$place" = mapped ]; then args+=(--workspace any --directory "$dir"); else args+=(--workspace "$un"); fi
    [ "$road" = b ] && args+=(--principal pat)
    until_done "${args[@]}" < /dev/null
  done < "$keys"
}
end_delete() { until_done workspace delete-memory --workspace any --directory "$dir" --operator "$OP"; until_done workspace delete-memory --workspace "$un" --operator "$OP"; }
end_sessiondelete() { for s in main1 late1; do say "session.delete $s: $(wire "$root" "$dir" pi "$s" '{"method":"session.delete"}' | cut -c1-300)"; done; }
case "$ending" in
  none) say "no act: the first holder is gone, nothing was told to the product" ;;
  retire) end_retire ;;
  erase) end_erase ;;
  delete) end_delete ;;
  sessiondelete) end_sessiondelete ;;
  delete+sessiondelete) end_delete; end_sessiondelete ;;
  *) echo "unknown ending $ending" >&2; exit 1 ;;
esac
if [ "$when" = restart ]; then hstop "$root"; hstart "$root"; sleep 1; say "restarted"; fi
if [ "${H310_RETURN:-0}" = 1 ]; then
  # the first holder returns: its repository stays at the path, and its own session files are opened again
  "$TOOLS/return.sh" "$root" "$tag" acme "$dir" kesh > "$out/second.log" 2>&1
  echo "neighbour answers: $("$TOOLS/neighbour.sh" ask "$root" "$out")" > "$out/neighbour.txt"
  sleep 1; hstop "$root"
  "$TOOLS/scan.sh" "$SCR/$root" kesh > "$out/scan.tsv"
  echo "neighbour rows: $("$TOOLS/neighbour.sh" rows "$SCR/$root" "$out/zeta-rows.txt")" >> "$out/neighbour.txt"
  rm -rf "$SCR/$root"
  echo "$tag ($ending, $when, the first holder returns): done"; cat "$out/return.txt" "$out/neighbour.txt"
  exit 0
fi
# another repository at the same path
mv "$dir" "$SCR/w/acme/app.first"; cp -a "$SCR/w/acme/app.second" "$dir"
"$TOOLS/second.sh" "$root" "$tag" acme "$dir" "$un" kesh vlam > "$out/second.log" 2>&1
"$TOOLS/count.sh" "$tag" kesh vlam > "$out/counts.tsv"
echo "neighbour answers: $("$TOOLS/neighbour.sh" ask "$root" "$out")" > "$out/neighbour.txt"
sleep 1; hstop "$root"
"$TOOLS/scan.sh" "$SCR/$root" kesh > "$out/scan.tsv"
# the gateway's own session ids (gw- and 64 hexadecimal digits) that the two stores hold, and the session ids of the lineage table
{ echo "gateway session ids in the stores: $(grep -aohE "gw-[0-9a-f]{64}" "$SCR/$root/eidnara/context/store.db" "$SCR/$root/eidnara/context/kernel/kernel.sqlite" | sort -u | wc -l)"; echo "sessions of the lineage table: $(sqlite3 "$SCR/$root/eidnara/context/store.db" "select group_concat(session_id, ' ') from (select session_id from transform_session_roots order by session_id)" 2>&1)"; echo "command ledger rows by session: $(sqlite3 "$SCR/$root/eidnara/context/store.db" "select group_concat(identity_scope || ':' || n, ' ') from (select identity_scope, count(*) n from facade_mutation_ledger group by 1 order by 1)" 2>&1)"; echo "notes rows by session: $(sqlite3 "$SCR/$root/eidnara/context/store.db" "select group_concat(coalesce(session_id,'-') || ':' || n, ' ') from (select session_id, count(*) n from notes group by 1 order by 1)" 2>&1)"; } > "$out/rows.txt"
echo "neighbour rows: $("$TOOLS/neighbour.sh" rows "$SCR/$root" "$out/zeta-rows.txt")" >> "$out/neighbour.txt"
rm -rf "$dir"; mv "$SCR/w/acme/app.first" "$dir"
rm -rf "$SCR/$root"
echo "$tag ($ending, $when): done"; cat "$out/neighbour.txt"
