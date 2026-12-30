#!/bin/bash
# probes.sh <root> <outdir>: three small questions on a running copy of the base snapshot.
#   alias.out    an alias is born again: one binding maps the alias `lib` to the first workspace and reads it; a second
#                binding of the same workspace, principal and host session maps `lib` to the neighbour's workspace
#   words.txt    what the shipped command answers for the ways of ending that the source names and it does not have
#   search.txt   what `search status` and `search rebuild` answer on this installation (no embedding model is staged)
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
root="$1"; out="$2"; mkdir -p "$out"
bind='{"versions":[1,2],"workspace":"desk","principal":"pat","host_session":"hs-1","sources":["memory","lib"],"operations":["find","read","reach","end"]}'
printf '%s\n' '{"reach":{"sources":[{"source":"lib","workspace":"tenant-acme"}]}}' '{"find_read":{"query":"keshua keshub zornua zornub","sources":["lib"]}}' '{"end":{"source":"lib"}}' '{"find_read":{"query":"keshua keshub zornua zornub","sources":["lib"]}}' > "$out/alias-1.jsonl"
printf '%s\n' '{"reach":{"sources":[{"source":"lib","workspace":"tenant-zeta"}]}}' '{"find_read":{"query":"keshua keshub zornua zornub","sources":["lib"]}}' > "$out/alias-2.jsonl"
{ echo "# binding 1: lib -> tenant-acme, a Find, an end of lib, the Find again"; gw "$root" "$bind" "$out/alias-1.jsonl"; echo "# binding 2, the same workspace, principal, host session and alias: lib -> tenant-zeta"; gw "$root" "$bind" "$out/alias-2.jsonl"; } > "$out/alias.out" 2>&1
{ for act in archive transfer restore export show list; do echo "\$ eidnara-host workspace $act --workspace tenant-acme --operator op-h310"; host "$root" workspace "$act" --workspace tenant-acme --operator op-h310 2>&1; echo "exit=$?"; done; } > "$out/words.txt"
{ for act in status rebuild; do echo "\$ eidnara-host search $act"; (cd "$SCR/w/acme/app" && host "$root" search "$act" 2>&1); echo "exit=$?"; done; } > "$out/search.txt"
