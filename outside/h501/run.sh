# run.sh <name>: runs steps/<name>.steps through gw.pl on the tip build's gateway; log in runs/<name>.log
. /data/tsw/tmp/h501.VQAItW/env.sh
name=$1; shift
rm -f $S/runs/$name.log $S/runs/$name.log.stderr
perl $S/client/gw.pl $S/runs/$name.log $S/steps/$name.steps -- env -i PATH="$PATH" HOME="$S/home2" XDG_CONFIG_HOME="$S/cfg2" XDG_DATA_HOME="$S/r2" "$S/tip/package/payload/bin/eidnara-host" gateway "$@"
sed -E 's/"handle":"[0-9a-f]{16,}"/"handle":"<handle>"/g' $S/runs/$name.log
