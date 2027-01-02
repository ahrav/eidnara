#!/usr/bin/env bash
# project-link.sh <room>: a mapped Bind whose project's own file is a link with a missing target, on both builds.
room=${1:?room}
here=$(dirname "$0")
for who in 1 2; do
  p="$room/proj$who"; mkdir -p "$p"
  if [ "$who" = 1 ]; then bin="$room/c1/build/payload/bin/eidnara-host"; label="release 1"; else bin=/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host; label="the tip"; fi
  c="$room/c$who"
  env -i PATH=/usr/bin:/bin HOME="$c/home" XDG_CONFIG_HOME="$c/config" XDG_DATA_HOME="$c/data" "$bin" gateway --seed "{\"workspace\":\"ws-p\",\"directory\":\"$p\",\"existing_project\":true,\"write\":{\"put\":{\"name\":\"proj-$(date -u +%H%M%S)\",\"memory\":{\"category\":\"FACT\",\"summary\":\"the lighthouse turns at dusk\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}" > /dev/null 2>&1
  bind="{\"bind\":{\"request_id\":\"b-1\",\"versions\":[1],\"workspace\":\"ws-p\",\"principal\":\"reference-client\",\"host_session\":\"s-1\",\"sources\":[\"memory\"],\"operations\":[\"find\",\"read\"],\"directory\":\"$p\",\"existing_project\":true}}"
  say() { echo "$label, $1: $("$here/ask.sh" "$who" "$bind" lighthouse | grep '^find' | sed 's/"key":"mem_[0-9a-f]*"/"key":"mem_…"/g')"; }
  rm -rf "${p:?}/.eidnara"; say "no project file"
  mkdir -p "$p/.eidnara"; ln -s "$p/.eidnara/not-there.jsonc" "$p/.eidnara/eidnara.jsonc"; say "the project's own file is a link whose target is missing"
  rm -f "$p/.eidnara/eidnara.jsonc"; printf '{ "memory": { "enabled": false } }\n' > "$p/.eidnara/eidnara.jsonc"; say "the project's own file turns memory off"
  rm -f "$p/.eidnara/eidnara.jsonc"; say "no project file again"
done
