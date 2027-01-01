#!/bin/bash
# the repository's gates at the seat's head, as .github/workflows/ci.yml runs them, and the two test targets that the change touches
cd /data/tsw/checkout || exit 1
S=/data/tsw/tmp/h497.eRKXCT
L=/home/tsw/research/outside/gates.log
: > "$L"
step() { name="$1"; shift; echo "== $name: $*" >> "$L"; "$@" > "$S/gate-$name.log" 2>&1; echo "exit=$? ($name)" >> "$L"; tail -4 "$S/gate-$name.log" | cut -c1-240 >> "$L"; }
step fmt cargo fmt --all -- --check
step markers scripts/forbid-comment-markers.sh
step literals scripts/forbid-tool-literals.sh
step clippy cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
step doc env RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked
step nodefault cargo check --workspace --no-default-features --locked
step storage cargo check -p storage --no-default-features --locked
step bins cargo check --locked --bins
step lifecycle env TMPDIR="$S" cargo test --release --locked -p daemon --all-features --test workspace_lifecycle
step kernel env TMPDIR="$S" cargo test --release --locked -p kernel --all-features
echo done >> "$L"
