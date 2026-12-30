#!/bin/sh
# Each part of the index removed alone under the running daemon, with readers at work across the removal; then the
# operator's rebuild, a restart and a commit.
export H328_HOME=/data/tsw/tmp/h328.jBzMwY H328_BIN=/data/tsw/tmp/h328.jBzMwY/wl-proto-b2
i=0
for what in dir:search-families family:search.sqlite family:search.sqlite-wal family:search.sqlite-shm family:bootstrap.json file:.lease dir:eidnara/lifecycle/generations seed:search.sqlite seed:manifest.json seed:seed-report.json file:search-lifecycle/intent.json dir:search-lifecycle; do
  i=$((i+1))
  /home/tsw/research/outside/h328/tools/run.sh rmp$i 200 "rebuild=20,probe=before,load-remove=$what@7000,q,status,probe=removed,rebuild=20,wait=3000,q,status,probe=rebuilt,restart,q,inside=commit,wait=9000,q,status,probe=restarted"
done
/home/tsw/research/outside/h328/tools/run.sh rmp13 200 "rebuild=20,probe=before,remove=dir:search-families,remove=dir:eidnara/lifecycle/generations,load-remove=dir:search-lifecycle@7000,q,status,probe=removed,rebuild=20,wait=3000,q,status,probe=rebuilt,restart,q,inside=commit,wait=9000,q,status,probe=restarted"
echo removal done
