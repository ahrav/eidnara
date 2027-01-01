# run-filter.sh <name>: as run.sh, with the seat's own client (notes-client.pl filter) between the driver and the gateway.
. /data/tsw/tmp/h501.VQAItW/env.sh
name=$1; shift
rm -f $S/runs/$name.flog $S/runs/$name.flog.stderr
perl $S/client/gw.pl $S/runs/$name.flog $S/steps/$name.steps -- perl $S/client/notes-client.pl filter env -i PATH="$PATH" HOME="$S/home2" XDG_CONFIG_HOME="$S/cfg2" XDG_DATA_HOME="$S/r2" "$S/tip/package/payload/bin/eidnara-host" gateway "$@"
sed -E 's/"handle":"[0-9a-f]{16,}"/"handle":"<handle>"/g' $S/runs/$name.flog
