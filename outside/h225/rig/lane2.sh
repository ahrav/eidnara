#!/bin/bash
# One lane of the probes: bash lane2.sh <lane> <port> "<probe> <direction>"...
lane=$1; port=$2; shift 2
cd /home/tsw/research/outside/rig || exit 9
for spec in "$@"; do
  echo "$(date -u +%T) lane $lane starts: $spec"
  timeout 900 /usr/bin/bun deep.ts "$lane" "$port" $spec
  echo "$(date -u +%T) lane $lane ended: $spec (exit $?)"
done
echo "LANE-DONE $(date -u +%T)"
