#!/bin/bash
# walk9.sh: the forms that a script reads (--json), and the search commands left over, as the first organization and
# under the slip, on the prototype build (these forms are the tip's: the prototype changes none of them).
. ~/research/outside/h480/rig.sh
for who in acme acme-as-globex; do
  run "$who" eidnara daemon status --json
  run "$who" eidnara daemon stop --json
  run "$who" eidnara daemon start --json
  run "$who" eidnara projects --json
  run "$who" "$HOSTBIN" search abandon --operator op-1 --reason drill
  run "$who" "$HOSTBIN" search recover --authorization operator:ticket-1
done
echo "@@ the second organization takes its daemon back"
run globex eidnara daemon restart
