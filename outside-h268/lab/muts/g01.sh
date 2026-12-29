# g01: the launcher's selection file current-profile.json removed
D=$1/d
L=$D/eidnara/lifecycle; GEN=$(dirname $(ls -d $L/generations/*/payload | head -1))
rm -v $L/current-profile.json
