#!/bin/bash
# h343 cases c2 to c7, each under a data root of its own; run as: cases2.sh <case>
. "$(dirname "$0")/lib.sh"

c1p() { # two workspaces, the evidence of both published ahead of the act; A erases, then B
  case_begin c1p
  put ws-a twin; A=$OID; put ws-b twin; B=$OID
  wait_published 4; dump "before any act"
  until_done erase-record --workspace ws-a --key "$A" --operator h343
  dump "behind A's erase"; look "B behind A's erase" ws-b "$B"
  restart; dump "behind a restart"; look "A behind restart" ws-a "$A"; look "B behind restart" ws-b "$B"
  until_done erase-record --workspace ws-b --key "$B" --operator h343
  dump "behind B's erase"; restart; dump "behind the second restart"
  case_end
}
c2() { # one workspace, the same words under two names
  case_begin c2
  put ws-a first; A=$OID; put ws-a second; B=$OID
  wait_published 4; dump "before any act"
  look "both before" ws-a "$A"
  until_done erase-record --workspace ws-a --key "$A" --operator h343
  dump "behind the erase of the first"; look "first" ws-a "$A"; look "second" ws-a "$B"; show --workspace ws-a
  restart; dump "behind a restart"; look "second behind restart" ws-a "$B"
  case_end
}
c3() { # the workspace's memory and one principal's own memory hold the same words
  case_begin c3
  put ws-a shared; A=$OID
  put ws-a mine '"author":"alice","own":true,'; B=$OID
  wait_published 4; dump "before any act"
  look "p-1 reads" ws-a "$A" p-1 2; look "alice reads own" ws-a "$B" alice 2
  say "== act: the workspace's record is erased with no --principal"
  until_done erase-record --workspace ws-a --key "$A" --operator h343
  dump "behind the erase of the workspace's"; look "alice reads own" ws-a "$B" alice 2; look "p-1 reads" ws-a "$A" p-1 2
  show --workspace ws-a
  restart; look "alice behind restart" ws-a "$B" alice 2
  say "== act: alice's own record is erased with --principal alice"
  until_done erase-record --workspace ws-a --key "$B" --operator h343 --principal alice
  dump "behind the erase of alice's"; restart; dump "behind the second restart"
  case_end
}
c3r() { # as c3, the other order: the principal's own first
  case_begin c3r
  put ws-a shared; A=$OID
  put ws-a mine '"author":"alice","own":true,'; B=$OID
  wait_published 4
  say "== act: alice's own record is erased with --principal alice"
  until_done erase-record --workspace ws-a --key "$B" --operator h343 --principal alice
  dump "behind the erase of alice's"; look "p-1 reads the workspace's" ws-a "$A" p-1 2; look "alice reads" ws-a "$A" alice 2
  restart; look "p-1 behind restart" ws-a "$A" p-1 2
  case_end
}
c4() { # two workspaces; A deletes its whole memory
  case_begin c4
  put ws-a twin; A=$OID; put ws-b twin; B=$OID
  wait_published 4; dump "before any act"
  until_done delete-memory --workspace ws-a --operator h343
  dump "behind A's delete-memory"; look "A" ws-a "$A"; look "B" ws-b "$B"; show --workspace ws-a; show --workspace ws-b
  restart; dump "behind a restart"; look "B behind restart" ws-b "$B"
  say "== A states the same words again under a new name"
  put ws-a again; A2=$OID; wait_published 4; dump "A stated again"
  say "== act: B deletes its whole memory"
  until_done delete-memory --workspace ws-b --operator h343
  dump "behind B's delete-memory"; look "A2" ws-a "$A2"; look "B" ws-b "$B"
  restart; look "A2 behind restart" ws-a "$A2"; dump "behind the second restart"
  case_end
}
c4c() { # control of c4: no twin
  case_begin c4c
  put ws-a twin; A=$OID
  wait_published 2
  until_done delete-memory --workspace ws-a --operator h343
  dump "control behind delete-memory"
  case_end
}
c5() { # two workspaces; A is archived and restored
  case_begin c5
  put ws-a twin; A=$OID; put ws-b twin; B=$OID
  wait_published 4
  act archive --workspace ws-a --operator h343
  look "A archived" ws-a "$A"; look "B" ws-b "$B"; show --workspace ws-a; show --workspace ws-b
  dump "A archived"
  restart; look "A archived, behind restart" ws-a "$A"; look "B behind restart" ws-b "$B"
  say "== act: B erases its record while A is archived"
  until_done erase-record --workspace ws-b --key "$B" --operator h343
  dump "B erased, A archived"
  act restore --workspace ws-a --operator h343
  look "A restored" ws-a "$A"; dump "A restored"
  case_end
}
c6() { # two workspaces; A retires its record (its text stays), then B erases
  case_begin c6
  put ws-a twin; A=$OID; put ws-b twin; B=$OID
  wait_published 4
  seed "{\"workspace\":\"ws-a\",\"existing_project\":false,\"write\":{\"retire\":{\"memory\":{\"object_id\":\"$A\",\"revision\":1}}}}"
  sleep 10; dump "A retired"; look "A retired" ws-a "$A"; look "B" ws-b "$B"
  say "== act: B erases its record; A's retired row holds the same words"
  until_done erase-record --workspace ws-b --key "$B" --operator h343
  dump "behind B's erase"; restart; dump "behind a restart"
  say "== act: A erases its retired record"
  until_done erase-record --workspace ws-a --key "$A" --operator h343
  dump "behind A's erase"
  case_end
}
c7() { # two workspaces; A corrects its record to other words, then B erases
  case_begin c7
  put ws-a twin; A=$OID; put ws-b twin; B=$OID
  wait_published 4
  seed "{\"workspace\":\"ws-a\",\"existing_project\":false,\"write\":{\"correct\":{\"predecessor\":{\"object_id\":\"$A\",\"revision\":1},\"memory\":{\"category\":\"FACT\",\"summary\":\"the harbor opens at seven now\",\"rationale\":\"a later word\",\"source_kind\":\"user\",\"lineage\":\"eidnara_memory\"}}}}"
  sleep 10; dump "A corrected"; look "A corrected" ws-a "$A"; look "B" ws-b "$B"
  until_done erase-record --workspace ws-b --key "$B" --operator h343
  dump "behind B's erase"; look "A" ws-a "$A"; restart; dump "behind a restart"
  case_end
}
"$1"
