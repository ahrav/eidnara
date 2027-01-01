# ninth.sh: three rounds of the run `ninth`, a restart of the daemon ahead of each; the logs are kept as ninth-1..3.log
. /data/tsw/tmp/h501.VQAItW/env.sh
for r in 1 2 3; do
  tiphost restart < /dev/null > $S/runs/ninth-restart-$r.out 2>&1
  sleep 2
  bash $S/run.sh ninth > /dev/null 2>&1
  cp $S/runs/ninth.log $S/runs/ninth-$r.log
done
echo done > $S/runs/ninth.done
