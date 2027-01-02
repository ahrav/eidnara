#!/bin/bash
# h704: two nightly snapshots of a stopped data home by rsync, the second with --link-dest, and what the product says
# of the live data home, of the snapshot put back by mv (whole, and `eidnara` alone) and of one put back by a copy.
#
#   link-dest.sh <data home> <home of the harness> <its XDG_CONFIG_HOME> <install directory> <a new directory on the data home's file system>
#
# Nothing is deleted: the day's own data home is moved aside and put back, and the snapshots stay in the new directory.
D=${1:?data home}; H=${2:?home}; C=${3:?config home}; I=${4:?install directory}; B=${5:?backup directory}
CLI=$I/node_modules/@eidnara/cli/dist/index.js
E=(env -i PATH="$PATH" HOME="$H" XDG_DATA_HOME="$D" XDG_CONFIG_HOME="$C")
[ -e "$B" ] && { echo "$B stands already"; exit 1; }
{ [ -e "$D.aside" ] || [ -e "$D/eidnara.aside" ]; } && { echo "a data home moved aside stands already"; exit 1; }
mkdir -p "$B" || exit 1
names() { echo "$(find "$1" -type f -links +1 | wc -l) of $(find "$1" -type f | wc -l) regular files have more than one name"; }
walk() {
  "${E[@]}" node "$CLI" daemon start 2>&1 | grep -E '^Daemon start|^Remediation|^A daemon' | sed "s|$D|DATA|g"
  "${E[@]}" node "$CLI" daemon status 2>&1 | grep -E '^Daemon status|^Remediation' | tr '\n' ';'; echo
  "${E[@]}" node "$CLI" projects 2>&1 | head -1 | sed "s|$D|DATA|g" | cut -c1-200
  "${E[@]}" node "$CLI" daemon stop 2>&1 | grep -E '^Daemon stop'
}
"${E[@]}" node "$CLI" daemon stop > /dev/null 2>&1
echo "== the data home before: $(names "$D")"
rsync -a "$D/" "$B/night.1/" && rsync -a --link-dest=../night.1 "$D/" "$B/night.2/" || exit 1
echo "== behind two snapshots: the data home: $(names "$D"); night.2: $(names "$B/night.2")"
echo "== 1. the live data home"; walk
echo "== 2. the newest snapshot put back whole by mv"
mv "$D" "$D.aside" && mv "$B/night.2" "$D" || exit 1
echo "   $(names "$D")"; walk
mv "$D" "$B/night.2" && mv "$D.aside" "$D" || exit 1
echo "== 3. eidnara alone put back from the snapshot by mv"
mv "$D/eidnara" "$D/eidnara.aside" && mv "$B/night.2/eidnara" "$D/eidnara" || exit 1
echo "   $(names "$D/eidnara")"; walk
mv "$D/eidnara" "$B/night.2/eidnara" && mv "$D/eidnara.aside" "$D/eidnara" || exit 1
echo "== 4. the snapshot put back by a copy (rsync -a)"
mv "$D" "$D.aside" && rsync -a "$B/night.1/" "$D/" || exit 1
echo "   $(names "$D")"; walk
mv "$D" "$B/restored-by-copy" && mv "$D.aside" "$D" || exit 1
echo "== the day's own data home, put back: $(names "$D")"; walk
