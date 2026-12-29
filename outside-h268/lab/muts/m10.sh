# m10: the capture queue's rows emptied (memory_capture_jobs)
D=$1/d; PI=$1-pi; OC=$1-oc
FAM=$(ls -d $D/search-families/*/search/search.sqlite | head -1); FAMDIR=$(dirname $(dirname $FAM)); SEED=$(ls -d $D/eidnara/lifecycle/generations/*/ | head -1)
STORE=$D/eidnara/context/store.db; KERNEL=$D/eidnara/context/kernel/kernel.sqlite
sqlite3 "$STORE" "PRAGMA foreign_keys=OFF; DELETE FROM memory_capture_jobs;" && echo "ran on $STORE: DELETE FROM memory_capture_jobs;"
ls -la $D/eidnara/context/*-wal $D/eidnara/context/kernel/*-wal $FAMDIR/search/*-wal ${SEED}*-wal 2>/dev/null | sed "s/^/left beside: /"
