# g02: the launcher's check receipts generation-checks removed
D=$1/d
L=$D/eidnara/lifecycle; GEN=$(dirname $(ls -d $L/generations/*/payload | head -1))
rm -rv $L/generation-checks | tail -1
