#!/bin/bash
# filelist.sh ROOT: one line a regular file under ROOT: relative path, bytes, sha256 (first 16 hex); sockets and links by their kind
cd "$1" || exit 1
find . -type f -printf '%P\n' | sort | while read -r f; do printf '%s %s %s\n' "$f" "$(stat -c %s "$f")" "$(sha256sum "$f" | cut -c1-16)"; done
find . \( -type s -o -type l -o -type p \) -printf '%P [%y]\n' | sort
find . -type d -empty -printf '%P/ [empty dir]\n' | sort
