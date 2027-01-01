#!/bin/sh
# The shell program of the second prototype's test, as a file: it hands each line to its gateway (the command in "$@")
# and each answer back, and ends behind an `end` that its gateway answered with another word than `ended`.
dir=$(mktemp -d) || exit 1
mkfifo "$dir/to" "$dir/from" || exit 1
"$@" < "$dir/to" > "$dir/from" &
exec 3> "$dir/to" 4< "$dir/from"
rm -r "$dir"
while IFS= read -r line; do
  printf '%s\n' "$line" >&3
  IFS= read -r answer <&4 || exit 1
  printf '%s\n' "$answer"
  case $line in
    '{"end":'*) case $answer in *'"outcome":"ended"'*) ;; *) exit 0 ;; esac ;;
  esac
done
