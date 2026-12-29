# g03: the staged payload generation removed
D=$1/d
L=$D/eidnara/lifecycle; GEN=$(dirname $(ls -d $L/generations/*/payload | head -1))
du -sh $GEN | cut -f1; rm -rf $GEN && echo removed $GEN
