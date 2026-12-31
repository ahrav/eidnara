#!/bin/bash
# walk8.sh: the walk taken again on the prototype build: the commands of walk1, walk4 and walk7, as the first
# organization and under the slips, to count which name the data root now.
. ~/research/outside/h480/rig.sh
echo "@@ build: $(as acme "$HOSTBIN" --version | tr '\n' ' ')"
for who in acme globex login; do run "$who" eidnara daemon start; done
for who in acme acme-as-globex acme-noxdg; do
  run "$who" "$HOSTBIN" status
  run "$who" "$HOSTBIN" probe
  run "$who" "$HOSTBIN" search status
  run "$who" "$HOSTBIN" search rebuild
  run "$who" eidnara daemon status
  run "$who" eidnara daemon doctor
  run "$who" eidnara projects
  run "$who" eidnara review status
done
echo "@@ the commands of the daemon's life under the slip, then as the organization itself"
run acme-as-globex eidnara daemon stop
run acme-as-globex eidnara daemon start
run acme-as-globex eidnara daemon restart
run acme-as-globex "$HOSTBIN" stop
run acme-as-globex "$HOSTBIN" start
run acme-as-globex "$HOSTBIN" restart
run acme eidnara daemon stop
run acme eidnara daemon start
run acme eidnara daemon restart
run acme "$HOSTBIN" stop
run acme "$HOSTBIN" start
run acme "$HOSTBIN" restart
echo "@@ the variable left out: the remedy taken"
run acme-noxdg eidnara daemon start
run acme-noxdg "$HOSTBIN" stop
run acme-noxdg "$HOSTBIN" stop
echo "@@ the second organization takes its daemon back"
run globex eidnara daemon restart
