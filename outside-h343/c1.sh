#!/bin/bash
# h343 cases c1 and c1c: two workspaces hold the same words; one erases its record. Control: no twin.
. "$(dirname "$0")/lib.sh"

case_begin c1
put ws-a twin; A=$OID
put ws-b twin; B=$OID
sleep 2
dump "before any act"
look "A before" ws-a "$A"; look "B before" ws-b "$B"
say "== act: A erases its record (repeated until done)"
until_done erase-record --workspace ws-a --key "$A" --operator h343
dump "behind A's erase"
look "A behind A's erase" ws-a "$A"; look "B behind A's erase" ws-b "$B"
show --workspace ws-a; show --workspace ws-b
restart
dump "behind a restart"
look "A behind restart" ws-a "$A"; look "B behind restart" ws-b "$B"
say "== A's erase sent again behind the restart"
act erase-record --workspace ws-a --key "$A" --operator h343
say "== act: B erases its record too (the last holder)"
until_done erase-record --workspace ws-b --key "$B" --operator h343
dump "behind B's erase"
look "B behind B's erase" ws-b "$B"
restart
dump "behind the second restart"
case_end

case_begin c1c
put ws-a twin; A=$OID
sleep 2
dump "control before"
say "== act: A erases its record, no twin stands"
until_done erase-record --workspace ws-a --key "$A" --operator h343
dump "control behind A's erase"
case_end
