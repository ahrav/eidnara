#!/usr/bin/env bash
# The outside seat h448, part 2 for version 2: ordinary mistakes in the steps that version 2 adds, one a directory, in
# two shared-case files of the tree as they stand: W, shared-case-2-second-harness-write.json (a `write` and its second
# send; step n stands on line n + 4), and E, shared-case-3-fresh-run-behind-an-end.json (a `reach` and an `end`). Each
# is loaded and run by the suite on the scripted provider that serves a `write`.
# usage: mistakes-v2.sh <author-run> <fixtures-version-2 directory> <work directory> <records directory>
set -u
A=$1; DIR=$2; WORK=$3; REC=$4
W=shared-case-2-second-harness-write.json; E=shared-case-3-fresh-run-behind-an-end.json
rm -rf "$WORK"; mkdir -p "$WORK" "$REC"
printf 'id\tmistake\tverdict\tnames the file\tline and column\tstep\tnames the wrong word\tnames the right word\tbytes\twords\n' > "$REC/table.tsv"

# mk <id> <W or E file>: a directory of the mistake with that file in it; prints the file's path
mk() { mkdir -p "$WORK/$1"; cp "$DIR/$2" "$WORK/$1/$2"; NAME=$2; printf '%s' "$WORK/$1/$2"; }

# one <id> <the mistake> <the wrong word> <the right word>
one() {
  local id=$1 what=$2 wrong=$3 right=$4 dir="$WORK/$1" out code verdict words entry
  entry=$(ls "$dir" | head -1)
  out=$("$A" "$dir" write 2>&1); code=$?
  { printf '%s\n' "$out"; echo "exit=$code"; } | sed "s|$WORK/||g" > "$REC/$id.txt"
  case $code in
    3) verdict=refused; words=$(printf '%s\n' "$out" | sed -n 's/^REFUSED\t//p');;
    0|1) verdict=taken; words=$(printf '%s\n' "$out" | grep '^CASE' | cut -f3 | tr '\n' ' ');;
    *) verdict="exit $code"; words=$out;;
  esac
  words=$(printf '%s' "$words" | sed "s|$WORK/||g" | tr '\n\t' '  ')
  local f=n l=n s=n w=- r=-
  case $words in *"$entry"*) f=y;; esac
  printf '%s' "$words" | grep -qE 'line [0-9]+ column [0-9]+' && l=y
  printf '%s' "$words" | grep -qE "[Ss]teps? [0-9]+" && s=y
  if [ -n "$wrong" ]; then w=n; case $words in *"$wrong"*) w=y;; esac; fi
  if [ -n "$right" ]; then r=n; case $words in *"$right"*) r=y;; esac; fi
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$id" "$what" "$verdict" "$f" "$l" "$s" "$w" "$r" "${#words}" "$words" >> "$REC/table.tsv"
}

f=$(mk w00-as-it-stands $W); one w00-as-it-stands 'W as it stands in the tree' '' ''
f=$(mk w01-write-id-misspelled $W); sed -i '10s/"write_id"/"writeid"/' "$f"; one w01-write-id-misspelled 'the member write_id written writeid' 'writeid' 'write_id'
f=$(mk w02-no-write-id $W); sed -i '10s/"write_id": "shared-case-2-correction", //' "$f"; one w02-no-write-id 'a write with no write_id' '' 'write_id'
f=$(mk w03-bind-asks-no-write $W); sed -i '8s/\["find", "read", "write"\]/["find", "read"]/' "$f"; one w03-bind-asks-no-write 'the Bind of the writing gateway does not ask write' 'second' 'write'
f=$(mk w04-write-on-the-other-gateway $W); sed -i '10s/"gateway": "second"/"gateway": "host"/' "$f"; one w04-write-on-the-other-gateway 'the write sent on the gateway whose Bind asks no write' 'host' 'write'
f=$(mk w05-again-of-no-write $W); sed -i '11s/"again": "correction"/"again": "corection"/' "$f"; one w05-again-of-no-write 'again names a write that no step names (corection)' 'corection' 'correction'
f=$(mk w06-first-write-unnamed $W); sed -i '10s/"name": "correction", //' "$f"; one w06-first-write-unnamed 'the first write has no name, and again names it' 'correction' 'name'
f=$(mk w07-form-misspelled $W); sed -i '10s/{"correct":/{"corect":/' "$f"; one w07-form-misspelled 'the form correct written corect' 'corect' 'correct'
f=$(mk w08-content-without-rationale $W); sed -i '10s/, "rationale": "a second harness recorded the correction"//' "$f"; one w08-content-without-rationale 'the content of the write has no rationale' '' 'rationale'
f=$(mk w09-written-of-nothing $W); sed -i '10s/"expect": {"written": {"memory": "template"}}/"expect": {"written": {}}/' "$f"; one w09-written-of-nothing 'the write expects written and names no memory' '' 'memory'
f=$(mk w10-written-of-an-unstated-memory $W); sed -i '10s/"expect": {"written": {"memory": "template"}}/"expect": {"written": {"memory": "templat"}}/' "$f"; one w10-written-of-an-unstated-memory 'the write expects written of a memory no step states (templat)' 'templat' 'template'
f=$(mk w11-key-of-an-unstated-memory $W); sed -i '10s/"key": {"first": "template"}/"key": {"first": "templat"}/' "$f"; one w11-key-of-an-unstated-memory 'the write corrects a memory no step states (templat)' 'templat' 'template'
f=$(mk w12-source-misspelled $W); sed -i '10s/"source": "memory", "write_id"/"source": "memroy", "write_id"/' "$f"; one w12-source-misspelled 'the write names the source memroy' 'memroy' 'memory'
f=$(mk w13-no-deadline $W); sed -i '10s/"deadline_ms": 5000, //' "$f"; one w13-no-deadline 'a write with no deadline_ms' '' 'deadline_ms'
f=$(mk w14-version-1-with-a-write $W); sed -i '8s/"versions": \[2\]/"versions": [1]/' "$f"; one w14-version-1-with-a-write 'the writing gateway binds version 1' '1' '2'
f=$(mk w15-content-at-the-old-pair $W); sed -i '12s/"outcome": "changed"/"outcome": "content"/' "$f"; one w15-content-at-the-old-pair 'the Read behind the write expects content at the first pair' 'content' 'changed'
f=$(mk w16-expect-misspelled $W); sed -i '10s/"expect": {"written":/"expect": {"writen":/' "$f"; one w16-expect-misspelled 'the expectation written spelled writen' 'writen' 'written'
f=$(mk w17-write-on-no-gateway $W); sed -i '10s/"gateway": "second", "source"/"gateway": "secnd", "source"/' "$f"; one w17-write-on-no-gateway 'the write names a gateway that no Bind names (secnd)' 'secnd' 'second'
f=$(mk w18-again-with-a-deadline $W); sed -i '11s/"again": "correction", /"again": "correction", "deadline_ms": 5000, /' "$f"; one w18-again-with-a-deadline 'the second send states a deadline of its own' 'deadline_ms' 'again'
f=$(mk w19-put-without-author $W); sed -i '5s/, "author": "alice"//' "$f"; one w19-put-without-author 'the put names no author' '' 'author'
f=$(mk w20-again-ahead-of-its-write $W); sed -i '10{h;d}; 11{G}' "$f"; one w20-again-ahead-of-its-write 'the second send one step ahead of the write it names' 'correction' ''

# E: line 7 the Bind of "run", 8 its reach, 9 to 13 a Find of the alias, 18 the end, 19 to 22 the Find behind it,
# 24 a Read behind it, 26 a Read that states the name "missing", 28 the reach behind the end.
f=$(mk e00-as-it-stands $E); one e00-as-it-stands 'E as it stands in the tree' '' ''
f=$(mk e01-reach-word-misspelled $E); sed -i '8s/"expect": "reached"/"expect": "reach"/' "$f"; one e01-reach-word-misspelled 'a reach expects reach, not reached' 'reach' 'reached'
f=$(mk e02-reach-without-workspace $E); sed -i '8s/{"source": "shared", "workspace": "team"}/{"source": "shared"}/' "$f"; one e02-reach-without-workspace 'an entry of a reach names no workspace' '' 'workspace'
f=$(mk e03-reach-of-an-unstated-workspace $E); sed -i '8s/"workspace": "team"/"workspace": "taem"/' "$f"; one e03-reach-of-an-unstated-workspace 'a reach names a workspace no step states (taem)' 'taem' 'team'
f=$(mk e04-reach-of-another-alias $E); sed -i '8s/"source": "shared"/"source": "shard"/' "$f"; one e04-reach-of-another-alias 'a reach maps the alias shard, and the calls ask shared' 'shard' 'shared'
f=$(mk e05-bind-asks-no-reach $E); sed -i '7s/\["find", "read", "reach", "end"\]/["find", "read", "end"]/' "$f"; one e05-bind-asks-no-reach 'the Bind of the reaching gateway does not ask reach' 'run' 'reach'
f=$(mk e06-no-reach $E); sed -i '8d' "$f"; one e06-no-reach 'the reach left out, the Find of the alias expects a result' 'shared' 'reach'
f=$(mk e07-end-word-misspelled $E); sed -i '18s/"expect": "ended"/"expect": "end"/' "$f"; one e07-end-word-misspelled 'an end expects end, not ended' 'end' 'ended'
f=$(mk e08-end-of-another-alias $E); sed -i '18s/"source": "shared"/"source": "shard"/' "$f"; one e08-end-of-another-alias 'the end names the alias shard' 'shard' 'shared'
f=$(mk e09-bind-asks-no-end $E); sed -i '7s/\["find", "read", "reach", "end"\]/["find", "read", "reach"]/' "$f"; one e09-bind-asks-no-end 'the Bind of the ending gateway does not ask end' 'run' 'end'
f=$(mk e10-complete-behind-the-end $E); sed -i '21s/"outcome": "denied"/"outcome": "complete", "freshness": "current"/' "$f"; one e10-complete-behind-the-end 'the Find behind the end expects the alias complete' 'complete' 'denied'
f=$(mk e11-content-behind-the-end $E); sed -i '24s/"expect": {.*/"expect": {"outcome": "content", "memory": "pump"}}},/' "$f"; one e11-content-behind-the-end 'a Read behind the end expects content' 'content' 'denied'
f=$(mk e12-equal-to-no-call $E); sed -i '24s/"equal_to": "denied"/"equal_to": "deneid"/' "$f"; one e12-equal-to-no-call 'equal_to names a call that no step names (deneid)' 'deneid' 'denied'
f=$(mk e13-one-name-for-two-calls $E); sed -i '26s/"name": "missing"/"name": "denied"/' "$f"; one e13-one-name-for-two-calls 'two Reads state the name denied' 'denied' 'missing'
f=$(mk e14-reached-behind-the-end $E); sed -i '28s/"expect": "denied"/"expect": "reached"/' "$f"; one e14-reached-behind-the-end 'the reach behind the end expects reached' 'reached' 'denied'
f=$(mk e15-bind-asks-no-alias $E); sed -i '7s/"sources": \["memory", "shared"\]/"sources": ["memory"]/' "$f"; one e15-bind-asks-no-alias 'the Bind of the reaching gateway asks memory alone' 'shared' 'sources'
f=$(mk e16-version-1-with-a-reach $E); sed -i '7s/"versions": \[2\]/"versions": [1]/' "$f"; one e16-version-1-with-a-reach 'the reaching gateway binds version 1' '1' '2'
f=$(mk e17-end-on-another-gateway $E); sed -i '18s/"gateway": "run"/"gateway": "granted"/' "$f"; one e17-end-on-another-gateway 'the end sent on the gateway that keeps the grant' 'granted' 'run'
f=$(mk e18-end-on-no-gateway $E); sed -i '18s/"gateway": "run"/"gateway": "rnu"/' "$f"; one e18-end-on-no-gateway 'the end names a gateway that no Bind names (rnu)' 'rnu' 'run'
f=$(mk e19-reach-on-no-gateway $E); sed -i '8s/"gateway": "run"/"gateway": "rnu"/' "$f"; one e19-reach-on-no-gateway 'the reach names a gateway that no Bind names (rnu)' 'rnu' 'run'
echo "$(($(wc -l < "$REC/table.tsv") - 1)) rows"
