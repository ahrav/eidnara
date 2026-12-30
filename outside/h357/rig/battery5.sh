#!/bin/bash
# battery5.sh: the seeding put that creates a workspace's memory, with one slip each (seat h357).
S=/data/tsw/tmp/h357.yZYnu0; cd $S; t() { rig/t.sh "$@"; }
t H01-put-id-alpha-dir-beta a 'a first memory for alpha; the directory of the neighbour in the statement' @rig/lines/H01
t H02-put-typo a 'a memory for the workspace alpha; two letters swapped in the id' @rig/lines/H02
t H02b-show-typo a 'what the slip made' 'host workspace show --workspace alhpa'
t H03-put-no-existing-project a 'a memory for the project at $P/alpha; existing_project left out' @rig/lines/H03
t H04-put-existing-false a 'a memory for the project at $P/alpha; existing_project false' @rig/lines/H04
t H04b-where a 'where the two statements before went: the id alone, and the id beside the directory' 'host workspace show --workspace alpha; host workspace show --workspace alpha --directory $P/alpha'
t H05-put-existing-no-dir a 'a memory for the project at $P/alpha; the directory left out' @rig/lines/H05
t H06-put-below-root a 'a memory for a folder below the root of the project at $P/alpha' @rig/lines/H06
t H07-put-other-root b 'a memory for the workspace alpha of root a; the shell of root b' @rig/lines/H07
t H08-put-id-alone a 'a memory for the workspace alpha; neither directory nor existing_project' @rig/lines/H08
t H09-put-beta-dir-alpha-false a 'a memory for beta; alpha'"'"'s directory left in the statement, existing_project false' @rig/lines/H09
t H09b-where a 'where it went' 'host workspace show --workspace beta; host workspace show --workspace beta --directory $P/alpha'
rig/census.sh
