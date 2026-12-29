#!/bin/bash
# Seat h250: for <seconds>, attaches strace to every new launcher of the product ("eidnara-host start --payload-dir ...")
# and makes each execve() below it fail with EACCES: what the kernel answers for a file on a noexec file system.
# The launcher itself comes from the install directory (the place that allows execution); what it then executes is the
# copy under the data root. usage: inject-noexec.sh <seconds> <out-prefix> <path-part that the launcher's command line holds>
secs=$1; out=$2; part=$3
end=$(( $(date +%s) + secs )); seen=" "
while [ "$(date +%s)" -lt "$end" ]; do
  for p in $(pgrep -u "$(id -u)" -f 'payload-manifest-[d]igest'); do
    case "$seen" in *" $p "*) continue;; esac
    seen="$seen$p "
    grep -qa -- "$part" /proc/$p/cmdline 2>/dev/null || continue
    strace -f -qq -e trace=execve -e inject=execve:error=EACCES -o "$out.$p.strace" -p "$p" 2>>"$out.err" &
    echo "$(date -u +%H:%M:%S.%N | cut -c1-12) attached to launcher $p" >> "$out.attached"
  done
  sleep 0.002
done
wait
