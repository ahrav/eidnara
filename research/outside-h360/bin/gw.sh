#!/usr/bin/env bash
# gw.sh OUTDIR BINDLINE CASEFILE
# One gateway process: sends BINDLINE, takes the handle from the answer, then sends each request line of CASEFILE
# with @H@ replaced by the handle. A line of CASEFILE that begins with "#" is the label of the request that follows.
# Writes OUTDIR/answers.tsv (label, bytes of the request line, the answer line whole) and OUTDIR/gateway.err (the
# gateway's log). Prints one row for each case with the answer cut at 400 characters.
set -u
out=$1; bindline=$2; cases=$3
. /data/tsw/tmp/h360.eVDwVg/bin/env.sh
mkdir -p "$out"
: > "$out/answers.tsv"
coproc GW { host gateway ${GWARGS:-} 2> "$out/gateway.err"; }
wfd=${GW[1]}; rfd=${GW[0]}
printf '%s\n' "$bindline" >&"$wfd"
IFS= read -r bound <&"$rfd"
printf 'bind\t%s\t%s\n' "${#bindline}" "$bound" >> "$out/answers.tsv"
handle=$(printf '%s' "$bound" | jq -r '.handle // empty')
printf 'BIND -> %s\n' "$(printf '%s' "$bound" | cut -c1-400)"
label=unnamed
while IFS= read -r line || [ -n "$line" ]; do
  case $line in
    '#'*) label=${line#\# }; continue ;;
    '') continue ;;
  esac
  req=${line//@H@/$handle}
  printf '%s\n' "$req" >&"$wfd"
  IFS= read -r answer <&"$rfd"
  bytes=$(printf '%s\n' "$req" | wc -c)
  printf '%s\t%s\t%s\n' "$label" "$bytes" "$answer" >> "$out/answers.tsv"
  printf '%-34s %8s B -> %s\n' "$label" "$bytes" "$(printf '%s' "$answer" | cut -c1-400)"
  label=unnamed
done < "$cases"
eval "exec ${wfd}>&-"
wait "$GW_PID" 2>/dev/null
echo "gateway exit=$?"
