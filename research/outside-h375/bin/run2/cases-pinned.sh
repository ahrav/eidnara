# Seat h375: the cases of part 2 on the pinned build of release 1 (the gateway and the daemon of contract-release-1).
# Run as: bash cases-pinned.sh <case>...   Each case has a project directory and a query word of its own.
. /data/tsw/tmp/h375.Hpt5ex/env.sh
. "$S/run2/rt.sh"
ROOT=${ROOT2:-$contract/data}
GW=$contract/build/payload/bin/eidnara-host
CFG=$S/home/.config/eidnara/eidnara.jsonc

# put <tag> <dir> <name> <summary> [source_kind]
put() { seed "$1" '{"workspace":"ws-1","directory":"'"$2"'","existing_project":true,"write":{"put":{"name":"'"$3"'","memory":{"category":"FACT","summary":"'"$4"'","rationale":"","source_kind":"'"${5:-assistant}"'","lineage":"eidnara_memory"}}}}'; }
# correct <tag> <dir> <object_id> <revision> <summary> [source_kind]
correct() { seed "$1" '{"workspace":"ws-1","directory":"'"$2"'","existing_project":true,"write":{"correct":{"predecessor":{"object_id":"'"$3"'","revision":'"$4"'},"memory":{"category":"FACT","summary":"'"$5"'","rationale":"","source_kind":"'"${6:-assistant}"'","lineage":"eidnara_memory"}}}}'; }
# retire <tag> <dir> <object_id> <revision>
retire() { seed "$1" '{"workspace":"ws-1","directory":"'"$2"'","existing_project":true,"write":{"retire":{"memory":{"object_id":"'"$3"'","revision":'"$4"'}}}}'; }
id() { jq -r .object_id "$OUT/$1.seed"; }
rev() { jq -r .revision "$OUT/$1.seed"; }

c2() { # corrected five times between the halves
  local D=${P:-$S/p}/c2; mkdir -p "$D"
  put c2.put "$D" c2 "the pilot boat c2bravo leaves at hour 0"
  half c2.first "${ST:-$S/state}/c2.json" "$D" c2bravo
  local prev=c2.put n
  for n in 1 2 3 4 5; do
    correct c2.correct$n "$D" "$(id $prev)" "$(rev $prev)" "the pilot boat c2bravo leaves at hour $n"
    prev=c2.correct$n
  done
  half c2.second "${ST:-$S/state}/c2.json" "$D" c2bravo
}

c3() { # retired, and no other record holds the query's word
  local D=${P:-$S/p}/c3; mkdir -p "$D"
  put c3.put "$D" c3 "the lock gate c3charlie closes at dusk"
  half c3.first "${ST:-$S/state}/c3.json" "$D" c3charlie
  retire c3.retire "$D" "$(id c3.put)" "$(rev c3.put)"
  half c3.second "${ST:-$S/state}/c3.json" "$D" c3charlie
}

c4() { # retired, and a new record written in its place (a new key), as the contract says a writer may do
  local D=${P:-$S/p}/c4; mkdir -p "$D"
  put c4.put "$D" c4 "the tide table c4delta is printed on Monday"
  half c4.first "${ST:-$S/state}/c4.json" "$D" c4delta
  retire c4.retire "$D" "$(id c4.put)" "$(rev c4.put)"
  put c4.put2 "$D" c4b "the tide table c4delta is printed on Friday"
  half c4.second "${ST:-$S/state}/c4.json" "$D" c4delta
}

c4u() { # the same, the replacement stated by the user (source kind user)
  local D=${P:-$S/p}/c4u; mkdir -p "$D"
  put c4u.put "$D" c4u "the tide table c4uecho is printed on Monday"
  half c4u.first "${ST:-$S/state}/c4u.json" "$D" c4uecho
  retire c4u.retire "$D" "$(id c4u.put)" "$(rev c4u.put)"
  put c4u.put2 "$D" c4ub "the tide table c4uecho is printed on Friday" user
  half c4u.second "${ST:-$S/state}/c4u.json" "$D" c4uecho
}

c5() { # retired, and another fact of the project that the user stated holds the query's word
  local D=${P:-$S/p}/c5; mkdir -p "$D"
  put c5.put "$D" c5 "the berth c5foxtrot is reserved for the ferry"
  put c5.other "$D" c5o "nobody may moor at c5foxtrot during the regatta" user
  half c5.first "${ST:-$S/state}/c5.json" "$D" c5foxtrot
  cat "${ST:-$S/state}/c5.json"; echo
  retire c5.retire "$D" "$(jq -r .key "${ST:-$S/state}/c5.json")" 1
  half c5.second "${ST:-$S/state}/c5.json" "$D" c5foxtrot
}

c7() { # memory turned off in the user's file between the halves, then on again
  local D=${P:-$S/p}/c7; mkdir -p "$D" "$(dirname "$CFG")"
  put c7.put "$D" c7 "the beacon c7golf flashes green"
  half c7.first "${ST:-$S/state}/c7.json" "$D" c7golf
  printf '{ "memory": { "enabled": false } }\n' > "$CFG"
  half c7.second-off "${ST:-$S/state}/c7.json" "$D" c7golf
  rm "$CFG"
  half c7.third-on "${ST:-$S/state}/c7.json" "$D" c7golf
}

c9() { # the daemon stopped and started between the halves; the second half at once behind the start
  local D=${P:-$S/p}/c9; mkdir -p "$D"
  put c9.put "$D" c9 "the slipway c9hotel is closed for repair"
  half c9.first "${ST:-$S/state}/c9.json" "$D" c9hotel
  run "$GW" stop > "$OUT/c9.stop" 2>&1; echo "[c9] stop: $(cut -c1-120 "$OUT/c9.stop")"
  run "$GW" start < /dev/null > "$OUT/c9.start" 2>&1; echo "[c9] start: $(cut -c1-120 "$OUT/c9.start")"
  half c9.second "${ST:-$S/state}/c9.json" "$D" c9hotel
  half c9.again "${ST:-$S/state}/c9.json" "$D" c9hotel
}

c10() { # no daemon runs at the second half
  local D=${P:-$S/p}/c10; mkdir -p "$D"
  put c10.put "$D" c10 "the chandler c10india opens on Sunday"
  half c10.first "${ST:-$S/state}/c10.json" "$D" c10india
  run "$GW" stop > "$OUT/c10.stop" 2>&1; echo "[c10] stop: $(cut -c1-120 "$OUT/c10.stop")"
  half c10.second-stopped "${ST:-$S/state}/c10.json" "$D" c10india
  grep '^{"event"' "$OUT/c10.second-stopped.err"
  run "$GW" start < /dev/null > "$OUT/c10.start" 2>&1; echo "[c10] start: $(cut -c1-120 "$OUT/c10.start")"
  sleep 2
  half c10.third "${ST:-$S/state}/c10.json" "$D" c10india
}

c11() { # the project's directory renamed between the halves
  local D=${P:-$S/p}/c11; mkdir -p "$D"
  put c11.put "$D" c11 "the buoy c11juliet marks the wreck"
  half c11.first "${ST:-$S/state}/c11.json" "$D" c11juliet
  mv "$D" "${P:-$S/p}/c11-moved"
  half c11.second-newpath "${ST:-$S/state}/c11.json" "${P:-$S/p}/c11-moved" c11juliet
  half c11.second-oldpath "${ST:-$S/state}/c11.json" "$D" c11juliet
  mkdir "$D"
  half c11.third-oldpath-again "${ST:-$S/state}/c11.json" "$D" c11juliet
}

b1() { # the README's way back: a copy of the store put back between the halves, and the record corrected anew
  local D=${P:-$S/p}/b1; mkdir -p "$D"
  put b1.put "$D" b1 "the dock b1romeo is leased to the yard"
  run "$GW" stop > "$OUT/b1.stop1" 2>&1; echo "[b1] stop: $(cut -c1-90 "$OUT/b1.stop1")"
  run "$GW" status 2>/dev/null | cut -c1-90
  cp -a "$ROOT/eidnara/context" "$S/b1-context-copy"
  run "$GW" start < /dev/null > "$OUT/b1.start1" 2>&1; echo "[b1] start: $(cut -c1-90 "$OUT/b1.start1")"
  correct b1.correctA "$D" "$(id b1.put)" 1 "the dock b1romeo is leased to the navy"
  half b1.first "${ST:-$S/state}/b1.json" "$D" b1romeo
  cat "${ST:-$S/state}/b1.json"; echo
  run "$GW" stop > "$OUT/b1.stop2" 2>&1; echo "[b1] stop: $(cut -c1-90 "$OUT/b1.stop2")"
  mv "$ROOT/eidnara/context" "$S/b1-context-later"
  cp -a "$S/b1-context-copy" "$ROOT/eidnara/context"
  run "$GW" start < /dev/null > "$OUT/b1.start2" 2>&1; echo "[b1] start: $(cut -c1-90 "$OUT/b1.start2")"
  half b1.second-copy-back "${ST:-$S/state}/b1.json" "$D" b1romeo
  correct b1.correctB "$D" "$(id b1.put)" 1 "the dock b1romeo is leased to nobody"
  half b1.third-corrected-anew "${ST:-$S/state}/b1.json" "$D" b1romeo
}

b2() { # as b1, with a wait behind the start and two more starts of the task before the record is corrected anew
  local D=${P:-$S/p}/b2; mkdir -p "$D"
  put b2.put "$D" b2 "the dock b2sierra is leased to the yard"
  run "$GW" stop > "$OUT/b2.stop1" 2>&1
  cp -a "$ROOT/eidnara/context" "$S/b2-context-copy"
  run "$GW" start < /dev/null > "$OUT/b2.start1" 2>&1
  correct b2.correctA "$D" "$(id b2.put)" 1 "the dock b2sierra is leased to the navy"
  half b2.first "${ST:-$S/state}/b2.json" "$D" b2sierra
  run "$GW" stop > "$OUT/b2.stop2" 2>&1
  mv "$ROOT/eidnara/context" "$S/b2-context-later"
  cp -a "$S/b2-context-copy" "$ROOT/eidnara/context"
  run "$GW" start < /dev/null > "$OUT/b2.start2" 2>&1; echo "[b2] start: $(cut -c1-90 "$OUT/b2.start2")"
  sleep 10
  half b2.second-10s-behind-the-start "${ST:-$S/state}/b2.json" "$D" b2sierra
  sleep 20
  half b2.second-30s-behind-the-start "${ST:-$S/state}/b2.json" "$D" b2sierra
  pinned "$contract/build/reference_client" ws-none b2sierra "$GW" gateway > "$OUT/b2.refclient.out" 2> "$OUT/b2.refclient.err"; echo "[b2] reference client (another workspace) exit=$?"
  half b2.fresh "${ST:-$S/state}/b2-fresh.json" "$D" b2sierra
  cat "${ST:-$S/state}/b2-fresh.json"; echo
}

w1() { # how often the first start of the task behind `start` is not served: five plain restarts, five with a copy put back
  local D=${P:-$S/p}/b2 i
  for i in 1 2 3 4 5; do
    run "$GW" stop > /dev/null 2>&1; run "$GW" start < /dev/null > /dev/null 2>&1
    half w1.plain$i "${ST:-$S/state}/b2-fresh.json" "$D" b2sierra | grep -E 'exit=|gateway log'
  done
  for i in 1 2 3 4 5; do
    run "$GW" stop > /dev/null 2>&1
    rm -rf "$ROOT/eidnara/context"; cp -a "$S/b2-context-copy" "$ROOT/eidnara/context"
    run "$GW" start < /dev/null > /dev/null 2>&1
    half w1.copy$i "${ST:-$S/state}/b2-fresh.json" "$D" b2sierra | grep -E 'exit=|gateway log'
    half w1.copy$i-again "${ST:-$S/state}/b2-fresh.json" "$D" b2sierra | grep -E 'exit=|gateway log'
  done
}

w2() { # how long the window of w1 lasts: starts of the task one after the other behind `start` over the put-back copy
  local D=${P:-$S/p}/b2 i n t0 t1
  for i in 1 2 3; do
    run "$GW" stop > /dev/null 2>&1
    rm -rf "$ROOT/eidnara/context"; cp -a "$S/b2-context-copy" "$ROOT/eidnara/context"
    run "$GW" start < /dev/null > /dev/null 2>&1
    t0=$(date +%s%N); n=0
    while :; do
      n=$((n + 1))
      run "$R" "${ST:-$S/state}/b2-fresh.json" "$D" b2sierra "$GW" gateway < /dev/null > "$OUT/w2.$i.$n.out" 2> "$OUT/w2.$i.$n.err"
      [ $? = 0 ] && break
      [ $n -ge 50 ] && break
    done
    t1=$(date +%s%N)
    echo "[w2.$i] served at start number $n, $(( (t1 - t0) / 1000000 )) ms behind the end of \`start\`; the starts before it: $(grep -h -o '"outcome":"[a-z_]*"' "$OUT"/w2.$i.*.err | sort | uniq -c | tr '\n' ' ')"
  done
}

for c in "$@"; do echo "=== $c"; "$c"; done
