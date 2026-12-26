#!/usr/bin/env bash
# Seat h144: a payload directory for a release build of this checkout, as `eidnara-host start --payload-dir` takes
# one: the binary, a manifest that names its sum and the two digests compiled into it, and the manifest's digest.
# The manifest's other members are those of the pinned build's. Usage, from the root of the checkout, behind
# `cargo build --release --locked -p daemon --bin eidnara-host`:
#   bash outside-h144-fields/payload.sh <new payload dir>
set -eu
OUT=${1:?usage: payload.sh <new payload dir>}
mkdir -p "$OUT/payload/bin"
cp target/release/eidnara-host "$OUT/payload/bin/eidnara-host"
chmod 755 "$OUT/payload/bin/eidnara-host"
pinned=$(mktemp -d "${TMPDIR:-/tmp}/h144-pinned.XXXXXX")
(set -o pipefail; base32 -d release/contract-build-linux-x64-gnu.tar.xz.b32 | tar -xJf - -C "$pinned" build/payload-manifest.json)
jq -c \
    --arg sha "$(sha256sum "$OUT/payload/bin/eidnara-host" | cut -d ' ' -f 1)" \
    --argjson size "$(stat -c %s "$OUT/payload/bin/eidnara-host")" \
    --arg lock "$("$OUT/payload/bin/eidnara-host" input-lock-digest)" \
    --arg release "$(head -c -1 release/host-release.json | sha256sum | cut -d ' ' -f 1)" \
    '.files[0].sha256 = $sha | .files[0].size = $size | .production_inputs_lock_sha256 = $lock | .release_contract_sha256 = $release' \
    "$pinned/build/payload-manifest.json" > "$OUT/payload-manifest.json"
rm -rf "$pinned"
head -c -1 "$OUT/payload-manifest.json" | sha256sum | cut -d ' ' -f 1 > "$OUT/digest.txt"
echo "$OUT: $(cat "$OUT/digest.txt")"
