#!/usr/bin/env bash
# seat h458: seedbig.sh: a release root $S/kq with 10,000 memories in the workspace ws-big and 10 in ws-small, written with the seeding statement
export ROOT=kq; . /data/tsw/tmp/h458.eGXHmV/envr.sh
mkdir -m 700 "$XDG_DATA_HOME"; startr; touch "$XDG_DATA_HOME/eidnara/portable-seeding.marker"
for i in $(seq 1 10); do hostr gateway --seed "{\"workspace\":\"ws-small\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"s$i\",\"memory\":{\"category\":\"RULE\",\"summary\":\"pier $i is closed at night\",\"rationale\":\"\",\"source_kind\":\"user\",\"lineage\":\"eidnara_memory\"}}}}" >/dev/null 2>&1; done
for i in $(seq 1 10000); do hostr gateway --seed "{\"workspace\":\"ws-big\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"m$i\",\"memory\":{\"category\":\"RULE\",\"summary\":\"crate $i goes to shed $((i % 97))\",\"rationale\":\"\",\"source_kind\":\"user\",\"lineage\":\"eidnara_memory\"}}}}" >/dev/null 2>&1
  [ "$i" = 1000 ] && date -u +"1000 at %H:%M:%S"; done
date -u +"done at %H:%M:%S"; sqlite3 -readonly "$(KR)" "select scope_id, count(*) from decisions group by scope_id; select count(*) from commit_log;"
