#!/bin/bash
# Seat h321: the prototype's words in a session. bash proto.sh <person> <place below the data home>
# The person's state behind the day, the prototype's three TypeScript tarballs installed in the place of the tip's, a link
# at the place, then a short look (mini.ts, tag proto-<name>).
S=/data/tsw/tmp/h321.B1pic7
p=$1; rel=$2; name=$(basename "$rel" | tr -d '.')
bash /home/tsw/research/outside/rig/restore.sh "$p" || exit 7
source /home/tsw/research/outside/rig/env.sh "$p" || exit 9
D=$S/d2/$p
( cd "$HOME/eidnara-install" && sed -i "s#file:[^\"]*/eidnara-#file:$S/proto-tarballs/eidnara-#" package.json && rm -rf node_modules package-lock.json && unset HTTPS_PROXY NODE_EXTRA_CA_CERTS && npm install 2>&1 | tail -n 1 )
mv "$HOME/.local/share/$rel" "$D/$name" && ln -s "$D/$name" "$HOME/.local/share/$rel" && ls -ld "$HOME/.local/share/$rel" | cut -d' ' -f9-
cd /home/tsw/research/outside/rig && timeout 600 bun mini.ts "$p" "proto-$name" > "$S/out/mini-run-$p-proto-$name.log" 2>&1
echo "PROTO-DONE $p $rel $(date -u +%T)"
