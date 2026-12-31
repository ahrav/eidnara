#!/usr/bin/env bash
# Outside seat h385: reads the traces that census.sh left and prints, for two organizations, every place
# outside the organization's own directory that a system call of its processes names, with how it was used.
# Usage: census-report.sh <rundir>   (prints a table: use, organizations that named it, calls, place)
set -u
S=$(cat "$HOME/research/outside/scratch-path.txt")
run=$1
for i in 1 2; do
    cat "$run/o$i"/trace-*.txt | awk -v org="$run/o$i" -v build="$S" -v i="$i" '
    {
        line = $0
        sub(/^[0-9]+ +/, "", line)
        call = line
        sub(/\(.*/, "", call)
        if (call ~ /^<\.\.\./ || call ~ /^---/ || call ~ /^\+\+\+/) next
        use = "read"
        if (call ~ /^(mkdir|mkdirat|unlink|unlinkat|rename|renameat|renameat2|link|linkat|symlink|symlinkat|chmod|fchmodat|chown|fchownat|lchown|truncate|utime|utimes|utimensat|mknod|mknodat)$/) use = "write"
        if (call ~ /^open(at|at2)?$/ && line ~ /O_(WRONLY|RDWR|CREAT|TRUNC|APPEND)/) use = "write"
        if (call == "bind") use = "bind"
        if (call == "connect") use = "connect"
        if (call == "execve") use = "exec"
        if (call ~ /^(memfd_create|shmget|shmat|semget|msgget|mq_open)$/) use = "ipc"
        rest = line
        n = 0
        while (match(rest, /@?"[^"]*"/)) {
            s = substr(rest, RSTART, RLENGTH)
            rest = substr(rest, RSTART + RLENGTH)
            abstract = (substr(s, 1, 1) == "@")
            gsub(/^@?"|"$/, "", s)
            if (call == "execve" && n > 0) break
            n++
            if (call ~ /^(memfd_create|mq_open)$/) { place = call ":" s }
            else if (abstract) { place = "abstract-socket:" s }
            else if (substr(s, 1, 1) == "/") { place = s }
            else continue
            if (index(place, org "/") == 1 || place == org) continue
            if (index(place, build "/") == 1) place = "<scratch>" substr(place, length(build) + 1)
            seen[use "\t" place]++
        }
    }
    END { for (k in seen) printf "%s\t%s\t%d\n", i, k, seen[k] }'
done | sort | awk -F'\t' '
    { key = $2 "\t" $3; orgs[key] = orgs[key] $1; calls[key] += $4 }
    END { for (k in orgs) printf "%s\t%s\t%d\n", (orgs[k] == "12" ? "both" : "org" orgs[k]), k, calls[k] }' |
    sort -t "$(printf '\t')" -k2,2 -k1,1 -k3,3
