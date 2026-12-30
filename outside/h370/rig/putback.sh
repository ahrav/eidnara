#!/bin/bash
# putback.sh <file> <workspace> <directory or -> <mode>: what a person with the README can write to bring a file of
# `workspace export` into another data root, since the build has no command that reads one (seat h370). It follows the
# README's put-back sentence: "send each memory's text in a seeding `put` under a new `name`, with the `author` and the
# `own` that it had, and with its `directory`, and `existing_project` as `true`, where the memory stood in a project".
# `host` is the shell function of the data root that receives. Modes:
#   texts  the live text of each record in one put, no author and no own (the file gives a digest, no name)
#   terms  the same, with the file's own and author terms copied as the statement's author
#   names  with the names that the person was told (NAMES: "<term>=<name> ..."), and every revision in its order: a put
#          of the first, a correct for each later one, a retire for a retired record
file=$1; ws=$2; dir=$3; mode=$4
if [ "$dir" = "-" ]; then where="\"workspace\":\"$ws\",\"existing_project\":false"; else where="\"workspace\":\"$ws\",\"directory\":\"$dir\",\"existing_project\":true"; fi
n=0; sent=0; ok=0
name_of() { for pair in $NAMES; do [ "${pair%%=*}" = "$1" ] && echo "${pair#*=}"; done; }
send() { sent=$((sent+1)); out=$(host gateway --seed "$1" 2>&1); rc=$?; [ $rc = 0 ] && ok=$((ok+1)); echo "  rc=$rc $out"; }
declare -A printed
while IFS= read -r line; do
  n=$((n+1))
  state=$(jq -r .state <<< "$line"); oid=$(jq -r .object_id <<< "$line"); replaces=$(jq -r '.replaces // ""' <<< "$line")
  own=$(jq -r '.own // ""' <<< "$line"); author=$(jq -r '.author // ""' <<< "$line")
  memory=$(jq -c '{category, summary, rationale, source_kind, lineage}' <<< "$line")
  who=""
  case $mode in
    terms) [ -n "$author" ] && who=",\"author\":\"$author\",\"own\":$([ -n "$own" ] && echo true || echo false)" ;;
    names) [ -n "$author" ] && who=",\"author\":\"$(name_of "$author")\",\"own\":$([ -n "$own" ] && echo true || echo false)" ;;
  esac
  if [ "$mode" = names ]; then
    if [ -z "$replaces" ]; then
      send "{$where$who,\"write\":{\"put\":{\"name\":\"handed-$n\",\"memory\":$memory}}}"
    else
      send "{$where$who,\"write\":{\"correct\":{\"predecessor\":${printed[$replaces]},\"memory\":$memory}}}"
    fi
    printed[$oid]=$(sed 's/^[^{]*//' <<< "$out")
    [ "$state" = retired ] && send "{$where$who,\"write\":{\"retire\":{\"memory\":${printed[$oid]}}}}"
  else
    [ "$state" = live ] && send "{$where$who,\"write\":{\"put\":{\"name\":\"handed-$n\",\"memory\":$memory}}}"
  fi
done < <(tail -n +2 "$file" | head -n -1)
echo "lines of the file read: $n; statements sent: $sent; answered with exit 0: $ok"
