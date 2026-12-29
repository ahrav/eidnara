#!/bin/bash
# update.sh: update1.ts from the release worktree, then update2.ts from the checkout.
. /home/tsw/research/outside/h260/roads/env.sh
set -ex
mkdir -p $R/rel-roads
for f in lib.ts oc.ts update1.ts; do sed "s#/data/tsw/checkout#$R/rel#g" /home/tsw/research/outside/h260/roads/$f > $R/rel-roads/$f; done
cd $R/rel/packages/e2e-tests && bun $R/rel-roads/update1.ts "$1"
cd /data/tsw/checkout/packages/e2e-tests && bun /home/tsw/research/outside/h260/roads/update2.ts "$1"
echo UPDATE-DONE
