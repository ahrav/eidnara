#!/bin/bash
# sesrows.sh <who> <session id>: rows that the Memory Store keeps under a session id, by table (read-only).
. /home/tsw/research/outside/rig/drv.sh
who=$1 sid=$2
for t in $(sq $who "select name from sqlite_master where type='table';"); do
  has=$(sq $who "select count(*) from pragma_table_info('$t') where name='session_id';")
  [ "$has" = "1" ] || continue
  n=$(sq $who "select count(*) from $t where session_id='$sid';" 2>/dev/null)
  [ "${n:-0}" != "0" ] && echo "$t=$n"
done | tr '\n' ' '
echo
