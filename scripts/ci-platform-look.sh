#!/usr/bin/env bash
# For the first runs alone, and gone before this change is ready: lifts the
# x86-64 gates in the working copy of the runner, commits nothing, and runs the
# parts again, so that the run shows what stands behind the gates.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
both='any(target_arch = "x86_64", target_arch = "aarch64")'
git grep -lF 'target_arch = "x86_64"' -- crates ':!crates/shm-transport' |
  xargs sed -i "s/target_arch = \"x86_64\"/$both/g"
sed -i 's/ = Linux-x86_64 / = Linux-$(uname -m) /' packages/shm-native/package.json
sed -i 's|^const PLATFORM_PACKAGES = {|&\n    "linux-arm64": {\n        package: "@eidnara/host-linux-x64-gnu",\n        target: "linux-x64-gnu",\n        nativeTarget: "linux-aarch64",\n    },|' packages/shm-native/index.ts
sed -i 's/readers\.arch !== "x64"/readers.arch !== "x64" \&\& readers.arch !== "arm64"/' \
  packages/opencode-plugin/src/shared/host-lifecycle/bootstrap.ts
git diff --stat
status=0
for part in daemon rust addon end-to-end; do
  bash scripts/ci-platform.sh --one "$part" || { echo "behind the gates, failed: $part"; status=1; }
done
exit "$status"
