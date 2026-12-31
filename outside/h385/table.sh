#!/usr/bin/env bash
# Outside seat h385: one line a run from the records that orgs.sh and oneroot.sh leave.
# Usage: table.sh <rundir>...
# Columns: run, N, finds, finds that are not the answer isolation requires, reads, reads that answer another
# organization's text, reads by outcome, distinct keys of the first statement, median start ms, median ready ms,
# and per daemon at rest and behind the reads (30 s later): PSS, anonymous, file-backed, huge pages (MB, mean),
# threads, descriptors; the gateway's PSS (MB, mean); bytes of a root at rest and of the build's copy in it (MB, mean).
set -u
median() { sort -n | awk '{a[NR]=$1} END{if (NR) print (NR%2) ? a[(NR+1)/2] : int((a[NR/2]+a[NR/2+1])/2); else print "-"}'; }
for run in "$@"; do
    rec=$run/records
    name=$(basename "$run")
    if [ -f "$rec/rest.tsv" ] && [ "$(awk -F'\t' '{print NF; exit}' "$rec/rest.tsv")" = 6 ]; then
        # orgs.sh: i, "ms status state", ready, proc row, root bytes, generation bytes
        n=$(wc -l <"$rec/rest.tsv")
        start=$(cut -f2 "$rec/rest.tsv" | cut -d' ' -f1 | median)
        ready=$(cut -f3 "$rec/rest.tsv" | median)
        rest=$(cut -f4 "$rec/rest.tsv" | awk '{p+=$2; a+=$3; f+=$4; h+=$8; t+=$9; d+=$10} END{printf "%.1f %.1f %.1f %.1f %.1f %.1f", p/NR/1024, a/NR/1024, f/NR/1024, h/NR/1024, t/NR, d/NR}')
        work=$(cut -f2 "$rec/work-30s.tsv" | awk '{p+=$2; a+=$3; f+=$4; h+=$8; t+=$9; d+=$10} END{printf "%.1f %.1f %.1f %.1f %.1f %.1f", p/NR/1024, a/NR/1024, f/NR/1024, h/NR/1024, t/NR, d/NR}')
        gate=$(cut -f3 "$rec/work-30s.tsv" | awk '{p+=$2} END{printf "%.1f", p/NR/1024}')
        disk=$(awk -F'\t' '{r+=$5; g+=$6} END{printf "%.2f %.2f", r/NR/1e6, g/NR/1e6}' "$rec/rest.tsv")
        keys=$(cut -f2 "$rec/seeds.tsv" | sort -u | wc -l)
    else
        n=$(wc -l <"$rec/seeds.tsv")
        start=$(cut -f1 "$rec/rest.tsv" | cut -d' ' -f1)
        ready=$(cut -f2 "$rec/rest.tsv")
        rest=$(cut -f3 "$rec/rest.tsv" | awk '{printf "%.1f %.1f %.1f %.1f %d %d", $2/1024, $3/1024, $4/1024, $8/1024, $9, $10}')
        work=$(awk -F'\t' '$1=="daemon"{print $2}' "$rec/work-30s.tsv" | awk '{printf "%.1f %.1f %.1f %.1f %d %d", $2/1024, $3/1024, $4/1024, $8/1024, $9, $10}')
        gate=$(awk -F'\t' '$1!="daemon"{print $2}' "$rec/work-30s.tsv" | awk '{p+=$2} END{printf "%.1f", p/NR/1024}')
        disk=$(awk -F'\t' '{printf "%.2f %.2f", $4/1e6, $5/1e6}' "$rec/rest.tsv")
        keys=$(cut -f2 "$rec/seeds.tsv" | sort -u | wc -l)
    fi
    finds=$(wc -l <"$rec/matrix.tsv")
    wrong=$(awk -F'\t' '$4 != $5' "$rec/matrix.tsv" | wc -l)
    reads=$(wc -l <"$rec/reads.tsv")
    foreign=$(awk -F'\t' '$4 == "content" && $5 != "org" $1' "$rec/reads.tsv" | wc -l)
    outcomes=$(cut -f4 "$rec/reads.tsv" | sort | uniq -c | awk '{printf "%s%s=%s", (NR > 1 ? "," : ""), $2, $1}')
    printf '%s\tN=%s\tfinds=%s\twrong=%s\treads=%s\tforeign=%s\t%s\tkeys=%s\tstart_ms=%s\tready_ms=%s\trest[pss anon file thp thr fd]=%s\twork=%s\tgateway_pss=%s\tdisk[root gen]=%s\n' \
        "$name" "$n" "$finds" "$wrong" "$reads" "$foreign" "$outcomes" "$keys" "$start" "$ready" "$rest" "$work" "$gate" "$disk"
done
