# m13: one leaf page of the Memory Store's table history_segments overwritten with random bytes
D=$1/d; PI=$1-pi; OC=$1-oc
FAM=$(ls -d $D/search-families/*/search/search.sqlite | head -1); FAMDIR=$(dirname $(dirname $FAM)); SEED=$(ls -d $D/eidnara/lifecycle/generations/*/ | head -1)
STORE=$D/eidnara/context/store.db; KERNEL=$D/eidnara/context/kernel/kernel.sqlite
pg=$(sqlite3 "$STORE" "select pageno from dbstat where name=\"history_segments\" and pagetype=\"leaf\" order by pageno limit 1"); echo "history_segments leaf page $pg"; dd if=/dev/urandom of=$STORE bs=4096 seek=$((pg-1)) count=1 conv=notrunc 2>&1 | tail -1
ls -la $D/eidnara/context/*-wal $D/eidnara/context/kernel/*-wal $FAMDIR/search/*-wal ${SEED}*-wal 2>/dev/null | sed "s/^/left beside: /"
