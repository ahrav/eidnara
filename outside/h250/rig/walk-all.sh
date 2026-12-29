#!/bin/bash
# Seat h250: the whole walk of one condition: the README's Install, the harness steps, the first session.
# usage: walk-all.sh <cond-name> <peer-port> [first-step-name]   Stops at the first step that fails.
S=$(cat /home/tsw/research/outside/scratch-path.txt)
name=$1; port=$2; FROM=${3:-}
C=$S/c/$name; RIG=$S/rig
going=1; [ -n "$FROM" ] && going=0
MODEL="$C/env-model.sh"
if [ ! -f "$MODEL" ]; then echo "export PEER_PORT=$port" > "$MODEL"; cat "$RIG/model-env.sh" >> "$MODEL"; fi
INST=${H250_INST:-$C/inst}
SRC=${H250_SRC:-$C/src}
PROJ=${H250_PROJ:-$C/home/proj/shop}
run() { # run <nn-name> <cwd> <env files> <command>
  local n=$1 cwd=$2 envs=$3; shift 3
  if [ "$going" = 0 ]; then [ "$n" = "$FROM" ] && going=1 || return 0; fi
  H250_ENV="$envs" H250_TAIL=${H250_TAIL:-6} "$RIG/step.sh" "$C" "$n" "$cwd" "$@" > "$C/log/$n.tail" 2>&1
  local rc; rc=$(tail -1 "$C/log/steps.tsv" | cut -f2)
  if [ "$rc" != 0 ]; then echo "STOP $name at $n (exit $rc) $(date -u +%H:%M:%S)"; tail -12 "$C/log/$n.tail"; exit 1; fi
}
echo "BEGIN $name $(date -u +%H:%M:%S)" | tee -a "$C/log/walk.out"
run 01-bun-install "$SRC" "" 'bun install --frozen-lockfile'
run 02-cargo-build "$SRC" "" 'cargo build --release -p daemon --bin eidnara-host --locked'
run 03-build-native "$SRC" "" 'bun run --cwd packages/shm-native build:native'
run 04-bun-run-build "$SRC" "" 'bun run build'
run 05-inputs-fetch "$SRC" "" 'bun run inputs:fetch'
run 06-payload-release "$SRC" "" 'bun run payload:release'
run 07-npm-pack "$SRC" "" 'mkdir -p dist-tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination ../../dist-tarballs)
done'
if { [ "$going" = 1 ] || [ "$FROM" = 08-npm-install ]; } && [ ! -f "$INST/package.json" ]; then
  mkdir -p "$INST"
  sed "s|T/|$SRC/dist-tarballs/|g" "$RIG/package.template.json" > "$INST/package.json"
fi
run 08-npm-install "$INST" "" 'npm install'
if ! grep -q 'node_modules/.bin' "$C/env.sh"; then echo "export PATH=\"$INST/node_modules/.bin:\$PATH\"" >> "$C/env.sh"; fi
run 08b-harness-pi "$INST" "" 'npm install -g @earendil-works/pi-coding-agent'
run 08c-harness-opencode "$INST" "" 'npm install -g opencode-ai@1.19.6'
run 09-pi-install "$INST" "" 'pi install "$PWD/node_modules/@eidnara/pi"'
run 10-doctor-pi "$INST" "" 'eidnara doctor --harness pi --force'
if [ "$going" = 1 ] && [ ! -f "$C/peer/ready" ]; then
  mkdir -p "$C/peer"; (cd "$RIG" && nohup bun peer.ts "$C/peer" "$port" > "$C/peer/peer.out" 2>&1 & echo $! > "$C/peer/pid"); sleep 2
fi
H250_TAIL=40 run 11-setup-pi "$INST" "$MODEL" "bun $RIG/tty.ts 120000 ${H250_PI_STEPS:-$RIG/steps-6.json} -- eidnara setup --harness pi"
H250_TAIL=40 run 12-setup-opencode "$INST" "$MODEL" "bun $RIG/tty.ts 120000 ${H250_OC_STEPS:-$RIG/oc-3.json} -- eidnara setup --harness opencode"
if [ "$going" = 1 ] && [ ! -d "$PROJ/.git" ]; then
  mkdir -p "$PROJ" && (cd "$PROJ" && git init -q -b main . && echo '# shop' > README.md && git add -A && git -c user.name=h250 -c user.email=h250@example.invalid commit -qm first)
fi
H250_TAIL=40 run 13-pi-session-1 "$RIG" "$MODEL" "H250_WAIT_MS=8000 timeout 400 bun session.ts pi $name-pi1 '$PROJ' $C/peer 'We deploy from the release branch.' '/eidnara-status'"
H250_TAIL=40 run 14-pi-session-2 "$RIG" "$MODEL" "H250_WAIT_MS=3000 timeout 400 bun session.ts pi $name-pi2 '$PROJ' $C/peer 'Where do we deploy from?'"
H250_TAIL=40 run 15-oc-session "$RIG" "$MODEL" "H250_WAIT_MS=3000 timeout 400 bun session.ts oc $name-oc1 '$PROJ' $C/peer 'Where do we deploy from?'"
echo "END $name $(date -u +%H:%M:%S)" | tee -a "$C/log/walk.out"
grep -h -E 'Memories:|blockHasRule=true' "$C/sessions/"*.txt 2>/dev/null | cut -c1-160 | head -8
