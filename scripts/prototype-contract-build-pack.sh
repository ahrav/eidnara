#!/usr/bin/env bash
# Prototype of outside seat h61 (campaign eid-1): the build and the packing of the pinned build of contract
# release 1 with the changes that the seat's measurement supports, and the sums of its parts.
#
# usage: scripts/prototype-contract-build-pack.sh OUT_FILE
#
# It builds `eidnara-host` and the reference client on the route that ticket #1354 names (cargo zigbuild for
# x86_64-unknown-linux-gnu.2.28 with zig 0.15.2 and cargo-zigbuild 0.24.1), strips both, writes a payload
# manifest that lists the launcher alone, packs one tar.xz, pads it with xz stream padding to a multiple of five
# bytes and writes it to OUT_FILE as unpadded base32 on one line. The archive's layout is this prototype's own:
# build/payload-manifest.json, build/payload/bin/eidnara-host and build/reference_client, which
# `BuildProvider::from_build_file` reads with the launcher build/payload/bin/eidnara-host and the payload
# directory build.
#
# The three changes on the build, each measured on the seat's host (the seat's finding holds the sums):
#
# - The cargo home is remapped to /cargo in both binaries. Without the remap `eidnara-host` holds the builder's
#   cargo home 773 times, and both binaries change with it.
# - SOURCE_DATE_EPOCH is set, and zig's cache is a directory made new for the build. mimalloc's options.c holds
#   __DATE__ and __TIME__, zig keeps the compiled object in its cache, and so `eidnara-host` followed the second
#   in which its cache first compiled that file: another cache directory, another cargo home (whose path is part
#   of the cache's key) and a second user's environment each gave another binary. clang takes both macros from
#   SOURCE_DATE_EPOCH, and a new cache holds no object compiled without it.
# - The archive is a function of its three files: its entries are sorted by name and carry one time, owner 0 and
#   group 0 by number and the modes set here, and xz runs with one thread. The packing second, the packing user,
#   the umask, the order of the staged entries and xz's thread count each changed the plain archive.
#
# With them the script's two parties on that host, this seat and a second user made under its scratch directory,
# gave one file. Another machine, CPU, glibc, xz or tar was not tried.
set -euo pipefail

out_file=${1:?usage: prototype-contract-build-pack.sh OUT_FILE}
target=x86_64-unknown-linux-gnu
root=$(git rev-parse --show-toplevel 2>/dev/null || pwd)

fail() {
  echo "prototype-contract-build-pack: $1" >&2
  exit 1
}

[ "$(zig version)" = 0.15.2 ] || fail "zig $(zig version) is not 0.15.2"
[ "$(cargo-zigbuild --version)" = "cargo-zigbuild 0.24.1" ] || fail "$(cargo-zigbuild --version) is not 0.24.1"

cargo_home=${CARGO_HOME:-$HOME/.cargo}
cache=$(mktemp -d)
stage=$(mktemp -d)
trap 'rm -rf "$stage" "$cache"' EXIT
build() {
  (cd "$root" && RUSTFLAGS="--remap-path-prefix=$cargo_home=/cargo" SOURCE_DATE_EPOCH=0 \
    XDG_CACHE_HOME="$cache" CARGO_INCREMENTAL=0 \
    cargo zigbuild --release --locked --target "$target.2.28" "$@")
}
build -p daemon --bin eidnara-host
build -p portable-conformance --example reference_client
built="${CARGO_TARGET_DIR:-$root/target}/$target/release"

mkdir -p "$stage/build/payload/bin"
launcher="$stage/build/payload/bin/eidnara-host"
client="$stage/build/reference_client"
cp "$built/eidnara-host" "$launcher"
cp "$built/examples/reference_client" "$client"
strip "$launcher" "$client"

# The launcher takes the contract's digest with one trailing newline stripped, and names the lock's digest itself.
contract_sha=$(head -c -1 "$root/release/host-release.json" | sha256sum | cut -d' ' -f1)
lock_sha=$("$launcher" input-lock-digest)
version=$("$launcher" --version | sed -E 's/^eidnara-host ([^ ]+) .*/\1/')
size=$(stat -c %s "$launcher")
sha=$(sha256sum "$launcher" | cut -d' ' -f1)
printf '%s\n' "{\"schema\":\"eidnara.payload-manifest/v1\",\"release\":{\"id\":\"eidnara-host-release\",\"version\":\"$version\"},\"release_contract_sha256\":\"$contract_sha\",\"production_inputs_lock_sha256\":\"$lock_sha\",\"mode\":\"production\",\"package\":{\"name\":\"@eidnara/host-linux-x64-gnu\",\"version\":\"$version\",\"target\":\"linux-x64-gnu\"},\"platform_floor\":{\"kernel_min\":\"4.18\",\"glibc_min\":\"2.28\",\"procfs_self_fd_exec\":true},\"local_embeddings\":\"certified_cpu\",\"launcher\":\"payload/bin/eidnara-host\",\"files\":[{\"path\":\"payload/bin/eidnara-host\",\"type\":\"file\",\"size\":$size,\"mode\":\"755\",\"sha256\":\"$sha\"}]}" > "$stage/build/payload-manifest.json"

find "$stage/build" -type d -exec chmod 755 {} +
chmod 755 "$launcher" "$client"
chmod 644 "$stage/build/payload-manifest.json"
archive="$stage/build.tar.xz"
tar -cf - --sort=name --mtime='@0' --owner=0 --group=0 --numeric-owner --format=ustar -C "$stage" build |
  xz -c -T1 > "$archive"

# xz stream padding is a multiple of four zero bytes; 4 * (length mod 5) of them make the length a multiple of 5.
length=$(stat -c %s "$archive")
pad=$((4 * (length % 5)))
if [ "$pad" -gt 0 ]; then head -c "$pad" /dev/zero >> "$archive"; fi
xz -t "$archive"
base32 -w0 "$archive" > "$out_file"
if grep -q '=' "$out_file"; then fail "the text holds a padding character"; fi

echo "host_sha256=$sha"
echo "host_bytes=$size"
echo "client_sha256=$(sha256sum "$client" | cut -d' ' -f1)"
echo "client_bytes=$(stat -c %s "$client")"
echo "archive_bytes=$(stat -c %s "$archive")"
echo "text_bytes=$(stat -c %s "$out_file")"
echo "text_sha256=$(sha256sum "$out_file" | cut -d' ' -f1)"
echo "tools: $(xz --version | head -1); $(tar --version | head -1)"
