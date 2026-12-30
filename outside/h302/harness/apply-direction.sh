#!/bin/bash
# Seat h302: the direction prototype, applied to the tree of another release so that its plugin can be run in the grid.
# It makes the same edits as the branch's commit on the default branch's tip, by the lines both trees hold.
# Usage: apply-direction.sh <tree> <file of earlier wire words, as release/earlier-wire-words.json>
set -eu
tree=$1; words=$2
cp "$words" "$tree/release/earlier-wire-words.json"
cd "$tree/packages/opencode-plugin/src"

awk '
/^import hostRelease from "\.\.\/\.\.\/\.\.\/\.\.\/\.\.\/release\/host-release\.json";$/ { print "import earlierWireWords from \"../../../../../release/earlier-wire-words.json\";"; print; next }
/^const FIXED_MODULES: ReadonlyArray<\{$/ && !done {
  print "export type DaemonAge = \"earlier\" | \"not_known\";"
  print ""
  print "export function daemonAge(wireDigest: string | undefined): DaemonAge {"
  print "    if (wireDigest === undefined) return \"earlier\";"
  print "    return Object.hasOwn(earlierWireWords.words, wireDigest) ? \"earlier\" : \"not_known\";"
  print "}"
  print ""
  done=1
}
{ print }
' shared/host-lifecycle/compatibility.ts > compatibility.ts.new
mv compatibility.ts.new shared/host-lifecycle/compatibility.ts

awk '
/^\/\*\* For the daemon of a `host\.connection_file`, which `eidnara daemon stop` does not end\. \*\/$/ && !done {
  print; getline; print; getline; print; getline; print
  print ""
  print "export const NAMED_DAEMON_OF_A_BUILD_NOT_KNOWN_NOTICE ="
  print "    \"Eidnara is off in this process: the daemon that your host.connection_file names is of a build that this install \" +"
  print "    \"does not know, as a newer release is (incompatible_daemon). Update this install to the daemon'"'"'s release and open \" +"
  print "    \"the harness again. Or, to go back, stop the daemon where it was started and start this install'"'"'s there.\";"
  done=1; next
}
/^        foreignDaemon: \(\) => once\("foreign daemon", NAMED_DAEMON_OF_ANOTHER_BUILD_NOTICE, true\),$/ {
  print "        foreignDaemon: (age?: DaemonAge) =>"
  print "            once("
  print "                \"foreign daemon\","
  print "                age === \"not_known\""
  print "                    ? NAMED_DAEMON_OF_A_BUILD_NOT_KNOWN_NOTICE"
  print "                    : NAMED_DAEMON_OF_ANOTHER_BUILD_NOTICE,"
  print "                true,"
  print "            ),"
  next
}
/^import \{ isPersistentStartRefusal, RETRIED_TIMEOUT_REASONS \} from "\.\/contract";$/ { print "import type { DaemonAge } from \"./compatibility\";"; print; next }
{ print }
' shared/host-lifecycle/start-notice.ts > start-notice.ts.new
mv start-notice.ts.new shared/host-lifecycle/start-notice.ts

sed -i 's|^    reportForeignDaemon?: () => void;$|    reportForeignDaemon?: (age?: DaemonAge) => void;|; s|^    onForeignDaemon?: () => void;$|    onForeignDaemon?: (age?: DaemonAge) => void;|; s|^    start.reportForeignDaemon = () => options.onForeignDaemon?.();$|    start.reportForeignDaemon = (age) => options.onForeignDaemon?.(age);|; s|^        if (this.connectionOrigin === "explicit") this.demandStart?.reportForeignDaemon?.();$|        if (this.connectionOrigin === "explicit") {\n            this.demandStart?.reportForeignDaemon?.(daemonAge(status.wireDigest));\n        }|' hooks/context/module-transport.ts
sed -i 's|^import { evaluateWire } from "../../shared/host-lifecycle/compatibility";$|import {\n    type DaemonAge,\n    daemonAge,\n    evaluateWire,\n} from "../../shared/host-lifecycle/compatibility";|' hooks/context/module-transport.ts
sed -i 's|^    onForeignDaemon: () => {$|    onForeignDaemon: (age) => {|; s|^        startRefusals.foreignDaemon();$|        startRefusals.foreignDaemon(age);|' index.ts ../../pi-plugin/src/index.ts
grep -c 'daemonAge' shared/host-lifecycle/compatibility.ts hooks/context/module-transport.ts
grep -c 'NAMED_DAEMON_OF_A_BUILD_NOT_KNOWN_NOTICE' shared/host-lifecycle/start-notice.ts
