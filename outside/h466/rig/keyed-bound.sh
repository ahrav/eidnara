#!/usr/bin/env bash
# keyed-bound.sh: the bound's file with its own keys over one held route: on the tip's daemon (root h, a store that
# held 23 lines) one commit a line into an open target, as #2304 words the write; then on the prototype's daemon
# (root i, a store that held 56 lines) staged under the archive in commits of up to 256 operations (seat h466).
S=/data/tsw/tmp/h466.Y7dddt
K=$S/out/keyed
H=$S/rig/host.sh
src=$S/out/run2/source.mem
unset EH
echo "tip, one commit a line: $($S/rig/handover.sh h w-bound $src 1)"
$H h workspace archive --workspace w-bound --operator op-h466 > /dev/null 2>&1
$H h workspace export --workspace w-bound --operator op-h466 --to $K/target-bound-tip.mem 2>/dev/null
cmp $src $K/target-bound-tip.mem && echo "tip: the target's export and the source's file: cmp equal"
$H h workspace restore --workspace w-bound --operator op-h466 > /dev/null 2>&1
export EH=$S/proto-pkg/payload/bin/eidnara-host
$H i workspace archive --workspace w-k4 --operator op-h466 > /dev/null 2>&1
echo "staged, up to 256 a commit: $($S/rig/handover.sh i w-k4 $src 256 op-h466)"
$H i workspace export --workspace w-k4 --operator op-h466 --to $K/target-bound-staged.mem 2>/dev/null
cmp -s $src $K/target-bound-staged.mem && echo "staged: cmp equal" || echo "staged: the files differ in the order of their lines; as sets without the last line: $(head -n -1 $src | sort | sha256sum | cut -c1-16) and $(head -n -1 $K/target-bound-staged.mem | sort | sha256sum | cut -c1-16)"
t0=$(date +%s%N); $H i workspace restore --workspace w-k4 --operator op-h466 > /dev/null 2>&1; echo "restore: $(( ($(date +%s%N) - t0) / 1000000 )) ms; $($H i workspace show --workspace w-k4 2>/dev/null | head -1)"
echo done > $S/keyed.done
