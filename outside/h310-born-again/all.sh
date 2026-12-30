#!/bin/bash
# all.sh: every ending, one life each, in turn (they share the project path, so none runs beside another).
set -uo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
"$here/run.sh" e0 none once
"$here/run.sh" r1 retire once
"$here/run.sh" x1 erase once
"$here/run.sh" d1 delete once
"$here/run.sh" d2 delete restart
"$here/run.sh" s1 sessiondelete once
"$here/run.sh" s2 sessiondelete restart
"$here/run.sh" ds1 delete+sessiondelete once
"$here/run.sh" ds2 delete+sessiondelete restart
