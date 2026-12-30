#!/bin/bash
# battery3.sh: empty variables, lines from history behind a changed state, and the shell of another data root (seat h357).
S=/data/tsw/tmp/h357.yZYnu0; cd $S; t() { rig/t.sh "$@"; }
t E01-ws-unset-quoted a 'archive the workspace in $WS; the variable is not set in this shell' 'host workspace archive --workspace "$WS" --operator op-1 2>&1 | head -2; echo "exit of host: ${PIPESTATUS[0]}"'
t E02-ws-unset-bare a 'the same, unquoted' 'host workspace archive --workspace $WS --operator op-1 2>&1 | head -2; echo "exit of host: ${PIPESTATUS[0]}"'
t E03-ws-part-unset a 'archive the workspace team-$TEAM; TEAM is not set' 'host workspace archive --workspace "team-$TEAM" --operator op-1'
t E04-dir-part-unset a 'archive the project at $P/$NAME; NAME is not set' 'host workspace archive --workspace alpha --directory "$P/$NAME" --operator op-1'
t E04b-dir-part-unset-delete a 'delete the memory of the project at $P/$NAME; NAME is not set' 'host workspace delete-memory --workspace alpha --directory "$P/$NAME" --operator op-1'
t E05-dir-dropped a 'delete the memory of the project in $DIR; a script that adds --directory only where DIR is set, and DIR is not set' 'host workspace delete-memory --workspace alpha ${DIR:+--directory "$DIR"} --operator op-1'
rig/reset.sh > /dev/null
t E06-dir-unset-bare a 'archive the project in $DIR; unquoted and not set' 'host workspace archive --workspace alpha --directory $DIR --operator op-1 2>&1 | head -2; echo "exit of host: ${PIPESTATUS[0]}"'
t E07-operator-unset a 'archive alpha as $USER; USER is not set, as under cron' 'host workspace archive --workspace alpha --operator "$USER" 2>&1 | head -2; echo "exit of host: ${PIPESTATUS[0]}"'
t E08-dir-all-unset a 'archive the project at $ROOT/alpha; ROOT is not set' 'host workspace archive --workspace alpha --directory "$ROOT/alpha" --operator op-1'
t F01-restore-the-neighbour a 'alpha is archived (by the line before, not shown); end its archive; the neighbour'"'"'s id typed' 'host workspace archive --workspace alpha --operator op-1 >/dev/null 2>&1; host workspace restore --workspace beta --operator op-1'
t F01b-show a 'read alpha back' 'host workspace show --workspace alpha'
t F02-archive-again-other-operator a 'a second operator archives alpha, which op-1 archived at the time above' 'sleep 2; host workspace archive --workspace alpha --operator op-2; host workspace show --workspace alpha'
t F03-restore-twice a 'the restore line taken twice from history' 'host workspace restore --workspace alpha --operator op-1; host workspace restore --workspace alpha --operator op-1'
t F04-delete-archived a 'delete the memory of an archived workspace, then read it' 'host workspace archive --workspace alpha-2 --operator op-1 >/dev/null 2>&1; host workspace delete-memory --workspace alpha-2 --operator op-1; host workspace show --workspace alpha-2'
rig/reset.sh > /dev/null
t G01-other-root-show b 'the count of the workspace alpha of root a; the shell is the one of root b' 'host workspace show --workspace alpha'
t G02-other-root-archive b 'archive the workspace alpha of root a; the shell is the one of root b' 'host workspace archive --workspace alpha --operator op-1'
rig/reset.sh > /dev/null
t G03-other-root-delete-project b 'delete the memory of the project at $P/alpha in root a; the shell is the one of root b' 'host workspace delete-memory --workspace alpha --directory $P/alpha --operator op-1'
rig/reset.sh > /dev/null
t G04-no-root-show none 'the count of alpha; XDG_DATA_HOME is not set in this shell' 'host workspace show --workspace alpha'
t G05-no-root-archive none 'archive alpha; XDG_DATA_HOME is not set in this shell' 'host workspace archive --workspace alpha --operator op-1'
t G06-relative-root none 'archive alpha; XDG_DATA_HOME holds a relative path' 'XDG_DATA_HOME=a host workspace archive --workspace alpha --operator op-1'
t G07-which-root a 'which data root does this shell act on? each command of the host that reports on the daemon, searched for the data root'"'"'s path (the string h357.yZYnu0 stands in it)' 'for c in status probe --version release-info; do printf "%s: %s bytes, lines that hold the path of the data root: %s\n" "$c" "$(host $c 2>&1 | wc -c)" "$(host $c 2>&1 | grep -c "h357.yZYnu0")"; done; host status | jq -c "{state,reason,members:(keys)}"'
t G08-empty-root none 'archive alpha; XDG_DATA_HOME is set and empty' 'XDG_DATA_HOME= host workspace archive --workspace alpha --operator op-1'
rig/reset.sh
