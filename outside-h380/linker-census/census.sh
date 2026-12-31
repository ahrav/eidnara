#!/bin/sh
# The linker census of outside seat h380: which functions of each workspace crate the built eidnara-host holds.
# Run from the checkout's root. It builds the binary as the payload does, without --release, and writes into the
# directory given as its one argument: for each crate the functions that its rlib defines and those that the binary
# lacks. The rlibs are the ones that this build links, as cargo names them: another build of the tree, as the tests'
# with the feature test-support, leaves rlibs of other names beside them.
set -eu
out=$1
bin=target/debug/eidnara-host
mkdir -p "$out"
cargo build --locked -p daemon --bin eidnara-host --message-format=json 2>/dev/null |
    jq -r 'select(.reason=="compiler-artifact") | select(.target.kind | index("lib")) | .filenames[] | select(endswith(".rlib"))' \
    > "$out/rlibs.txt"
sha256sum "$bin" > "$out/binary.sha256"
# Every function symbol of the binary, demangled, closures and shims included.
nm --defined-only -C "$bin" | grep -E ' [tT] ' | sed -E 's/^[0-9a-f]+ [tT] //' | sort -u > "$out/binary-functions.txt"
for crate in daemon kernel memory_store retrieval host_runtime shm_transport portable_contract portable_gateway \
    storage context_core secret_scanner lease tokenizer cache_stability storage_types; do
    rlib=$(grep -E "/lib$crate-[0-9a-f]+\.rlib\$" "$out/rlibs.txt")
    # The crate's own functions: a path that begins with the crate's name, bare or behind an angle bracket.
    nm --defined-only -C "$rlib" 2>/dev/null | grep -E ' [tT] ' | sed -E 's/^[0-9a-f]+ [tT] //' |
        grep -E "^<?$crate::" | grep -v '{closure' | grep -v '{shim' | sort -u > "$out/$crate-functions.txt"
    comm -23 "$out/$crate-functions.txt" "$out/binary-functions.txt" > "$out/$crate-unlinked.txt"
    all=$(wc -l < "$out/$crate-functions.txt")
    unlinked=$(wc -l < "$out/$crate-unlinked.txt")
    own=$(grep -c -v ' as ' "$out/$crate-functions.txt" || true)
    own_unlinked=$(grep -c -v ' as ' "$out/$crate-unlinked.txt" || true)
    echo "$crate: $all functions, $unlinked not linked; without trait impls $own, $own_unlinked not linked"
done | tee "$out/summary.txt"
