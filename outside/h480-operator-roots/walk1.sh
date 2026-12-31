#!/bin/bash
# walk1.sh: the commands that read, each as the first organization, as the second, and under the slips.
. ~/research/outside/h480/rig.sh
D=$S/proj/harbor
for who in acme globex acme-as-globex acme-noxdg login; do
  run "$who" "$HOSTBIN" status
  run "$who" "$HOSTBIN" probe
  run "$who" "$HOSTBIN" search status
  run "$who" "$HOSTBIN" workspace show --workspace ws-1
  run "$who" "$HOSTBIN" workspace show --workspace ws-1 --directory "$D"
  run "$who" eidnara daemon status
  run "$who" eidnara daemon doctor
  run "$who" eidnara projects
  run "$who" eidnara review status
done
