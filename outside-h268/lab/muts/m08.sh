# m08: the scan receipts emptied (field_scans, scan_batches, scan_detections, scan_domain_owners, scan_owner_copies, scan_owner_scopes)
D=$1/d; PI=$1-pi; OC=$1-oc
FAM=$(ls -d $D/search-families/*/search/search.sqlite | head -1); FAMDIR=$(dirname $(dirname $FAM)); SEED=$(ls -d $D/eidnara/lifecycle/generations/*/ | head -1)
STORE=$D/eidnara/context/store.db; KERNEL=$D/eidnara/context/kernel/kernel.sqlite
sqlite3 "$STORE" "PRAGMA foreign_keys=OFF; DELETE FROM field_scans; DELETE FROM scan_batches; DELETE FROM scan_detections; DELETE FROM scan_domain_owners; DELETE FROM scan_owner_copies; DELETE FROM scan_owner_scopes;" && echo "ran on $STORE: DELETE FROM field_scans; DELETE FROM scan_batches; DELETE FROM scan_detections; DELETE FROM scan_domain_owners; DELETE FROM scan_owner_copies; DELETE FROM scan_owner_scopes;"
ls -la $D/eidnara/context/*-wal $D/eidnara/context/kernel/*-wal $FAMDIR/search/*-wal ${SEED}*-wal 2>/dev/null | sed "s/^/left beside: /"
