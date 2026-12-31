#!/bin/bash
# walk4.sh: the commands of the daemon's life and of search, under the slip and as the organization itself.
. ~/research/outside/h480/rig.sh
state() { echo "@@ $1: acme $(as acme eidnara daemon status | head -1); globex $(as globex eidnara daemon status | head -1); login $(as login eidnara daemon status | head -1)"; }
state "before"
echo "@@ step 1: eidnara-host stop with the second organization's root in the variable"
run acme-as-globex "$HOSTBIN" stop
state "behind the slipped eidnara-host stop"
run globex eidnara daemon start
echo "@@ step 2: eidnara daemon stop under the slip, then as the organization itself"
run acme-as-globex eidnara daemon stop
state "behind the slipped eidnara daemon stop"
run globex eidnara daemon start
run acme eidnara daemon stop
run acme eidnara daemon start
echo "@@ step 3: eidnara daemon restart and eidnara-host restart under the slip"
run acme-as-globex eidnara daemon restart
run acme-as-globex "$HOSTBIN" restart
run acme "$HOSTBIN" restart
state "behind the restarts"
echo "@@ step 4: search rebuild under the slip and as the organization itself"
run acme-as-globex "$HOSTBIN" search rebuild
run acme "$HOSTBIN" search rebuild
echo "@@ step 5: the variable left out under the first organization's HOME: what the status says, and its remedy taken"
run acme-noxdg eidnara daemon doctor
run acme-noxdg eidnara daemon start
run acme-noxdg "$HOSTBIN" workspace show --workspace ws-1
run acme-noxdg eidnara projects
run acme-noxdg "$HOSTBIN" stop
