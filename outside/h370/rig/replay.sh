#!/bin/bash
# replay.sh: the lines of the findings typed a second time, from their start, on fresh data roots a2 and b2 of the same
# build (seat h370). One record a line: the line, both streams, the exit status. The 8,193 memories are made on root c2.
S=/data/tsw/tmp/h370.YO45xI
R=$S/rig
LOG=$S/out/replay.log
digest=$(head -c -1 /data/tsw/checkout/packages/host-linux-x64-gnu/payload-manifest.json | sha256sum | cut -d ' ' -f 1)
mkdir -p $S/carry2 $S/far2 $S/p2/alpha $S/p2/gamma; git init -q $S/p2/alpha; git init -q $S/p2/gamma
for r in a2 b2 c2; do mkdir -m 700 $S/$r; $R/host.sh $r start --payload-dir /data/tsw/checkout/packages/host-linux-x64-gnu --payload-manifest-digest $digest < /dev/null > /dev/null 2>&1; touch $S/$r/eidnara/portable-seeding.marker; done
rec() { # root, line
  local pre="host() { XDG_DATA_HOME=$S/$1 XDG_CONFIG_HOME=$S/cfg-$1 /data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host \"\$@\"; }"
  env -i HOME=$S/home PATH=/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 P=$S/p2 C=$S/carry2 F=$S/far2 bash -c "$pre; export -f host; cd $S/carry2; $2" > $S/t/rout.txt 2> $S/t/rerr.txt; local rc=$?
  { echo "\$ [$1] $2"; echo "stdout: $(cat $S/t/rout.txt)"; echo "stderr: $(cat $S/t/rerr.txt)"; echo "exit: $rc"; echo; } | sed "s|$S|\$S|g" | tee -a $LOG | cut -c1-400
}
note() { printf '\n## %s [%s]\n' "$1" "$(date -u +%H:%M:%S)" | tee -a $LOG; }
last() { tail -1 $S/out/keys.txt | sed 's/^[^{]*//; s/}.*$/}/'; }
note "the world again: alpha with 15 records (one corrected once, one twice, one retired, two kept for one person, one written under a name, one erased), a neighbour beta, a project"
for i in 00 01 02 03 04 05 06; do $R/put.sh a2 alpha - a$i "zqAa$i the harbor of alpha opens at $i" > /dev/null; done
$R/put.sh a2 alpha - a07 "zqAa07v1 the ferry of alpha leaves at seven" > /dev/null; $R/correct.sh a2 alpha - a07 $(last | jq -r .object_id) $(last | jq -r .revision) "zqAa07v2 the ferry of alpha leaves at eight" > /dev/null
$R/put.sh a2 alpha - a08 "zqAa08v1 the crane of alpha lifts nine tons" > /dev/null; $R/correct.sh a2 alpha - a08 $(last | jq -r .object_id) $(last | jq -r .revision) "zqAa08v2 the crane of alpha lifts ten tons" > /dev/null; $R/correct.sh a2 alpha - a08b $(last | jq -r .object_id) $(last | jq -r .revision) "zqAa08v3 the crane of alpha lifts eleven tons" > /dev/null
$R/put.sh a2 alpha - a09 "zqAa09 the old pier of alpha is closed" > /dev/null; $R/retire.sh a2 alpha - a09 $(last | jq -r .object_id) $(last | jq -r .revision) > /dev/null
$R/put.sh a2 alpha - a10 "zqAa10 alice of alpha wants her logs in metric" ',"author":"alice","own":true' > /dev/null
$R/put.sh a2 alpha - a11 "zqAa11 alice wrote that alpha ships on fridays" ',"author":"alice","own":false' > /dev/null
$R/put.sh a2 alpha - a12 "zqAa12 bob of alpha wants tabs" ',"author":"bob","own":true' > /dev/null
$R/put.sh a2 alpha - a13 "zqAa13 the passphrase of alpha was heron" > /dev/null; key13=$(last | jq -r .object_id)
$R/put.sh a2 alpha - a15 "zqSHARED15 the shared tide table hangs by the east door" > /dev/null
CAT=CONSTRAINT SK=user LIN=h370_host_record RAT="zqAa16rat stated by the harbor master on the quay" $R/put.sh a2 alpha - a16 "zqAa16 never moor at alpha in a north wind" > /dev/null
for i in 01 02 03 04 05; do $R/put.sh a2 beta - b$i "zqAb$i the harbor of beta opens at $i" > /dev/null; done; $R/put.sh a2 beta - a15 "zqSHARED15 the shared tide table hangs by the east door" > /dev/null
for i in 01 02 03 04 05 06; do $R/put.sh a2 alpha $S/p2/alpha pa$i "zqApa$i the yard of the project alpha opens at $i" > /dev/null; done
for i in 01 02; do $R/put.sh a2 gamma $S/p2/gamma pg$i "zqApg$i the yard of the project gamma opens at $i" > /dev/null; done
for i in 01 02 03 04; do $R/put.sh b2 alpha - Ba$i "zqBa$i the harbor of the other alpha opens at $i" > /dev/null; done
rec a2 "host workspace erase-record --workspace alpha --key $key13 --operator op-h370 2>/dev/null"
rec a2 'host workspace show --workspace alpha; host workspace show --workspace beta'
note "the file (findings: the file names no workspace; the section ends at the file)"
rec a2 'host workspace export --workspace alpha --operator op-h370 --to $C/alpha.mem'
rec a2 'host workspace archive --workspace alpha --operator op-h370'
rec a2 'host workspace export --workspace alpha --operator op-h370 --to $C/alpha.mem'
rec a2 'host workspace export --workspace alpha --operator op-h370 --to $C/alpha-again.mem; cmp $C/alpha.mem $C/alpha-again.mem && echo "the two files: same bytes"'
rec a2 'host workspace archive --workspace alpha --directory $P/alpha --operator op-h370 > /dev/null 2>&1; host workspace export --workspace alpha --directory $P/alpha --operator op-h370 --to $C/p-alpha.mem; host workspace export --workspace beta --directory $P/alpha --operator op-h370 --to $C/beta.mem; cmp $C/p-alpha.mem $C/beta.mem && echo "p-alpha.mem and beta.mem: same bytes"'
rec a2 "$R/marks.sh \$C/alpha.mem | sed 's/; 0 neighbours.*//'; $R/marks.sh \$C/beta.mem | sed 's/; [0-9]* neighbours.*//'"
note "the mistyped id (finding: the export's advice archives a mistyped id)"
rec a2 'host workspace export --workspace alhpa --operator op-h370 --to $C/alhpa.mem'
rec a2 'host workspace archive --workspace alhpa --operator op-h370'
rec a2 'host workspace export --workspace alhpa --operator op-h370 --to $C/alhpa.mem; wc -c < $C/alhpa.mem'
note "the put-back three ways on the root that receives (finding: a person's memories carry a digest and no name)"
cp -p $S/carry2/alpha.mem $S/far2/
rec b2 'host workspace import --workspace alpha --operator op-h370 --from $F/alpha.mem 2>&1 | head -1'
rec b2 "$R/putback.sh \$F/alpha.mem alpha-from-a - texts | tail -1; host workspace show --workspace alpha-from-a 2>/dev/null"
rec b2 "$R/putback.sh \$F/alpha.mem alpha-from-a-2 - terms | tail -1; host workspace show --workspace alpha-from-a-2 2>/dev/null"
rec b2 "NAMES='principal:87e9eb5ef64cbb861e3b6fdc4ccbc203a68960f1c4335dc2bbbed534c7a63fc5=alice principal:7ad01cc4f26b8562fec5952d4870a35c1480dc092762e5cfad59019fa360d78b=bob' $R/putback.sh \$F/alpha.mem alpha-from-a-3 - names | tail -1; host workspace show --workspace alpha-from-a-3 2>/dev/null"
keys=$(tail -n +2 $S/far2/alpha.mem | head -n -1 | jq -r 'select(.replaces == null) | .object_id + ":1"' | tr '\n' ' ')
for w in alpha-from-a alpha-from-a-2 alpha-from-a-3; do
  for who in op-host alice bob; do printf '%s as %s: %s; the 15 keys of the file: %s\n' "$w" "$who" "$(bun $R/ask.ts b2 $w $who - alpha | grep '^find')" "$(bun $R/ask.ts b2 $w $who - - $keys | grep '  read' | awk '{print $4}' | sort | uniq -c | tr -s ' ' | tr '\n' ',')"; done
done | tee -a $LOG
note "the giving root's end (finding: the section ends at the file)"
rec a2 'host workspace delete-memory --workspace alpha --operator op-h370'
rec a2 "host workspace show --workspace alpha; host gateway --seed '{\"workspace\":\"alpha\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"second-life-1\",\"memory\":{\"category\":\"FACT\",\"summary\":\"zqAa90 the new crew of alpha starts on monday\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}'"
rec a2 "host workspace restore --workspace alpha --operator op-h370; host gateway --seed '{\"workspace\":\"alpha\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"second-life-1\",\"memory\":{\"category\":\"FACT\",\"summary\":\"zqAa90 the new crew of alpha starts on monday\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}'"
rec a2 "bun $R/ask.ts a2 beta op-host - tide | tail -2; $R/marks.sh \$C/alpha.mem | sed 's/; 0 neighbours.*//'"
note "the project whose folder is gone (finding)"
rm -rf $S/p2/gamma
rec a2 'host workspace show --workspace gamma --directory $P/gamma; host workspace archive --workspace gamma --directory $P/gamma --operator op-h370; host workspace export --workspace gamma --directory $P/gamma --operator op-h370 --to $C/p-gamma.mem'
rec a2 'mkdir $P/gamma; host workspace show --workspace gamma --directory $P/gamma; host workspace archive --workspace gamma --directory $P/gamma --operator op-h370; host workspace export --workspace gamma --directory $P/gamma --operator op-h370 --to $C/p-gamma.mem'
note "the bound (finding: over 8,192 revisions the hand-over stops)"
seq 1 8193 | xargs -P 4 -n 1 $R/bigput.sh c2 big
rec c2 'host workspace show --workspace big; host workspace archive --workspace big --operator op-h370; host workspace export --workspace big --operator op-h370 --to $C/big.mem'
bun $R/dump.ts $S/c2 $S/t/c2.jsonl > /dev/null; key=$(grep '"t":"kernel.decisions"' $S/t/c2.jsonl | grep 'zqBIG77 ' | grep -o 'mem_[0-9a-f]*' | head -1); rm -f $S/t/c2.jsonl
rec c2 "host workspace erase-record --workspace big --key $key --operator op-h370 2>/dev/null; host workspace export --workspace big --operator op-h370 --to \$C/big.mem; wc -c < \$C/big.mem"
for r in a2 b2 c2; do $R/host.sh $r stop 2>&1 | grep -o '"state":"[a-z]*"'; done | tr '\n' ' ' | tee -a $LOG
echo done > $S/t/replay.done
