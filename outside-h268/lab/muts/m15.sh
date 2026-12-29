# m15: every leaf page of the Memory Store's table cache_state overwritten with random bytes
D=$1/d; STORE=$D/eidnara/context/store.db
for pg in $(sqlite3 "$STORE" "select pageno from dbstat where name='cache_state' and pagetype='leaf' order by pageno"); do
  dd if=/dev/urandom of=$STORE bs=4096 seek=$((pg-1)) count=1 conv=notrunc 2>/dev/null; echo "cache_state leaf page $pg overwritten"
done
ls -la $D/eidnara/context/*-wal 2>/dev/null | sed "s/^/left beside: /"
