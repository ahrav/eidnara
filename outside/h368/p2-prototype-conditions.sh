#!/bin/sh
# The prototype under the conditions of runs 2 and 2b that failed a case on the tip.
S=$1
one=/data/tsw/checkout/outside/h368/one.sh
export H368_BINS=$S/bins-proto2 EIDNARA_TEST_SEEDER_BIN=/data/tsw/checkout/target/debug/examples/test_seeder
long=$S/v/$(printf 'l%.0s' $(seq 1 60))
( TMPDIR=$long H368_DATA_PARENT=$long $one $S/p2 tmpdir-long-60-real real v1 )
( TMPDIR=$S/w/checkout/tmp $one $S/p2 tmpdir-in-a-git-init-real-v2 real v2 )
( ulimit -n 96; $one $S/p2 nofile-96-pinned pinned v1; $one $S/p2 nofile-96-real real v1 )
( ulimit -n 128; $one $S/p2 nofile-128-pinned pinned v1 )
