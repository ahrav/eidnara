# s16: every search file removed: families, lifecycle record, seed, selection file
D=$1/d; PI=$1-pi; OC=$1-oc
FAM=$(ls -d $D/search-families/*/search/search.sqlite | head -1); FAMDIR=$(dirname $(dirname $FAM)); SEED=$(ls -d $D/eidnara/lifecycle/generations/*/ | head -1)
STORE=$D/eidnara/context/store.db; KERNEL=$D/eidnara/context/kernel/kernel.sqlite
rm -rf $D/search-families $D/search-lifecycle $D/eidnara/lifecycle/generations $D/eidnara/lifecycle/search-profile.json && echo removed all four
ls -la $D/eidnara/context/*-wal $D/eidnara/context/kernel/*-wal $FAMDIR/search/*-wal ${SEED}*-wal 2>/dev/null | sed "s/^/left beside: /"
