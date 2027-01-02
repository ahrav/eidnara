#!/usr/bin/env bash
# Outside seat h717 (explore, fields), 2 January 2027: the hand-over of one workspace's memory between data roots, read as
# a compiler reads its bootstrap: the export of an import has to be the file again. No model is called.
#
#   run1.ts  a generated workspace beside a twin of equal names on three data roots; export, import, export twice over;
#            the three files compared byte for byte, and every answer of the twin's open sessions before and behind each act
#   run2.ts  the same at the bound of one file (8,192 revisions) and one revision past it, with a neighbour's Find and
#            write timed during each act
#   run3.ts  a mistyped id, a seeded name that the import brought, a session open before the import, a person not named,
#            another id on two roots
#   run4.ts  the prototype's guard (H717_CMD names the command built from this branch)
#   run5.ts  a host's put sent again under its write_id behind a hand-over under the same id (H717_GW names the gateway)
#   run6.ts  the import cut short: its process killed, or the daemon stopped under it, then the same command to its end
#   run7.ts  a project named by its folder, on the same path under another data root and as a clone at another path
#   run8.ts  another workspace's alias of the subject, asked behind each act
#   run9.ts  the time of one put as a workspace grows to 24,000 memories
#   run10.ts a project's file read in under another project's folder (H717_PROTO names the branch's command)
#   run5b.ts a correct and a retire sent again behind a hand-over
#   run11.ts the same import started two and three times at once
#   run12.ts an import that names 8 to 1,100 persons
#   run13.ts a neighbour workspace's new sessions, its open session and the operator's show, each second of such an import
#   run14.ts the same probes, and an archive and restore of a third workspace, each second of a delete of 24,000 memories
#   run15.ts sixteen sessions of two workspaces bound, and each of the operator's commands on a third workspace
#   run16.ts fifteen sessions bound and an import of 8,192 lines under way: a sixteenth session and a second command
#   run17.ts an archive and an export under three sessions that write without a pause
#
# H717_SCRATCH is a directory of your own, 60 bytes or fewer in its path; H717_PAYLOAD is a payload built by the README's
# Install block (packages/host-linux-x64-gnu). Each daemon gets a data root under the scratch directory and an empty
# configuration directory there.
set -euo pipefail
: "${H717_SCRATCH:?a scratch directory of your own}"
: "${H717_PAYLOAD:?the directory of a built payload}"
cd -P "$(dirname "$0")"
PATH=/opt/node/line-24/bin:$PATH bun "${1:-run1}.ts"
