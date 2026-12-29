#!/bin/bash
# classes.sh FILE: for the 90 ms ahead of each line of the pass's timing in a daemon's strace, the time by what the thread
# last touched (a thread's time to its next call, where that comes within 10 ms), in ms, one line a pass.
awk 'function secs(t,  a) { split(t, a, ":"); return a[1]*3600 + a[2]*60 + a[3] }
function class(line) {
  if (line ~ /kernel\.sqlite/) return "kernel";
  if (line ~ /store\.db-wal/) return (line ~ /fsync/ ? "store-fsync" : "store-wal");
  if (line ~ /store\.db/) return "store-read";
  if (line ~ /eidnara\.jsonc|eidnara\.json|statx\(AT_FDCWD/) return "config-stat";
  if (line ~ /\/p\/|\/p>|"\/data\/tsw\/tmp\/h255.7hgr0P\/r\/[^\/]*\/p/) return "project-files";
  return "other";
}
{ t=secs($2); n+=1; tid[n]=$1; at[n]=t; cl[n]=class($0); if ($0 ~ /eidnara-pass-timing/) { mark[++m]=n } }
END {
  for (i=1; i<=m; i++) {
    end=at[mark[i]]; from=end-0.090; delete last; delete lastc; delete sum;
    for (j=mark[i]; j>=1 && at[j]>=from; j--) first=j;
    for (j=first; j<=mark[i]; j++) { id=tid[j]; if (id in last) { d=at[j]-last[id]; if (d<=0.010) sum[lastc[id]]+=d } last[id]=at[j]; lastc[id]=cl[j] }
    printf "pass %2d: kernel %5.1f  store-read %5.1f  store-wal %5.1f  store-fsync %5.1f  config-stat %5.1f  project-files %5.1f  other %5.1f\n", i, sum["kernel"]*1000, sum["store-read"]*1000, sum["store-wal"]*1000, sum["store-fsync"]*1000, sum["config-stat"]*1000, sum["project-files"]*1000, sum["other"]*1000
  }
}' "$1"
