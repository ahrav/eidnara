#!/usr/bin/env bash
# runs.sh: what a reader of release 1's README and wire page meets at the tip, run on two builds side by side.
# Build 1 is the pinned build of release 1, unpacked from release/contract-build-linux-x64-gnu.tar.xz.b32 by the
# README's block. Build 2 is a build of the tip's source, its payload made by the README's Install block with the
# eight locked inputs taken from the release eidnara-2026.12.29. Each runs under a data root, a home and a
# configuration directory of the seat's own, in an environment that holds nothing else. Both daemons run already.
# usage: runs.sh <room>     (<room>/c1 and <room>/c2 hold build, data, home and config of each)
set -u
room=${1:?room}
tip=/data/tsw/checkout/packages/host-linux-x64-gnu
bin() { if [ "$1" = 1 ]; then echo "$room/c1/build/payload/bin/eidnara-host"; else echo "$tip/payload/bin/eidnara-host"; fi; }
pay() { if [ "$1" = 1 ]; then echo "$room/c1/build"; else echo "$tip"; fi; }
name() { if [ "$1" = 1 ]; then echo "release 1"; else echo "the tip"; fi; }
under() { c=$1; shift; env -i PATH=/usr/bin:/bin HOME="$c/home" XDG_CONFIG_HOME="$c/config" XDG_DATA_HOME="$c/data" "$@"; }
host() { who=$1; shift; under "$room/c$who" "$(bin "$who")" "$@"; }
# The reference client of release 1's build, through the gateway of the build named, with one query.
client() { under "$room/c$1" "$room/c1/build/reference_client" "$2" "$3" "$(bin "$1")" gateway 2>&1; }
found() {
  out=$(client "$1" "$2" "$3"); code=$?
  if echo "$out" | grep -q '"results":\[{'; then echo "finds the memory (exit $code)"
  elif echo "$out" | grep -q 'named no result'; then echo "reference_client: the Find named no result (exit $code); the source reports $(echo "$out" | grep -o '"outcome":"[a-z]*","freshness":"[a-z]*"' | head -1)"
  else echo "$(echo "$out" | grep -v '"event"' | tail -1 | cut -c1-160) (exit $code)"; fi
}
seed() { host "$1" gateway --seed "{\"workspace\":\"$2\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"$3\",\"memory\":{\"category\":\"FACT\",\"summary\":\"$4\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}" 2>&1 | tail -1; }

echo "## 0. the builds"
for who in 1 2; do echo "$(name $who): $(host $who --version | tr '\n' ' ')"; touch "$room/c$who/data/eidnara/portable-seeding.marker"; done
run=$(date -u +%H%M%S)
for who in 1 2; do echo "$(name $who), seeded: $(seed $who ws-r "first-$run" 'the ferry leaves at seven')"; done

echo "## 1 to 3. the user's file and the memory that a gateway's binding reaches"
for who in 1 2; do host $who restart < /dev/null > /dev/null; done; sleep 2
file() { echo "$room/c$1/config/eidnara/eidnara.jsonc"; }
for who in 1 2; do mkdir -p "$room/c$who/config/eidnara"; rm -f "$(file $who)"; echo "no file, $(name $who): $(found $who ws-r ferry)"; done
for who in 1 2; do ln -s "$room/c$who/config/eidnara/not-there.jsonc" "$(file $who)"; echo "a link whose target is missing, $(name $who): $(found $who ws-r ferry)"; rm -f "$(file $who)"; done
for text in '{ "memory": { "enabled": false } }' '{ "memory.enabled": false }' '{ "Memory.Enabled": false }' '{ "enabled": false }' '{ "colour": "blue" }'; do
  for who in 1 2; do printf '%s\n' "$text" > "$(file $who)"; echo "$text, $(name $who): $(found $who ws-r ferry)"; rm -f "$(file $who)"; done
done
for who in 1 2; do echo "no file again, $(name $who): $(found $who ws-r ferry)"; done
echo "the tip's log on the link: $(grep -a 'could not be read (No such file or directory' "$room/c2/data/.eidnara-coordination/eidnara.log" | tail -1 | cut -c1-330)"

echo "## 4. a secret of a shape that the scan knows, and one of a shape that it does not"
for who in 1 2; do
  echo "$(name $who), seeded: $(seed $who ws-s "known-$run" 'the staging login is password=hunter2 for the admin')"
  echo "$(name $who), seeded: $(seed $who ws-s "unknown-$run" 'the cellar code is vx-9931-amber-lantern')"
  echo "$(name $who), read back: $(client $who ws-s staging | grep '"content"' | grep -v '"event"' | grep -o '"summary":"[^"]*"')"
  echo "$(name $who), read back: $(client $who ws-s cellar | grep '"content"' | grep -v '"event"' | grep -o '"summary":"[^"]*"')"
done

echo "## 5. a directory above the data root that its owner closed (mode 000)"
for who in 1 2; do
  w="$room/w$run-$who"; mkdir -m 755 "$w" && mkdir -m 700 "$w/p" "$w/p/data" && mkdir "$w/home" "$w/config" && chmod 000 "$w/p"
  digest=$(head -c -1 "$(pay $who)/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
  echo "$(name $who), mode before: $(stat -c %a "$w/p")"
  under "$w" env XDG_DATA_HOME="$w/p/data" "$(bin $who)" start --payload-dir "$(pay $who)" --payload-manifest-digest "$digest" < /dev/null 2> "$w/err" | grep -o '"ok":[a-z]*,"state":"[a-z]*","reason":"[a-z_]*","remediation":[a-z_"]*' | sed "s/^/$(name $who), start: /"
  sed "s|$room|<room>|; s/^/$(name $who), standard error: /" "$w/err" | head -2
  echo "$(name $who), mode after: $(stat -c %a "$w/p")"
  chmod 700 "$w/p"; under "$w" env XDG_DATA_HOME="$w/p/data" "$(bin $who)" stop < /dev/null > /dev/null 2>&1
done

echo "## 6. one memory erased"
for who in 1 2; do
  key=$(seed $who ws-e "erase-$run" 'the orchard gate code is pq-5527-willow-ember' | grep -o 'mem_[0-9a-f]*')
  echo "$(name $who), files under the data root that hold the text, before: $(grep -r -a -l 'pq-5527-willow-ember' "$room/c$who/data" | wc -l)"
  host $who workspace erase-record --workspace ws-e --key "$key" --operator h620 < /dev/null 2>&1 | head -3 | cut -c1-200 | sed "s|$room|<room>|; s/^/$(name $who): /"
  echo "$(name $who), files under the data root that hold the text, after: $(grep -r -a -l 'pq-5527-willow-ember' "$room/c$who/data" | wc -l); a Find for it: $(found $who ws-e orchard)"
done

echo "## 7. how many gateways one daemon binds at a time"
bind='{"bind":{"request_id":"b-1","versions":[1],"workspace":"ws-7","principal":"p-1","host_session":"s-3","sources":["memory"],"operations":["find","read"]}}'
for who in 1 2; do
  n=$([ $who = 1 ] && echo 7 || echo 18); d="$room/conn-$run-$who"; mkdir "$d"
  for i in $(seq 1 $n); do ( printf '%s\n' "$bind"; sleep 14 ) | host $who gateway > "$d/$i.out" 2> /dev/null & sleep 0.4; done
  sleep 9
  echo "$(name $who): $n gateways started, $(grep -l '"handle"' "$d"/*.out | wc -l) bound, $(grep -l '"refusal":"daemon_busy"' "$d"/*.out | wc -l) answered $(grep -h -o '{"request_id":"b-1","refusal":"[a-z_]*"}' "$d"/*.out | sort -u)"
  wait
done

echo "## 8. a data root whose group may write it (umask 002)"
for who in 1 2; do
  u="$room/u$run-$who"; mkdir -m 775 "$u" "$u/data" && mkdir "$u/home" "$u/config"
  digest=$(head -c -1 "$(pay $who)/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
  under "$u" "$(bin $who)" start --payload-dir "$(pay $who)" --payload-manifest-digest "$digest" < /dev/null 2> "$u/err" | grep -o '"ok":[a-z]*,"state":"[a-z]*","reason":"[a-z_]*","remediation":[a-z_"]*' | sed "s/^/$(name $who), start: /"
  sed "s|$room|<room>|; s/^/$(name $who), standard error: /" "$u/err" | head -2
  under "$u" "$(bin $who)" stop < /dev/null > /dev/null 2>&1
done

echo "## 9. a gateway of one build and a daemon of the other"
echo "the gateway of release 1 on the tip's daemon: $(under "$room/c2" "$room/c1/build/reference_client" ws-r ferry "$(bin 1)" gateway 2>&1 | grep -v '"event"' | head -1 | cut -c1-120) ... $(under "$room/c2" "$room/c1/build/reference_client" ws-r ferry "$(bin 1)" gateway 2>&1 | grep -c '"content"') content line(s)"
echo "the gateway of the tip on release 1's daemon:"
under "$room/c1" "$room/c1/build/reference_client" ws-r ferry "$(bin 2)" gateway 2>&1 | cut -c1-230 | sed 's/^/  /'
