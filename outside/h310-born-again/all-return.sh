#!/bin/bash
# all-return.sh: the first holder returns behind each ending (run.sh with H310_RETURN=1), and on a data root that
# was removed whole and made anew (the README's "Removing what Eidnara stored"), which holds nothing of it.
set -uo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
. "$here/env.sh"
export H310_RETURN=1
"$here/run.sh" t-e0 none once
"$here/run.sh" t-x1 erase once
"$here/run.sh" t-d1 delete once
"$here/run.sh" t-d2 delete restart
"$here/run.sh" t-s1 sessiondelete once
"$here/run.sh" t-s2 sessiondelete restart
"$here/run.sh" t-ds1 delete+sessiondelete once
"$here/run.sh" t-ds2 delete+sessiondelete restart
# the data root removed whole: a new, empty root under a daemon of its own
rm -rf "$SCR/t-new" "$SCR/ans/t-new"; mkdir -m 700 "$SCR/t-new"; mkdir -p "$SCR/ans/t-new"
hstart t-new; sleep 1
"$here/return.sh" t-new t-new acme "$SCR/w/acme/app" kesh > "$SCR/ans/t-new/second.log" 2>&1
sleep 1; hstop t-new; rm -rf "$SCR/t-new"
echo "t-new (the data root removed and made anew, the first holder returns): done"; cat "$SCR/ans/t-new/return.txt"
