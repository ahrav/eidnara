#!/bin/sh
# Outside seat h368, run 2: reproducibility. One condition changed at a time around the same case directory and the
# same build, as the reproducible-builds project's `reprotest` varies a build; the clock is left alone.
# Usage: r2-vary.sh <out dir> <scratch dir, short and outside every checkout>
# Each cell runs the release's directory on the pinned build and on the real build of the tip.
set -u
out=$1 scratch=$2
here=$(cd "$(dirname "$0")" && pwd)
one=$here/one.sh
mkdir -p "$out" "$scratch"
seeder=${EIDNARA_TEST_SEEDER_BIN:?names the prebuilt test seeder}
bins=${H368_BINS:?names the directory of the two test programs}
tmp=${TMPDIR:?the baseline temporary directory}

both() { # label: runs the two real providers under the caller's condition
  "$one" "$out" "$1-pinned" pinned v1
  "$one" "$out" "$1-real" real v1
}

# --- the caller's environment ---
( both base )
( env -i PATH="$PATH" TMPDIR="$tmp" H368_BINS="$bins" EIDNARA_TEST_SEEDER_BIN="$seeder" "$one" "$out" env-empty-pinned pinned v1
  env -i PATH="$PATH" TMPDIR="$tmp" H368_BINS="$bins" EIDNARA_TEST_SEEDER_BIN="$seeder" "$one" "$out" env-empty-real real v1 )
( mkdir -p "$scratch/home/.config/eidnara" "$scratch/xdg/eidnara"
  for f in "$scratch/home/.config/eidnara/config.json" "$scratch/xdg/eidnara/config.json"; do
    printf '{"memory":{"enabled":false},"disabled":true}\n' > "$f"
  done
  HOME=$scratch/home XDG_CONFIG_HOME=$scratch/xdg XDG_DATA_HOME=$scratch/xdgdata XDG_STATE_HOME=$scratch/xdgstate \
    XDG_RUNTIME_DIR=$scratch/xdgrun EIDNARA_DATA_DIR=$scratch/eid EIDNARA_MEMORY=off both env-home-xdg )
( LANG=tr_TR.utf8 LC_ALL=tr_TR.utf8 TZ=Pacific/Kiritimati both env-locale-tz )
( unset HOME; both env-no-home )

# --- the process ---
( cd / && both cwd-root )
( mkdir -p "$scratch/gone" && cd "$scratch/gone" && rmdir "$scratch/gone" && both cwd-deleted )
( umask 000; both umask-000 )
( umask 077; both umask-077 )
( ulimit -n 64; both nofile-64 )
( ulimit -n 256; both nofile-256 )
( both stdin-closed <&- )
( taskset -c 5 "$one" "$out" cpus-1-pinned pinned v1; taskset -c 5 "$one" "$out" cpus-1-real real v1 )
( taskset -c 5,6 "$one" "$out" cpus-2-pinned pinned v1; taskset -c 5,6 "$one" "$out" cpus-2-real real v1 )
( nice -n 19 "$one" "$out" nice-19-pinned pinned v1; nice -n 19 "$one" "$out" nice-19-real real v1 )

# --- the place of the data root and of the scratch ---
place() { # label directory: the temporary directory and the parent of a pinned run's data root are `directory`
  ( TMPDIR=$2 H368_DATA_PARENT=$2 both "$1" )
}
mkdir -p /tmp/h368-place && place tmpdir-tmpfs /tmp/h368-place
mkdir -p /dev/shm/h368-place && place tmpdir-shm /dev/shm/h368-place
mkdir -p "$scratch/with space" && place tmpdir-space "$scratch/with space"
mkdir -p "$scratch/real-dir" && ln -sfn "$scratch/real-dir" "$scratch/linked" && place tmpdir-link "$scratch/linked"
long=$scratch/$(printf 'l%.0s' $(seq 1 60))
mkdir -p "$long" && place tmpdir-long-60 "$long"
longer=$scratch/$(printf 'l%.0s' $(seq 1 120))
mkdir -p "$longer" && place tmpdir-long-120 "$longer"
mkdir -p "$scratch/répertoire-目录" && place tmpdir-unicode "$scratch/répertoire-目录"
mkdir -p "$scratch/repo/.git" "$scratch/repo/tmp" && place tmpdir-in-a-repository "$scratch/repo/tmp"
mkdir -p "$scratch/open" && chmod 0777 "$scratch/open" && mkdir -p "$scratch/open/tmp" && place tmpdir-under-an-open-directory "$scratch/open/tmp"
( unset TMPDIR; H368_DATA_PARENT=/tmp/h368-place both tmpdir-unset )
rm -rf /tmp/h368-place /dev/shm/h368-place
