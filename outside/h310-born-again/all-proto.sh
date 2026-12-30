#!/bin/bash
# all-proto.sh: every ending again under the prototype's build, with a second holder that states the generation.
# H310_BUILD names the staged prototype; the answers go to $SCR/ans/p-<tag>/.
set -uo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export H310_STATE_GENERATION=1
: "${H310_BUILD:?set H310_BUILD to the staged build of the prototype}"
"$here/run.sh" p-e0 none once
"$here/run.sh" p-r1 retire once
"$here/run.sh" p-x1 erase once
"$here/run.sh" p-d1 delete once
"$here/run.sh" p-d2 delete restart
"$here/run.sh" p-s1 sessiondelete once
"$here/run.sh" p-s2 sessiondelete restart
"$here/run.sh" p-ds1 delete+sessiondelete once
"$here/run.sh" p-ds2 delete+sessiondelete restart
