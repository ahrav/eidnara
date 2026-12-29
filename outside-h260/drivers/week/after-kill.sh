#!/bin/bash
# after-kill.sh ROOT COPY: seat h260 helper W. Starts the daemon of ROOT with the installed CLI, lets it run 30
# seconds, stops it, sees the status read stopped, and copies the data root ROOT/d to COPY.
# The CLI gets the driver's HOME, XDG_DATA_HOME and XDG_CONFIG_HOME. The scripted model died with the driver, so the
# daemon gets made-up AWS values and a proxy address where nothing listens: a model call of the daemon fails at once
# and reaches no real service.
ROOT=$1; COPY=$2
cli() {
  env -i bash -c '. /home/tsw/research/outside/h260/week/env.sh &&
    export XDG_DATA_HOME="$0/d" XDG_CONFIG_HOME="$0/oc/config" &&
    export AWS_ACCESS_KEY_ID=h260-made-up AWS_SECRET_ACCESS_KEY=h260-made-up AWS_SESSION_TOKEN=h260-made-up &&
    export AWS_REGION=us-east-1 AWS_EC2_METADATA_DISABLED=true AWS_BEDROCK_FORCE_HTTP1=1 &&
    export HTTPS_PROXY=http://127.0.0.1:9 https_proxy=http://127.0.0.1:9 NO_PROXY=127.0.0.1,localhost,::1 no_proxy=127.0.0.1,localhost,::1 &&
    shift_args=("$@") && exec node /data/tsw/tmp/h260.FVfAD5/w/inst/node_modules/@eidnara/cli/dist/index.js daemon "${shift_args[@]}"' "$ROOT" "$@" 2>&1 | head -8
}
date -u +"%Y-%m-%dT%H:%M:%SZ status before the start:"; cli status
date -u +"%Y-%m-%dT%H:%M:%SZ start:"; cli start
date -u +"%Y-%m-%dT%H:%M:%SZ status behind the start:"; cli status
sleep 30
date -u +"%Y-%m-%dT%H:%M:%SZ status behind 30 seconds:"; cli status
date -u +"%Y-%m-%dT%H:%M:%SZ stop:"; cli stop
date -u +"%Y-%m-%dT%H:%M:%SZ status behind the stop:"; cli status
for p in /proc/[0-9]*; do
  exe=$(readlink "$p/exe" 2>/dev/null)
  case "$exe" in "$ROOT"/*) echo "still running: ${p#/proc/} $exe";; esac
done
mkdir -p "$COPY" && cp -a "$ROOT/d/." "$COPY/" && echo "copied $ROOT/d to $COPY"
