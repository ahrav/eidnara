#!/bin/bash
# The person's terminal, a tmux pane of the seat's own server (socket h288): tm.sh keys <text...> | enter | cap [file] | raw <key>
S=/data/tsw/tmp/h288.RugW
T="tmux -L h288"
case "$1" in
  keys) shift; $T send-keys -t t -l "$*";;
  enter) $T send-keys -t t Enter;;
  raw) shift; $T send-keys -t t "$@";;
  cap) $T capture-pane -p -t t | sed 's/[[:space:]]*$//' | cat -s > "${2:-/dev/stdout}";;
esac
