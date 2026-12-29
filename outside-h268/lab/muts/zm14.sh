# m14: one leaf page of the Memory Store's table cache_state overwritten with random bytes
D=$1/d; PI=$1-pi; OC=$1-oc
FAM=$(ls -d $D/search-families/*/search/search.sqlite | head -1); FAMDIR=$(dirname $(dirname $FAM)); SEED=$(ls -d $D/eidnara/lifecycle/generations/*/ | head -1)
STORE=$D/eidnara/context/store.db; KERNEL=$D/eidnara/context/kernel/kernel.sqlite
pg=$(sqlite3 "$STORE" "select pageno from dbstat where name=\"cache_state\" and pagetype=\"leaf\" order by pageno limit 1"); echo "cache_state leaf page $pg"; dd if=/dev/urandom of=$STORE bs=4096 seek=$((pg-1)) count=1 conv=notrunc 2>&1 | tail -1
ls -la $D/eidnara/context/*-wal $D/eidnara/context/kernel/*-wal $FAMDIR/search/*-wal ${SEED}*-wal 2>/dev/null | sed "s/^/left beside: /"
