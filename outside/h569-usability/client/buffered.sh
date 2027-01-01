#!/bin/sh
# The client with its standard output behind a buffer of 64 KiB, as a language's standard library keeps one for a
# pipe: the answers leave at the end of the input alone.
bun run "$H569_FILTER" "$@" | dd ibs=512 obs=65536 status=none
