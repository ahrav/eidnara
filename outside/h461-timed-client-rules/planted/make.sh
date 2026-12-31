#!/bin/sh
# Makes the planted client from the tree it stands in: a copy of the contract crate and of the example client_filter,
# each with this directory's patch, which adds the faults that `H461_FAULT` names and changes nothing where the
# variable names none. Run from anywhere in the checkout; the copies are not tracked.
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../../.." && pwd)"
rm -rf "$here/contract" "$here/filter/src"
cp -r "$root/crates/portable-contract" "$here/contract"
mkdir -p "$here/filter/src"
cp "$root/crates/portable-conformance/examples/client_filter.rs" "$here/filter/src/main.rs"
git -C "$root" apply -p1 --directory="${here#"$root"/}/contract" "$here/contract.patch"
git -C "$root" apply -p1 --directory="${here#"$root"/}/filter/src" "$here/filter.patch"
# Two path packages of one name and version cannot share a lock file, so the copy gets a version of its own.
sed -i 's|^version = "0.1.0"|version = "0.1.461"|' "$here/contract/Cargo.toml"
