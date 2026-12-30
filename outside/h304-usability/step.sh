#!/bin/bash
# step.sh <name> <command...> : runs the command, keeps its output, its status and its seconds under ~/research/outside/steps/
name="$1"; shift
out="/home/tsw/research/outside/steps/$name.log"
start=$(date -u +%s)
{
  echo "# step: $name"
  echo "# cwd: $(pwd)"
  echo "# start: $(date -u +%FT%TZ)"
  echo "# command: $*"
  echo "# ---- output ----"
} > "$out"
bash -c "$*" >> "$out" 2>&1
rc=$?
end=$(date -u +%s)
{
  echo "# ---- end ----"
  echo "# status: $rc"
  echo "# seconds: $((end-start))"
} >> "$out"
echo "step=$name status=$rc seconds=$((end-start)) log=$out"
exit $rc
