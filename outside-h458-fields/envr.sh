# seat h458: the environment of the two release builds (the tip's and the prototype's) on the data root of ROOT ($S/kr by default)
S=/data/tsw/tmp/h458.eGXHmV
rel="$S/rel"; relp="$S/relp"
export XDG_DATA_HOME="$S/${ROOT:-kr}" XDG_CONFIG_HOME="$S/cfgr" HOME="$S/homer"
hostr() { "$rel/build/payload/bin/eidnara-host" "$@"; }
hostrp() { "$relp/build/payload/bin/eidnara-host" "$@"; }
startr() { hostr start --payload-dir "$rel/build" --payload-manifest-digest "$(cat $S/rel/digest)" < /dev/null 2>&1 | jq -c '{command,ok,state,reason}'; }
startrp() { hostrp start --payload-dir "$relp/build" --payload-manifest-digest "$(cat $S/relp/digest)" < /dev/null 2>&1 | jq -c '{command,ok,state,reason}'; }
stopr() { hostr stop 2>&1 | jq -c '{command,ok,state,reason}'; }
KR() { echo "$XDG_DATA_HOME/eidnara/context/kernel/kernel.sqlite"; }
