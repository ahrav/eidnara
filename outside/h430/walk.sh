#!/bin/bash
# Outside seat h430: the README's walk of the section "The contract release's pinned build", taken twice, once for
# each of two organizations that choose the same names: a data root each (w/a for acme, w/b for globex), the same
# workspace id `ws-1`, the same memory name `first`, and one word of the text that differs. Each daemon gets a
# configuration directory of its own by its environment. The walk ends both daemons and removes its directories.
here=$(cd "$(dirname "$0")" && pwd)
checkout=$(cd "$here/../.." && pwd)
S=${H430_SCRATCH:?name a scratch directory of your own in H430_SCRATCH}
build=$checkout/release/contract-build-linux-x64-gnu.tar.xz.b32
pin=$(jq -er .build.sha256 "$checkout/release/contract-release.json") && echo "$pin  $build" | sha256sum -c || exit 1
for o in a b; do
  mkdir -p "$S/w" && mkdir -m 755 "$S/w/$o" && (set -o pipefail; base32 -d "$build" | tar -xJf - -C "$S/w/$o") && mkdir -m 700 "$S/w/$o/data" || exit 1
done
host() { o=$1; shift; XDG_CONFIG_HOME="$S/w/$o/config" XDG_DATA_HOME="$S/w/$o/data" "$S/w/$o/build/payload/bin/eidnara-host" "$@"; }
for o in a b; do
  mkdir -p "$S/w/$o/config"
  digest=$(set -o pipefail; head -c -1 "$S/w/$o/build/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
  echo "== $o: start"
  host $o start --payload-dir "$S/w/$o/build" --payload-manifest-digest "$digest" < /dev/null
  echo "== $o: status"; host $o status | head -c 400; echo
  touch "$S/w/$o/data/eidnara/portable-seeding.marker"
done
hour=six
for o in a b; do
  echo "== $o: seed"
  for try in 1 2 3 4 5 6 7 8; do
    out=$(host $o gateway --seed "{\"workspace\":\"ws-1\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"first\",\"memory\":{\"category\":\"FACT\",\"summary\":\"the harbor opens at $hour\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}" 2>&1)
    echo "$out"
    case "$out" in *store_starting*) sleep 2;; *) break;; esac
  done
  hour=nine
done
for o in a b; do
  echo "== $o: reference client"
  XDG_CONFIG_HOME="$S/w/$o/config" XDG_DATA_HOME="$S/w/$o/data" "$S/w/$o/build/reference_client" ws-1 harbor "$S/w/$o/build/payload/bin/eidnara-host" gateway
  echo "exit=$?"
done
for o in a b; do
  echo "== $o: stop"; host $o stop | cut -c1-200; host $o status | cut -c1-120
done
rm -rf "$S/w"
