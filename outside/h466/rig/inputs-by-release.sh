#!/usr/bin/env bash
# inputs-by-release.sh: the eight locked inputs of a payload, taken from the repository's own release on GitHub and
# checked against the lock, by the driver's road of 19:45 UTC on 31 December (seat h466). It asks GitHub alone.
# With `check` as its argument it only compares what the release holds with the entries that stand in
# target/host-inputs; without it, it copies each input there under its sha256.
set -u
S=/data/tsw/tmp/h466.Y7dddt
R=$S/release
cd $R || exit 1
tag=eidnara-2026.12.29
[ -s eidnara-host-linux-x64-gnu-0.1.0.tgz ] || gh release download $tag --repo ahrav/eidnara --pattern eidnara-host-linux-x64-gnu-0.1.0.tgz --pattern SHA256SUMS || { echo "the release's files did not come"; exit 1; }
sha256sum -c --ignore-missing SHA256SUMS || { echo "the tarball's sum differs"; exit 1; }
rm -rf unpacked && mkdir unpacked && tar -xzf eidnara-host-linux-x64-gnu-0.1.0.tgz -C unpacked
root=$(dirname "$(find unpacked -type d -name payload | head -1)")
lock=/data/tsw/checkout/release/production-inputs.lock.json
ok=0; n=0
for key in bundle_manifest config corpus model_onnx ort_runtime special_tokens_map tokenizer tokenizer_config; do
  n=$((n+1))
  want=$(jq -r ".inputs.$key.sha256" $lock); path=$(jq -r ".inputs.$key.payload_path" $lock)
  have=$(sha256sum "$root/$path" 2>/dev/null | cut -d ' ' -f 1)
  cache=/data/tsw/checkout/target/host-inputs/$want
  if [ "$have" = "$want" ]; then
    ok=$((ok+1))
    if [ "${1:-}" = check ]; then
      [ -f "$cache" ] && cmp -s "$root/$path" "$cache" && echo "$key: the release's file has the lock's sha256 and equals the cache's entry" || echo "$key: the release's file has the lock's sha256; the cache holds no equal entry"
    else
      mkdir -p /data/tsw/checkout/target/host-inputs && cp "$root/$path" "$cache" && echo "$key: copied under its sha256"
    fi
  else
    echo "$key: the release's file reads ${have:-nothing} and the lock $want"
  fi
done
echo "$ok of $n inputs of the release match the lock"
