#!/usr/bin/env bash
# kill.sh: a staged replay of the bound's file into root d, whose daemon is ended with SIGKILL 20 s into it (the
# seat's own daemon, by the pid of its lifecycle record once /proc shows that the pid is that daemon). Then the
# daemon is started again and the target is looked at (seat h466).
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h466.Y7dddt
export EH=$S/proto-pkg/payload/bin/eidnara-host
H=$S/rig/host.sh
cd $S/rig || exit 1
out=$S/out/run2/staged-kill; mkdir -p $out
$H d workspace archive --workspace w-kill --operator op-h466 > $out/archive.txt 2>&1
bun replay.ts --root d --workspace w-kill --file $S/out/run2/source.mem --source-served $S/out/run2/source-served.json --out $out --cuts 2 --sample 50 --staged op-h466 > $out/replay.log 2>&1 &
replay=$!
sleep 20
pid=$(jq -r .pid $S/d/eidnara/run/host-lifecycle.json)
if tr '\0' ' ' < /proc/$pid/cmdline | grep -q 'eidnara-host serve' && [ "$(readlink /proc/$pid/fd/1)" = "$S/d/.eidnara-coordination/eidnara.log" ]; then
  kill -KILL $pid; echo "killed the daemon of root d, pid $pid, at $(date -u +%H:%M:%S)" > $out/kill.txt
else
  echo "pid $pid is not the daemon of root d; nothing was signalled" > $out/kill.txt
fi
wait $replay
echo "replay ended: $(cat $out/replay.log | cut -c1-400)" >> $out/kill.txt
$H d status > $out/status-behind-the-kill.txt 2>&1
$H d start --payload-dir $S/proto-pkg --payload-manifest-digest $(cat $S/proto-digest.txt) < /dev/null > $out/start-again.txt 2>&1
for i in $(seq 1 100); do $H d workspace show --workspace w-kill > $out/show.txt 2>&1 && break; sleep 0.5; done
echo "show: $(head -1 $out/show.txt)" >> $out/kill.txt
bun cut.ts d w-kill $S/out/run2/source.mem 0 rq00001x rq00002x rq00003x rq00004x rq00005x rq00006x rq00007x rq00008x > $out/look.txt 2>&1
echo done > $S/kill.done
