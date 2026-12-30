#!/bin/bash
# The wall time of one headless run of Claude Code under the hook's first and last form (seat h374):
#   bash time-series-2.sh <rounds> <out.tsv>
# Arms, one run of each a round, in an order that turns by one each round:
#   none-a, none-b  no hook registered (the same arm twice: the spread of the same build against itself)
#   log             the six hooks registered, every switch off
#   first           the first form: the typed text handed in at the submit, the leased work inside the Stop hook
#   last            the last form: the submit noted, the turn's end settled and worked by a process of the hook's own
# Every arm has the tool mode registered as the README gives it. The prompt holds no marked word, so no arm adds a
# memory; the run's wall time ends when the harness exits, which in the last form is before its work has ended.
source /data/tsw/tmp/h374.zWOxLu/rig/claude-env.sh
rounds=$1; out=$2
arms=(none-a none-b log first last)
prompt="Please look at the layout of this directory."
cd $S/proj || exit 9
printf 'round\tarm\twall_ms\texit\n' > "$out"
for r in $(seq 1 "$rounds"); do
  for i in $(seq 0 4); do
    arm=${arms[$(( (i + r) % 5 ))]}
    unset H374_CAPTURE H374_WORK H374_SELECT H374_OFFER_AT H374_HOST_SESSION H374_SPOOL
    case $arm in
      none-a|none-b) rm -f $HOME/.claude/settings.json ;;
      *) cp $S/rig/settings-hooks.json $HOME/.claude/settings.json ;;
    esac
    case $arm in
      first) export H374_CAPTURE=1 H374_WORK=stop ;;
      last) export H374_CAPTURE=1 H374_OFFER_AT=stop H374_WORK=detach H374_HOST_SESSION=claude-code H374_SPOOL=1 ;;
    esac
    echo "time2-$arm" > $S/peer/cell
    t0=$(date +%s%N)
    CLAUDE_CODE_MCP_STARTUP_WAIT_MS=20000 timeout 120 claude -p "$prompt" --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read" < /dev/null > /dev/null 2>&1
    rc=$?
    t1=$(date +%s%N)
    printf '%s\t%s\t%s\t%s\n' "$r" "$arm" "$(( (t1 - t0) / 1000000 ))" "$rc" >> "$out"
    sleep 0.4
  done
done
cp $S/rig/settings-hooks.json $HOME/.claude/settings.json
