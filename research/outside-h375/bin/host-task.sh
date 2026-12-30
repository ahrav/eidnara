#!/bin/bash
# Seat h375, part 3: the published example's pattern carried by the documents alone to a pointer of the host's own.
# A host of the seat's own in the shell: its records are files of a directory, each with a key, a revision, a title,
# tags, the readers who may read it, and a body that is never sent.
#
# host-task.sh <tag> <state file> <directory of the project> <records directory> <reader> <query>
#   first start (no state file): one Find of `memory` and `host_records`, the candidates being the records that the
#   reader may read (key, revision, title and tags as fields); the first result with no label or, where each has one,
#   the first (the example's rule); a pointer of the host's own is reread through the host's own access and its
#   revision compared (the contract's sentence on `host_records`); the source, key, revision and query are saved.
#   second start: a saved pair of `memory` is read as the example reads it (this script hands it to the example);
#   a saved pair of `host_records` is reread by the host alone: no request of the contract confirms it.
# ROOT and GW come from the caller's environment.
. /data/tsw/tmp/h375.Hpt5ex/env.sh
OUT=$S/out
tag=$1; state=$2; dir=$3; records=$4; reader=$5; query=$6
say() { echo "host-task: $*" >&2; }

# The host's own access: prints the record's file where the reader may read the record of that key now.
own() { # own <key>
  local f
  for f in "$records"/*.json; do
    [ -e "$f" ] || continue
    if [ "$(jq -r .key "$f")" = "$1" ]; then
      jq -e --arg r "$reader" '.readers | index($r)' "$f" > /dev/null && echo "$f"
      return
    fi
  done
}

candidates() {
  local f
  for f in "$records"/*.json; do
    [ -e "$f" ] || continue
    jq -c --arg r "$reader" 'select(.readers | index($r)) | {source:"host_records", key, revision, fields: ([.title] + .tags)}' "$f"
  done | jq -cs .
}

find_first() { # prints the chosen result as one JSON line, or nothing
  local q=$1
  jq -cn --arg q "$q" --argjson c "$(candidates)" \
    '{find:{request_id:"f1",handle:"@H@",query:$q,sources:["memory","host_records"],limit:32,deadline_ms:5000,candidates:$c}}' > "$OUT/$tag.find.line"
  bash "$S/gw-lines.sh" "$tag.gw" '{"bind":{"request_id":"b1","versions":[1,2],"workspace":"resumed-task","principal":"'"$reader"'","host_session":"resumed-task","sources":["memory","host_records"],"operations":["find","read"],"directory":"'"$dir"'","existing_project":true}}' "$OUT/$tag.find.line" > /dev/null
  sed -n 2p "$OUT/$tag.gw.answers" > "$OUT/$tag.found"
  say "the Find answered: $(jq -c '[.results[] | [.source, .key, .revision, (.label // "no label")]]' "$OUT/$tag.found")"
  jq -c '(.results | map(select(.label == null)) | .[0]) // .results[0] // empty' "$OUT/$tag.found"
}

use_own() { # use_own <told> <key> <saved revision>: the host's reread; prints the result line or returns 1
  local f; f=$(own "$2")
  [ -n "$f" ] || return 1
  local now; now=$(jq -r .revision "$f")
  local told=$1
  [ "$now" = "$3" ] || { say "the record changed at the host; fetching its current revision"; [ "$told" = content ] && told=changed; }
  jq -c --arg t "$told" '{told:$t, source:"host_records", key, revision, content:{title, body}}' "$f"
}

if [ ! -e "$state" ]; then
  first=$(find_first "$query")
  [ -n "$first" ] || { say "the Find named no result"; exit 1; }
  if [ "$(jq -r .source <<<"$first")" = host_records ]; then
    use_own content "$(jq -r .key <<<"$first")" "$(jq -r .revision <<<"$first")" > /dev/null || { say "the record that the Find named is gone"; exit 1; }
  fi
  jq -c --arg q "$query" '{source, key, revision, query:$q}' <<<"$first" > "$state"
  say "half way; the state is in $state"
  exit 0
fi

source=$(jq -r .source "$state"); key=$(jq -r .key "$state"); revision=$(jq -r .revision "$state"); saved_query=$(jq -r .query "$state")
if [ "$source" = memory ]; then
  exec env HOME="$S/home" XDG_CONFIG_HOME="$S/home/.config" XDG_DATA_HOME="$ROOT" /data/tsw/tmp/h375.Hpt5ex/bin/resumed_task-tip --principal "$reader" "$state" "$dir" "$query" "$GW" gateway < /dev/null
fi
use_own content "$key" "$revision" && exit 0
say "the record is gone or closed to this reader; finding again"
again=$(find_first "$saved_query")
[ -n "$again" ] || { say "the Find named no result"; exit 1; }
if [ "$(jq -r .source <<<"$again")" = host_records ]; then
  use_own missing "$(jq -r .key <<<"$again")" "$(jq -r .revision <<<"$again")" && exit 0
  say "the record that the Find named is gone"; exit 1
fi
say "the Find named a memory: $(jq -c . <<<"$again"); a Read of it is the example's part"
exit 1
