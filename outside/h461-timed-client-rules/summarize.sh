#!/bin/sh
# Reads the tables that `timed-tester run` wrote into <out dir> and prints, for each program, how many schedules
# failed and by which part of the model, and then a smallest set of schedules, found greedily, that fails every
# planted fault. Usage: summarize.sh <out dir>
set -u
out="$1"
printf 'program\tschedules\tfailed\tpassed on the second run\tfirst\tsecond\tthird\tBind\tids\textra\tend\n'
for table in "$out"/*.tsv; do
    awk -F'\t' -v program="$(basename "$table" .tsv)" '
        NR > 1 && ($2 == "pass" || $2 == "FAIL" || $2 == "pass-on-retry") {
            n++
            if ($2 == "FAIL") failed++
            if ($2 == "pass-on-retry") retried++
            if ($8 ~ /first: /) first++
            if ($8 ~ /second: /) second++
            if ($8 ~ /third: /) third++
            if ($8 ~ /Bind: /) bind++
            if ($8 ~ /ids: /) ids++
            if ($8 ~ /extra: /) extra++
            if ($8 ~ /end: /) end++
        }
        END { printf "%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\n", program, n, failed, retried, first, second, third, bind, ids, extra, end }
    ' "$table"
done
echo
echo "a smallest set of schedules, found greedily, that fails every planted fault:"
awk -F'\t' '
    FNR == 1 { program = FILENAME; sub(/.*\//, "", program); sub(/\.tsv$/, "", program); next }
    program ~ /^planted-/ && program != "planted-none" && $2 == "FAIL" { fails[$1, program] = 1; schedules[$1] = 1; open[program] = 1 }
    END {
        for (;;) {
            best = ""; most = 0
            for (schedule in schedules) {
                count = 0
                for (program in open) if ((schedule, program) in fails) count++
                if (count > most || (count == most && count > 0 && schedule < best)) { most = count; best = schedule }
            }
            if (most == 0) break
            line = best ":"
            for (program in open) if ((best, program) in fails) { line = line " " program; delete open[program] }
            print "  " line
        }
        for (program in open) print "  no schedule fails " program
    }
' "$out"/*.tsv
