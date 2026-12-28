#!/bin/bash
# cleanup.sh: ends what the seat started and removes its scratch. The research directory stays as evidence.
S=/data/tsw/tmp/h187.vKv03H
for p in $(ps -u tsw -o pid=,comm= | awk '$2 ~ /^(opencode|pi|node|bun|direct_host_fix|MainThread)$/ {print $1}'); do
  c=$(readlink /proc/$p/cwd 2>/dev/null)
  case "$c" in /data/tsw/tmp/h187.vKv03H*|/home/tsw/research/outside/proxy*) kill $p 2>/dev/null; echo "ended $p ($c)";; esac
done
sleep 1
rm -rf "$S"
find /data/tsw/tmp -maxdepth 1 -user tsw -newermt '2026-12-28 09:25' \( -name 'h187-product-*' -o -name 'eidnara-tls-front-*' -o -name 'eidnara-1001' -o -name 'h187.*' \) -exec rm -rf {} + 2>/dev/null
rm -f /home/tsw/research/outside/h187-scratch-path.txt
rm -rf /home/tsw/research/outside/h184-src
[ -e "$S" ] && echo "scratch still stands" || echo "scratch removed"
cd /data/tsw/checkout && git worktree prune && git worktree list && git status --short | wc -l && git stash list | wc -l && git rev-parse HEAD
