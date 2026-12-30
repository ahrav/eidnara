#!/bin/bash
# neighbour.sh ask <root> <outdir> | rows <root dir> <outfile>: the workspace that was never touched (zeta).
# ask: its Finds and Reads through the gateway, read-only, under four bindings, the daemon running.
# rows: with the daemon stopped, every row of every table of the two stores that names the neighbour (its markers,
# its session ids, its folder, its two scope digests and its unmapped root's digest), from a copy of the files.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
mode="$1"
if [ "$mode" = ask ]; then
  root="$2"; out="$3"; mkdir -p "$out"; dir="$SCR/w/zeta/app"
  printf '%s\n' '{"find_read":{"query":"zorna zornb zornc zornd"}}' '{"find_read":{"query":"zorne zornf zorng zornh"}}' '{"find_read":{"query":"zornua zornub"}}' '{"find_read":{"query":"kesha keshb keshc keshd keshua keshub vlam"}}' > "$out/zeta-queries.jsonl"
  for who in pat newt; do
    gw "$root" "$(jq -cn --arg pr "$who" --arg d "$dir" '{versions:[1,2],workspace:"zeta",principal:$pr,host_session:"hs-1",sources:["memory"],operations:["find","read"],directory:$d,existing_project:true}')" "$out/zeta-queries.jsonl" > "$out/zeta-mapped-$who.out" 2>&1
    gw "$root" "$(jq -cn --arg pr "$who" '{versions:[1,2],workspace:"tenant-zeta",principal:$pr,host_session:"hs-1",sources:["memory"],operations:["find","read"]}')" "$out/zeta-queries.jsonl" > "$out/zeta-unmapped-$who.out" 2>&1
  done
  cat "$out"/zeta-mapped-*.out "$out"/zeta-unmapped-*.out | sha256sum | cut -d ' ' -f 1
else
  dir="$2"; outfile="$3"; tmp="$(mktemp -d "$SCR/nb.XXXXXX")"
  tokens='zorn|zmain1|zlate1|w/zeta/app|a6dabfc3017c50856e04c61762c0f221db19dba7ea1150e04f711f1ed3b91cfe|3aaf47f3a6ed225fdc1fb99a8bd2b593912bfc7d8360e91115e706197110a501|93cdf5755679f8700eefeaff0ca1b546d895b796d6a91d44abc5c08661199ec9'
  : > "$outfile"
  for db in eidnara/context/store.db eidnara/context/kernel/kernel.sqlite; do
    cp "$dir/$db" "$tmp/db"; for side in -wal -shm; do [ -f "$dir/$db$side" ] && cp "$dir/$db$side" "$tmp/db$side"; done
    for t in $(sqlite3 "$tmp/db" "select name from sqlite_master where type='table' and name not like 'sqlite_%' order by name"); do
      sqlite3 "$tmp/db" "select * from \"$t\"" 2>/dev/null | grep -aE "$tokens" | LC_ALL=C sort | sed "s|^|$db:$t\t|" >> "$outfile"
    done
    rm -f "$tmp"/db*
  done
  rmdir "$tmp"
  printf '%s rows, sha256 %s\n' "$(wc -l < "$outfile")" "$(sha256sum < "$outfile" | cut -d ' ' -f 1)"
fi
