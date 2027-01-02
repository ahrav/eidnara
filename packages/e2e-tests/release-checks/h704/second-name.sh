#!/bin/bash
# h704: one second name (a hard link) at a time on each file of a stopped data root, and what the product says.
#
#   second-name.sh <data root> <home of the harness> <its XDG_CONFIG_HOME> <install directory> <a directory on the data root's file system>
#
# For each file: `ln <file> <directory>/x`, `eidnara daemon start`, `eidnara daemon status`, the log's last line,
# `eidnara daemon stop`, the name removed. It ends with a start that has no second name anywhere.
D=${1:?data root}; H=${2:?home}; C=${3:?config home}; I=${4:?install directory}; W=${5:?work directory}
CLI=$I/node_modules/@eidnara/cli/dist/index.js
E=(env -i PATH="$PATH" HOME="$H" XDG_DATA_HOME="$D" XDG_CONFIG_HOME="$C")
mkdir -p "$W" || exit 1
L=$W/x
"${E[@]}" node "$CLI" daemon stop > /dev/null 2>&1
cd "$D" || exit 1
n=0
for f in $(find eidnara/lifecycle eidnara/harness-closures/*/manifest.json eidnara/harness-closures/*/files/bin eidnara/host-bootstrap eidnara/context .eidnara-coordination/eidnara.log -type f 2>/dev/null | sort); do
  n=$((n + 1))
  ln "$f" "$L" || continue
  echo "== second name on: $(echo "$f" | sed 's/[0-9a-f]\{62,64\}/<digest>/g')"
  "${E[@]}" node "$CLI" daemon start 2>&1 | grep -E '^Daemon start|^Remediation' | tr '\n' ';'; echo
  sleep 1
  "${E[@]}" node "$CLI" daemon status 2>&1 | grep -E '^Daemon status|^Remediation|Readiness (storage|kernel)' | tr '\n' ';'; echo
  echo "   log: $(tail -1 .eidnara-coordination/eidnara.log | sed "s|$D|DATA|g" | cut -c1-900)"
  "${E[@]}" node "$CLI" daemon stop > /dev/null 2>&1
  rm -f -- "$L"
done
echo "== no second name ($n files walked)"
"${E[@]}" node "$CLI" daemon start 2>&1 | grep -E '^Daemon start'
sleep 1
"${E[@]}" node "$CLI" daemon status 2>&1 | grep -E '^Daemon status|Readiness (storage|kernel)' | tr '\n' ';'; echo
"${E[@]}" node "$CLI" daemon stop 2>&1 | grep -E '^Daemon stop'
rmdir "$W"
