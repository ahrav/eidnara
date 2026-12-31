#!/bin/bash
# e2e-both.sh: eleven test files of the tree's end-to-end suite that call eidnara_memory, and the seat's two files of
# one tool-call id delivered twice, on bundles built from the branch's head and then on bundles built with
# execute.ts of the default branch. The checkout's file is put back to the head's at the end, and the bundles too.
export PATH=/opt/node/line-24/bin:$PATH
S=$(cat "$HOME/research/outside/scratch-path.txt")
F=packages/opencode-plugin/src/tools/eidnara-memory/execute.ts
FILES="memory-epoch-opencode memory-epoch-pi pi-smoke rust-native-delivery pi-rust-delivery command-run-opencode opencode-own-compaction start-directory-opencode start-directory-pi pi-emptied-project-file opencode-emptied-project-file"
build() { (cd /data/tsw/checkout && bun run --cwd packages/opencode-plugin build > /dev/null 2>&1 && bun run --cwd packages/pi-plugin build > /dev/null 2>&1; echo "bundles built: exit $?"); }
suite() {
  cd /data/tsw/checkout/packages/e2e-tests || exit 1
  for t in $FILES; do
    echo "=== $1 $t $(date -u +%H:%M:%S)"
    EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN="$S/bin/tip/direct_host_fixture" TMPDIR="$S/e" timeout 600 bun test "tests/$t.test.ts" 2>&1 | grep -E '^\(fail\)|^ *[0-9]+ (pass|fail|skip)|^Ran' | head -12
    echo "exit: ${PIPESTATUS[0]}"
  done
  for t in same-id-pi same-id-opencode; do
    echo "=== $1 $t $(date -u +%H:%M:%S)"
    EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN="$S/bin/tip/direct_host_fixture" TMPDIR="$S/e" HOME_OF_SEAT="$HOME" timeout 600 bun test "$HOME/research/outside/rig/$t.test.ts" 2>&1 | grep -E 'H411 turn 3|H411 rows behind turn [34]|H411 turn 4|^ *[0-9]+ (pass|fail)' | sed 's/mem_\([0-9a-f]\{4\}\)[0-9a-f]\{28\}/mem_\1/g' | cut -c1-330
  done
}
cd /data/tsw/checkout || exit 1
git status --short | head -3
echo "##### head $(git rev-parse --short HEAD)"
build; suite head
if [ "${ARMS:-head tip}" = "head tip" ]; then
  echo "##### execute.ts of origin/main"
  cd /data/tsw/checkout && git show origin/main:$F > $F && build && suite tip
  cd /data/tsw/checkout && git checkout HEAD -- $F && build
fi
git status --short | head -3
echo E2E-BOTH-DONE
