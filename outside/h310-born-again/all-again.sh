#!/bin/bash
# all-again.sh: the nine lives of the tip and the nine in which the first holder returns, a second time, for the
# count of facts in which two runs of one life differ. The answers go to $SCR/ans/<tag>/ again.
set -uo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
"$here/all.sh"
"$here/all-return.sh"
