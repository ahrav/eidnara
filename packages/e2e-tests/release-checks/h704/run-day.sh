#!/bin/bash
# h704: one day of one person in one harness on an installed build, under the kernel's ledger, with the snoop beside it.
#
#   H704_ROOM=<a directory of the run's own, at most 40 bytes> H704_INSTALL=<where npm install of the five tarballs ran> \
#     packages/e2e-tests/release-checks/h704/run-day.sh <Pi|OpenCode> <listed|unlisted> <name> [nostrace]
#
# NOSNOOP=1 leaves the snoop out: it keeps a hard link to each file that is made and removed, and the product reads
# a file with a second name as missing, so a day with the snoop ends its erase as `pending`.
# H704_SOURCE=1 turns source_capture.enabled on in the user's own file.
# H704_SEARCH=1 sets ranked search up with the test-only admission records that H704_ADMISSION, the built
# example search_admission_records, writes.
# H704_MODE=crash kills the daemon inside the summarizer's run; H704_MODE=link makes a `cp -al` of the stopped data root.
# The pinned Node and OpenCode, `strace`, `git` and `openssl` have to be on PATH.
HERE=$(cd "$(dirname "$0")" && pwd)
S=${H704_ROOM:?name a directory of the run}
INSTALL=${H704_INSTALL:?name the install directory}
H=$1; L=$2; N=$3; MODE=${4:-strace}
RUN=$S/runs/$N
mkdir -p "$RUN" "$S/h/$N" "$S/t/$N" || exit 1
cd "$HERE/../.." || exit 1
CMD=(bun release-checks/h704-day.ts "$H" "$L" "$RUN")
ENVV=(H704_MODE="$H704_MODE" H704_SOURCE="$H704_SOURCE" H704_SEARCH="$H704_SEARCH" H704_ADMISSION="$H704_ADMISSION" H704_ROOM="$S" PATH="$PATH" HOME="$S/h/$N" TMPDIR="$S/t/$N" LANG=C.UTF-8 H704_INSTALL="$INSTALL" H704_CENSUS="$HERE/census.ts")
date -u > "$RUN/started"
if [ -z "$NOSNOOP" ]; then bun "$HERE/snoop.ts" "$S/t/$N" "$RUN/kept" > "$RUN/snoop.log" 2>&1 & else mkdir -p "$RUN/kept"; sleep 100000 & fi
SNOOP=$!
if [ "$MODE" = nostrace ]; then
  env -i "${ENVV[@]}" "${CMD[@]}" > "$RUN/day.log" 2>&1
else
  env -i "${ENVV[@]}" strace -f -ttt -y -s 256 --seccomp-bpf -o "$RUN/ledger.strace" \
    -e trace=execve,execveat,clone,clone3,fork,vfork,chdir,fchdir,open,openat,openat2,creat,rename,renameat,renameat2,unlink,unlinkat,mkdir,mkdirat,rmdir,link,linkat,symlink,symlinkat,truncate,ftruncate,memfd_create,mknod,mknodat,bind,fallocate \
    "${CMD[@]}" > "$RUN/day.log" 2>&1
fi
echo "exit=$?" >> "$RUN/day.log"
touch "$RUN/kept/stop"
if [ -z "$NOSNOOP" ]; then wait $SNOOP; else kill $SNOOP; fi
date -u > "$RUN/ended"
if [ "$MODE" != nostrace ]; then
  bun "$HERE/ledger.ts" "$RUN/ledger.strace" "$RUN/ledger.json" && bun "$HERE/table.ts" "$RUN" "$N" "$S"
fi
