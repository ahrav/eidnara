# run4.sh <name>: as run.sh, on the daemon of data root r4 (configuration directory cfg4)
. /data/tsw/tmp/h501.VQAItW/env.sh
name=$1; shift
rm -f $S/runs/$name.log $S/runs/$name.log.stderr
perl $S/client/gw.pl $S/runs/$name.log $S/steps/$name.steps -- env -i PATH="$PATH" HOME="$S/home4" XDG_CONFIG_HOME="$S/cfg4" XDG_DATA_HOME="$S/r4" "$S/tip/package/payload/bin/eidnara-host" gateway "$@"
sed -E 's/"handle":"[0-9a-f]{16,}"/"handle":"<handle>"/g; s/"system":"[^"]{40}.*"prompt"/"system":"<...>","prompt"/' $S/runs/$name.log
