# Seat h375: the cases of part 2 on a build of the default branch's tip 225fe36e0c (gateway and daemon).
# Run as: bash cases-tip.sh <case>...   Each case has a project directory and a query word of its own.
. /data/tsw/tmp/h375.Hpt5ex/env.sh
. "$S/run2/rt.sh"
ROOT=${ROOT2:-$S/tip/data}
GW=/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host
CFG=$S/home/.config/eidnara/eidnara.jsonc
OP=op-h375

# put <tag> <dir> <name> <summary> [source_kind] [extra members of the statement, with a leading comma]
put() { seed "$1" '{"workspace":"ws-1","directory":"'"$2"'","existing_project":true'"$6"',"write":{"put":{"name":"'"$3"'","memory":{"category":"FACT","summary":"'"$4"'","rationale":"","source_kind":"'"${5:-assistant}"'","lineage":"eidnara_memory"}}}}'; }
correct() { seed "$1" '{"workspace":"ws-1","directory":"'"$2"'","existing_project":true'"$7"',"write":{"correct":{"predecessor":{"object_id":"'"$3"'","revision":'"$4"'},"memory":{"category":"FACT","summary":"'"$5"'","rationale":"","source_kind":"'"${6:-assistant}"'","lineage":"eidnara_memory"}}}}'; }
retire() { seed "$1" '{"workspace":"ws-1","directory":"'"$2"'","existing_project":true,"write":{"retire":{"memory":{"object_id":"'"$3"'","revision":'"$4"'}}}}'; }
id() { jq -r .object_id "$OUT/$1.seed"; }
rev() { jq -r .revision "$OUT/$1.seed"; }
# ws <tag> <subcommand and its arguments>: one operator's command of `eidnara-host workspace`; keeps what it printed.
ws() {
  local tag=$1; shift
  run "$GW" workspace "$@" > "$OUT/$tag.ws" 2> "$OUT/$tag.ws.err"
  echo "[$tag] workspace $1 exit=$? stdout: $(cat "$OUT/$tag.ws") stderr: $(cat "$OUT/$tag.ws.err")"
}

t0() { # nothing between the halves
  local D=${P:-$S/p}/t0; mkdir -p "$D"
  put t0.put "$D" t0 "the harbor t0alpha opens at six"
  half t0.first "${ST:-$S/state}/t0.json" "$D" t0alpha
  cat "${ST:-$S/state}/t0.json"; echo
  half t0.second "${ST:-$S/state}/t0.json" "$D" t0alpha
}

t1() { # corrected once
  local D=${P:-$S/p}/t1; mkdir -p "$D"
  put t1.put "$D" t1 "the quay crane t1bravo lifts forty tons"
  half t1.first "${ST:-$S/state}/t1.json" "$D" t1bravo
  correct t1.correct "$D" "$(id t1.put)" "$(rev t1.put)" "the quay crane t1bravo lifts sixty tons"
  half t1.second "${ST:-$S/state}/t1.json" "$D" t1bravo
}

t4() { # retired and written anew by the user, and a fresh start beside the resumed one
  local D=${P:-$S/p}/t4; mkdir -p "$D"
  put t4.put "$D" t4 "the tide table t4charlie is printed on Monday"
  half t4.first "${ST:-$S/state}/t4.json" "$D" t4charlie
  retire t4.retire "$D" "$(id t4.put)" "$(rev t4.put)"
  put t4.put2 "$D" t4b "the tide table t4charlie is printed on Friday" user
  half t4.second "${ST:-$S/state}/t4.json" "$D" t4charlie
  half t4.fresh-first "${ST:-$S/state}/t4-fresh.json" "$D" t4charlie
  cat "${ST:-$S/state}/t4-fresh.json"; echo
  half t4.fresh-second "${ST:-$S/state}/t4-fresh.json" "$D" t4charlie
}

t5a() { # erased by the operator; no other record holds the word
  local D=${P:-$S/p}/t5a; mkdir -p "$D"
  put t5a.put "$D" t5a "the lock gate t5adelta closes at dusk"
  half t5a.first "${ST:-$S/state}/t5a.json" "$D" t5adelta
  ws t5a.erase erase-record --workspace any --directory "$D" --key "$(id t5a.put)" --operator "$OP"
  half t5a.second "${ST:-$S/state}/t5a.json" "$D" t5adelta
}

t5b() { # corrected, then the correction erased by the id that the correction printed
  local D=${P:-$S/p}/t5b; mkdir -p "$D"
  put t5b.put "$D" t5b "the lock gate t5becho closes at dusk"
  half t5b.first "${ST:-$S/state}/t5b.json" "$D" t5becho
  correct t5b.correct "$D" "$(id t5b.put)" "$(rev t5b.put)" "the lock gate t5becho closes at noon"
  ws t5b.erase erase-record --workspace any --directory "$D" --key "$(id t5b.correct)" --operator "$OP"
  half t5b.second "${ST:-$S/state}/t5b.json" "$D" t5becho
}

t6() { # the project's memory deleted
  local D=${P:-$S/p}/t6; mkdir -p "$D"
  put t6.put "$D" t6 "the beacon t6foxtrot flashes green"
  half t6.first "${ST:-$S/state}/t6.json" "$D" t6foxtrot
  ws t6.show1 show --workspace any --directory "$D"
  ws t6.delete delete-memory --workspace any --directory "$D" --operator "$OP"
  ws t6.show2 show --workspace any --directory "$D"
  half t6.second "${ST:-$S/state}/t6.json" "$D" t6foxtrot
}

t7() { # memory turned off in the user's file between the halves, then on again
  local D=${P:-$S/p}/t7; mkdir -p "$D" "$(dirname "$CFG")"
  put t7.put "$D" t7 "the slipway t7golf is closed for repair"
  half t7.first "${ST:-$S/state}/t7.json" "$D" t7golf
  printf '{ "memory": { "enabled": false } }\n' > "$CFG"
  half t7.second-off "${ST:-$S/state}/t7.json" "$D" t7golf
  rm "$CFG"
  half t7.third-on "${ST:-$S/state}/t7.json" "$D" t7golf
}

t8a() { # a record of the whole workspace; the second half under a person's name
  local D=${P:-$S/p}/t8a; mkdir -p "$D"
  put t8a.put "$D" t8a "the chandler t8ahotel opens on Sunday"
  half t8a.first "${ST:-$S/state}/t8a.json" "$D" t8ahotel
  half t8a.second-alice --principal alice "${ST:-$S/state}/t8a.json" "$D" t8ahotel
}

t8b() { # a record of alice's own; the second half under no name, under bob's, under alice's
  local D=${P:-$S/p}/t8b; mkdir -p "$D"
  put t8b.put "$D" t8b "alice keeps the key of locker t8bindia" user ',"author":"alice","own":true'
  half t8b.first-noname "${ST:-$S/state}/t8b-noname.json" "$D" t8bindia
  half t8b.first-alice --principal alice "${ST:-$S/state}/t8b.json" "$D" t8bindia
  cat "${ST:-$S/state}/t8b.json"; echo
  half t8b.second-noname "${ST:-$S/state}/t8b.json" "$D" t8bindia
  half t8b.second-bob --principal bob "${ST:-$S/state}/t8b.json" "$D" t8bindia
  half t8b.second-alice --principal alice "${ST:-$S/state}/t8b.json" "$D" t8bindia
}

t8c() { # alice's own record and a record of the workspace hold one word; alice's task resumed under no name
  local D=${P:-$S/p}/t8c; mkdir -p "$D"
  put t8c.shared "$D" t8cs "the locker room t8cjuliet is cleaned on Tuesday" user
  put t8c.own "$D" t8co "alice hides the spare key behind t8cjuliet" user ',"author":"alice","own":true'
  half t8c.first-alice --principal alice "${ST:-$S/state}/t8c.json" "$D" t8cjuliet
  cat "${ST:-$S/state}/t8c.json"; echo
  half t8c.second-noname "${ST:-$S/state}/t8c.json" "$D" t8cjuliet
  half t8c.second-bob --principal bob "${ST:-$S/state}/t8c.json" "$D" t8cjuliet
}

t9() { # the daemon stopped and started between the halves; the second half at once behind the start
  local D=${P:-$S/p}/t9; mkdir -p "$D"
  put t9.put "$D" t9 "the buoy t9kilo marks the wreck"
  half t9.first "${ST:-$S/state}/t9.json" "$D" t9kilo
  run "$GW" stop > "$OUT/t9.stop" 2>&1; echo "[t9] stop: $(cut -c1-120 "$OUT/t9.stop")"
  run "$GW" start < /dev/null > "$OUT/t9.start" 2>&1; echo "[t9] start: $(cut -c1-120 "$OUT/t9.start")"
  half t9.second "${ST:-$S/state}/t9.json" "$D" t9kilo
  half t9.again "${ST:-$S/state}/t9.json" "$D" t9kilo
}

t15() { # the workspace archived between the halves, then restored
  local D=${P:-$S/p}/t15; mkdir -p "$D"
  put t15.put "$D" t15 "the ferry t15lima sails at nine"
  half t15.first "${ST:-$S/state}/t15.json" "$D" t15lima
  ws t15.archive archive --workspace any --directory "$D" --operator "$OP"
  half t15.second-archived "${ST:-$S/state}/t15.json" "$D" t15lima
  ws t15.restore restore --workspace any --directory "$D" --operator "$OP"
  half t15.third-restored "${ST:-$S/state}/t15.json" "$D" t15lima
}

t17() { # the second half through the other build's gateway program, under the same data root
  local D=${P:-$S/p}/t17; mkdir -p "$D"
  put t17.put "$D" t17 "the crane t17mike is painted red"
  half t17.first "${ST:-$S/state}/t17.json" "$D" t17mike
  local tip=$GW
  GW=$contract/build/payload/bin/eidnara-host
  half t17.second-pinned-gateway "${ST:-$S/state}/t17.json" "$D" t17mike
  grep '^{"event"' "$OUT/t17.second-pinned-gateway.err" | head -3
  GW=$tip
}

w1() { # how often the first start of the task behind `start` is not served: five plain restarts, five with a copy put back
  local D=${P:-$S/p}/t0 i
  run "$GW" stop > /dev/null 2>&1
  rm -rf "$S/tip-context-copy"; cp -a "$ROOT/eidnara/context" "$S/tip-context-copy"
  run "$GW" start < /dev/null > /dev/null 2>&1
  for i in 1 2 3 4 5; do
    run "$GW" stop > /dev/null 2>&1; run "$GW" start < /dev/null > /dev/null 2>&1
    half w1t.plain$i "${ST:-$S/state}/t0.json" "$D" t0alpha | grep -E 'exit=|gateway log'
  done
  for i in 1 2 3 4 5; do
    run "$GW" stop > /dev/null 2>&1
    rm -rf "$ROOT/eidnara/context"; cp -a "$S/tip-context-copy" "$ROOT/eidnara/context"
    run "$GW" start < /dev/null > /dev/null 2>&1
    half w1t.copy$i "${ST:-$S/state}/t0.json" "$D" t0alpha | grep -E 'exit=|gateway log'
    half w1t.copy$i-again "${ST:-$S/state}/t0.json" "$D" t0alpha | grep -E 'exit=|gateway log'
  done
}

t1b() { # corrected once, and corrected five times, each on a record of its own
  local D=${P:-$S/p}/t1b n prev; mkdir -p "$D"
  put t1b.put "$D" t1b "the quay crane t1bnovember lifts forty tons"
  half t1b.first "${ST:-$S/state}/t1b.json" "$D" t1bnovember
  correct t1b.correct "$D" "$(id t1b.put)" "$(rev t1b.put)" "the quay crane t1bnovember lifts sixty tons"
  half t1b.second "${ST:-$S/state}/t1b.json" "$D" t1bnovember
  put t1b.put5 "$D" t1b5 "the pilot boat t1boscar leaves at hour 0"
  half t1b.first5 "${ST:-$S/state}/t1b5.json" "$D" t1boscar
  prev=t1b.put5
  for n in 1 2 3 4 5; do correct t1b.correct5-$n "$D" "$(id $prev)" "$(rev $prev)" "the pilot boat t1boscar leaves at hour $n"; prev=t1b.correct5-$n; done
  half t1b.second5 "${ST:-$S/state}/t1b5.json" "$D" t1boscar
}

for c in "$@"; do echo "=== $c"; "$c"; done
