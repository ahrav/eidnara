#!/bin/bash
# The wall time of one headless run of Claude Code under each arm (seat h374): bash time-series.sh <rounds> <out.tsv>
# Arms, one run of each a round, in an order that turns by one each round:
#   none-a, none-b  no hook registered (the same arm twice: the spread of the same build against itself)
#   log             the six hooks registered, every switch off: the hook program reads the event and writes its line
#   offer           capture, the typed text handed in, no work asked for
#   stop            capture, the leased work run at Stop on the scripted model
#   select          the Find for the typed text and the Reads, on standard output
#   both            select and capture with the work at Stop
# Every arm has the tool mode registered as the README gives it. The prompt names one stored rule's word.
source /data/tsw/tmp/h374.zWOxLu/rig/claude-env.sh
rounds=$1; out=$2
arms=(none-a none-b log offer stop select both)
prompt="Please push my change to the branch h374main."
cd $S/proj || exit 9
printf 'round\tarm\twall_ms\texit\n' > "$out"
for r in $(seq 1 "$rounds"); do
  for i in $(seq 0 6); do
    arm=${arms[$(( (i + r) % 7 ))]}
    unset H374_CAPTURE H374_WORK H374_SELECT
    case $arm in
      none-a|none-b) rm -f $HOME/.claude/settings.json ;;
      *) cp $S/rig/settings-hooks.json $HOME/.claude/settings.json ;;
    esac
    case $arm in
      offer) export H374_CAPTURE=1 H374_WORK=none ;;
      stop) export H374_CAPTURE=1 H374_WORK=stop ;;
      select) export H374_SELECT=1 ;;
      both) export H374_SELECT=1 H374_CAPTURE=1 H374_WORK=stop ;;
    esac
    echo "time-$arm" > $S/peer/cell
    t0=$(date +%s%N)
    CLAUDE_CODE_MCP_STARTUP_WAIT_MS=20000 timeout 120 claude -p "$prompt" --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read" < /dev/null > /dev/null 2>&1
    rc=$?
    t1=$(date +%s%N)
    printf '%s\t%s\t%s\t%s\n' "$r" "$arm" "$(( (t1 - t0) / 1000000 ))" "$rc" >> "$out"
  done
done
cp $S/rig/settings-hooks.json $HOME/.claude/settings.json
