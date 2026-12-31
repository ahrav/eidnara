#!/bin/bash
# One traced gateway session against the root sx: bind (unmapped or mapped), find, read. Rig of the outside seat h397.
S=/data/tsw/tmp/h397.pwuEH0
B=$S/tipbuild/payload/bin/eidnara-host
T="trace=%file,%network,flock,fcntl,memfd_create,inotify_init1,inotify_add_watch"
out=$1; extra=$2
coproc G { timeout 30 strace -f -qq -y -e $T -o $out env -i HOME=$S/home XDG_DATA_HOME=$S/sx/d XDG_CONFIG_HOME=$S/sx/c $B gateway 2>$out.stderr; }
echo '{"bind":{"request_id":"b1","versions":[1,2],"workspace":"acme-ws","principal":"alice","host_session":"session-1","sources":["memory"],"operations":["find","read"]'"$extra"'}}' >&${G[1]}
read -r line <&${G[0]}; echo "$line" | cut -c1-200
handle=$(echo "$line" | jq -r .handle)
echo '{"find":{"request_id":"f1","handle":"'$handle'","query":"vault code","sources":["memory"],"limit":8,"deadline_ms":5000}}' >&${G[1]}
read -r line <&${G[0]}; echo "$line" | cut -c1-300
key=$(echo "$line" | jq -r '.results[0].key'); rev=$(echo "$line" | jq -r '.results[0].revision')
echo '{"read":{"request_id":"r1","handle":"'$handle'","source":"memory","key":"'$key'","revision":'$rev',"deadline_ms":5000}}' >&${G[1]}
read -r line <&${G[0]}; echo "$line" | cut -c1-400
exec {G[1]}>&-
wait $G_PID 2>/dev/null
