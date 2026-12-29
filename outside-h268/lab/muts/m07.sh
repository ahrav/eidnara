# m07: the caches of a pass emptied (pass_trace, overlay_frontiers, temporal_marks)
D=$1/d; PI=$1-pi; OC=$1-oc
FAM=$(ls -d $D/search-families/*/search/search.sqlite | head -1); FAMDIR=$(dirname $(dirname $FAM)); SEED=$(ls -d $D/eidnara/lifecycle/generations/*/ | head -1)
STORE=$D/eidnara/context/store.db; KERNEL=$D/eidnara/context/kernel/kernel.sqlite
sqlite3 "$STORE" "PRAGMA foreign_keys=OFF; DELETE FROM pass_trace; DELETE FROM overlay_frontiers; DELETE FROM temporal_marks;" && echo "ran on $STORE: DELETE FROM pass_trace; DELETE FROM overlay_frontiers; DELETE FROM temporal_marks;"
ls -la $D/eidnara/context/*-wal $D/eidnara/context/kernel/*-wal $FAMDIR/search/*-wal ${SEED}*-wal 2>/dev/null | sed "s/^/left beside: /"
