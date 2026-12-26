#!/usr/bin/env bash
# Seat h144: the table of store states against what a caller and an operator are told, from a run of states.sh.
# Usage: bash table.sh <OUT of states.sh>
set -u
OUT=${1:?usage: table.sh <out dir>}
cd "$OUT" || exit 1
STATES="level level-again one-write hundred-writes hundred-foreign-writes restarted corrected rebuild-asked disabled disabled-five-writes restored restored-written"

# What happened since the caller's last answer, as states.sh made it: `same` where nothing that the caller may see
# changed, `moved` where records of its workspace were added or corrected, `back` where the store is a copy that
# does not hold what the caller was last answered from.
truth() {
    case $1 in
        level-again | hundred-foreign-writes | restarted | rebuild-asked | disabled) echo same ;;
        one-write | hundred-writes | corrected | disabled-five-writes) echo moved ;;
        restored | restored-written) echo back ;;
    esac
}

# The scalar members of a JSON value as "path=value" lines, without the members named in $2 (a jq array of paths).
members() {
    jq -r --argjson drop "${2:-[]}" '
        [paths(scalars) as $p | select(($p | map(tostring) | join(".")) as $n | $drop | index($n) | not)
            | "\($p | map(tostring) | join("."))=\(getpath($p) | tojson)"] | .[]' "$1" 2>/dev/null | sort
}

# moved <state> <suffix> <drop>: the members of <state>.<suffix>.json that differ from level's, as "name: old -> new".
moved() {
    local out
    out=$(join -t= -a1 -a2 -e '(absent)' -o 0,1.2,2.2 <(members "level.$2.json" "$3") <(members "$1.$2.json" "$3") |
        awk -F= '$2 != $3 { printf "%s%s: %s -> %s", sep, $1, $2, $3; sep = "; " }')
    printf '%s' "${out:-none}"
}

today() { jq -c 'del(.request_id) | del(.sources[].as_of)' "$1.find.json"; }

printf '%s\n' "state | since the caller's last answer | the answer's members of today say | bytes of the Find's line | as_of | the position says | Read of the pair the caller held"
printf '%s\n' "--- | --- | --- | --- | --- | --- | ---"
held="" last="" right_today=0 right_position=0 states=0 positions=0
for s in $STATES; do
    as_of=$(jq -r '.sources[0].as_of // "absent"' "$s.find.json")
    if [ -z "$last" ]; then
        says_today="(first answer)" says_position="(first answer)" was="(first answer)"
    else
        was=$(truth "$s")
        states=$((states + 1))
        if [ "$(today "$s")" = "$(today "$last")" ]; then says_today=same; else says_today=moved; fi
        [ "$says_today" = "$was" ] && right_today=$((right_today + 1))
        if [ "$as_of" = absent ] || [ -z "$held" ]; then
            says_position="(no position)"
        else
            positions=$((positions + 1))
            if [ "$as_of" -eq "$held" ]; then
                says_position=same
            elif [ "$as_of" -gt "$held" ]; then
                says_position=moved
            else
                says_position=back
            fi
            [ "$says_position" = "$was" ] && right_position=$((right_position + 1))
            says_position="$says_position ($held -> $as_of)"
        fi
    fi
    if [ -f "$s.read.json" ]; then
        read_told=$(jq -r 'if .outcome == "content" then "content, revision \(.revision): \(.content.summary)" else "\(.outcome)\(if .revision then ", names revision \(.revision)" else "" end)" end' "$s.read.json")
    else
        read_told="(no pair held yet)"
    fi
    printf '%s | %s | %s | %s | %s | %s | %s\n' "$s" "$was" "$says_today" "$(wc -c < "$s.find.json")" "$as_of" "$says_position" "$read_told"
    [ "$as_of" = absent ] || held=$as_of
    last=$s
done
printf '\nof %s states behind the first answer, the members of today say what happened in %s' "$states" "$right_today"
[ "$positions" -eq 0 ] || printf ', and the position in %s of %s' "$right_position" "$positions"
printf '\n\n%s\n' "state | Find's answer: members that differ from level's | host.status kernel block: members that differ from level's | search status: members that differ | host status (the command): members that differ"
printf '%s\n' "--- | --- | --- | --- | ---"
for s in $STATES; do
    printf '%s | %s | %s | %s | %s\n' "$s" \
        "$(moved "$s" find '["request_id"]')" \
        "$(moved "$s" kernel '["kernel.sampled_at_ms"]')" \
        "$(moved "$s" search '[]')" \
        "$(moved "$s" status '[]')"
done
