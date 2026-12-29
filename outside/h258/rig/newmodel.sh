#!/bin/bash
# Seat h258: a person updates Pi for a model that the new release lists and the old one does not, and names it as the summarizer.
# bash newmodel.sh <step>   steps: back (Pi 1.10.0, daemon stopped), update (pi update), setup (eidnara setup, the new model)
S=/data/tsw/tmp/h258.i2UgIP
source /home/tsw/research/outside/rig/env.sh p || exit 9
cd "$HOME/eidnara-install" || exit 8
case "$1" in
  back) (unset HTTPS_PROXY NODE_EXTRA_CA_CERTS; npm install -g --ignore-scripts @earendil-works/pi-coding-agent@1.10.0 2>&1 | tail -n 1); pi --version; eidnara daemon stop | head -n 1 ;;
  update) (unset HTTPS_PROXY NODE_EXTRA_CA_CERTS; pi update 2>&1 | grep -E 'Updated|already'); pi --version ;;
  setup) H258_MODEL=us.anthropic.claude-sonnet-5-6 timeout 200 /usr/bin/bun /home/tsw/research/outside/rig/auto2.ts 150000 -- eidnara setup --harness pi > $S/out/setup-p-newmodel.txt 2>&1; grep -v '^│\s*$' $S/out/setup-p-newmodel.txt | cut -c1-300 | tail -n 30; cat "$HOME/.config/eidnara/eidnara.jsonc" ;;
esac
