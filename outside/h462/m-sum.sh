#!/usr/bin/env bash
# Outside seat h462: one block of the records of each state, for reading side by side.
R=/home/tsw/research/outside/h462/m
for id in "$@"; do
  d=$R/$id
  [ -d "$d" ] || { echo "== $id: no record"; continue; }
  echo "== $id  [$(tr '\n' ' ' < "$d/state.txt")]"
  [ -f "$d/prep.txt" ] && sed 's/^/  prep| /' "$d/prep.txt" | cut -c1-220
  for n in doctor1 doctor2-force doctor3; do
    grep -E 'No conflicts|Conflict|Not repairable|Fixed|Still unresolved|Leaving|Restart OpenCode|Run .doctor --force|No compaction manager|unresolved|Eidnara is disabled' "$d/$n.txt" \
      | grep -v 'A running Eidnara daemon' | sed 's/^[^A-Za-z]*//' | cut -c1-230 | sed "s/^/  $n| /"
  done
  echo "  wrote| $(grep -c '^[<>]' "$d/written.diff") line(s): $(grep '^[<>]' "$d/written.diff" | cut -c21- | sort -u | tr '\n' ' ')"
  for n in oc1 oc2; do
    grep -E '^exit|^effective|opencode-dcp|oh-my|conflict|disabled' "$d/$n.txt" | cut -c1-260 | sed "s/^/  $n| /"
  done
done
