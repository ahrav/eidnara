#!/bin/bash
# The shipped binary's launcher over what a killed rebuild leaves under generations/ (outside seat h294).
#   launcher.sh <eidnara-host binary> <scratch directory>
# A data root and a configuration directory of its own, a development payload as host_power_cut_states.rs makes one.
EH=$1; S=$2
rm -rf "$S/r2" "$S/cfg2" "$S/payload2"; mkdir -p "$S/r2" "$S/cfg2" "$S/payload2/bin"; chmod 700 "$S/r2"
printf '#dev-binary-bytes' > "$S/payload2/bin/tool"; chmod 700 "$S/payload2/bin/tool"; printf 'dev notices' > "$S/payload2/notices.txt"
host() { env -i XDG_DATA_HOME="$S/r2" XDG_CONFIG_HOME="$S/cfg2" EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 timeout 90 "$EH" "$@" 2>&1 | head -1 | cut -c1-110; echo; }
G=$S/r2/eidnara/lifecycle/generations
names() { ls "$G" | sed 's/^\([0-9a-f]\{8\}\)[0-9a-f]\{56\}$/\1../' | tr '\n' ' '; echo; }
echo "start --payload-dir:"; host start --payload-dir "$S/payload2"; echo "generations: $(names)"; echo "stop:"; host stop
D=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
mkdir -m 700 "$G/tmp-0123456789abcdef" "$G/$D"
printf 'h294 planted words of an ended source' > "$G/tmp-0123456789abcdef/search.sqlite"; printf '{}' > "$G/$D/seed-report.json"
chmod 600 "$G/tmp-0123456789abcdef/search.sqlite" "$G/$D/seed-report.json"
echo "planted a staging temp with a database and a digest's directory without its manifest: $(names)"
echo "start (no payload named):"; host start; echo "generations: $(names)"
echo "restart (no payload named):"; host restart; echo "generations: $(names)"; echo "stop:"; host stop
echo "start --payload-dir:"; host start --payload-dir "$S/payload2"; echo "generations: $(names)"; echo "stop:"; host stop
rm -rf "$S/r2" "$S/cfg2" "$S/payload2"
