# Sums the write calls of a "strace -f -y -s 0" trace by the path of the descriptor, and counts the syncs.
# A call that another thread's line cuts in two ("<unfinished ...>", "<... resumed>") is joined by its thread.
function tally(name, path, ret) {
    sub(/^.*\/host-data\//, "host-data/", path)
    sub(/socket:\[[0-9]+\]/, "socket", path); sub(/pipe:\[[0-9]+\]/, "pipe", path)
    sub(/\.tmp$|\.lease\.[A-Za-z0-9]+$/, ".tmp*", path); sub(/\.json\.[0-9]+\.[0-9a-f]+\.tmp\*$/, ".json.tmp*", path)
    sub(/\.dir-[0-9]+\.tmp\*$/, ".dir.tmp*", path)
    if (name ~ /sync/) syncs[path]++
    else if (name == "ftruncate") truncs[path]++
    else if (ret > 0) { bytes[path] += ret; calls[path]++ }
    seen[path] = 1
}
{
    pid = $1
    if (match($0, /(write|pwrite64|writev|pwritev|pwritev2|fsync|fdatasync|ftruncate|sync_file_range)\([0-9]+<[^>]*>/)) {
        call = substr($0, RSTART, RLENGTH)
        name = call; sub(/\(.*/, "", name)
        path = call; sub(/^[^<]*</, "", path); sub(/>$/, "", path)
        if ($0 ~ /<unfinished \.\.\.>$/) { openName[pid] = name; openPath[pid] = path; next }
        n = split($0, parts, /\) = /)
        if (n < 2) next
        tally(name, path, parts[n] + 0)
    } else if ($0 ~ /<\.\.\. [a-z0-9_]+ resumed>/ && (pid in openName)) {
        n = split($0, parts, /\) = /)
        if (n >= 2) tally(openName[pid], openPath[pid], parts[n] + 0)
        delete openName[pid]; delete openPath[pid]
    }
}
END {
    for (p in seen) printf "%10d bytes %6d calls %4d syncs %2d truncates  %s\n", bytes[p], calls[p], syncs[p], truncs[p], p
}
