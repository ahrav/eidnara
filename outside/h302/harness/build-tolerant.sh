#!/bin/bash
# Seat h302: the conformance example of releases r4 to r7 once more, with one switch in the real-build provider's
# check of an answer line: under H302_TOLERANT the line is read as the contract's own decoder reads it.
S=/data/tsw/tmp/h302.eBtHty
export CARGO_TARGET_DIR=$S/target
cd "$S/src" || exit 1
for name in "$@"; do
  commit=$(awk -v n="$name" '$1==n {print $3}' "$S/harness/versions.txt")
  git checkout -q --detach "$commit" || { echo "CHECKOUT-FAILED $name"; continue; }
  cp "$S/harness/grid.rs" crates/portable-conformance/examples/grid.rs
  awk '{print} /^\) -> Result<A, String> \{$/ && !done {print "    if std::env::var_os(\"H302_TOLERANT\").is_some() {"; print "        return decode_answer(line).ok_or_else(|| format!(\"{whose} answer does not decode\"));"; print "    }"; done=1}' crates/portable-conformance/src/decoded.rs > "$S/decoded.rs.new" && cp "$S/decoded.rs.new" crates/portable-conformance/src/decoded.rs
  git diff --stat | tail -1
  cargo build --locked -p portable-conformance --example grid > "$S/logs/build-$name-tolerant.log" 2>&1 || echo "BUILD-FAILED $name tolerant"
  cp "$CARGO_TARGET_DIR/debug/examples/grid" "$S/bin/$name/grid-tolerant"
  git diff > "$S/harness/tolerant-$name.patch"
  git checkout -q -- crates/portable-conformance/src/decoded.rs
  rm -f crates/portable-conformance/examples/grid.rs
  echo "tolerant $name built $(date -u +%T)"
done
