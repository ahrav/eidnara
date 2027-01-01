#!/bin/bash
# Outside seat h582: what it takes a host to learn which member of a `refer` the provider refuses, with the answers
# alone. The record has the key of the first line of the record file and one field a further line. The host sends the
# whole refer, then a retire of a key it never handed in (does the binding take writes of the source now?), then the key
# with no field, then halves of the fields, each at a new order, until one field is left; it then hands the record in
# without that field and asks a Find for it. Every line and answer is printed.
# Usage: bisect.sh <eidnara-host> <data root> <config home> <home> <record file> <workspace> <out prefix>
host=$1; root=$2; config=$3; home=$4; record=$5; ws=$6; out=$7
key=$(sed -n 1p "$record"); mapfile -t fields < <(sed 1d "$record")
log=$out.gateway.stderr; tsv=$out.lines.tsv; : > "$tsv"
coproc GW { env -i PATH=/usr/bin:/bin HOME="$home" XDG_CONFIG_HOME="$config" XDG_DATA_HOME="$root" "$host" gateway 2> "$log"; }
n=0; order=0; handle=
ask() { # ask <what> <line>; sets $answer
  n=$((n+1))
  printf '%s\n' "$2" >&"${GW[1]}"
  IFS= read -r -t 70 answer <&"${GW[0]}" || answer='(no answer within 70 s)'
  printf '%s\t%s\t%s\t%s\n' "$n" "$1" "$2" "$answer" >> "$tsv"
}
refer() { # refer <what> <field>...; sets $word
  what=$1; shift; order=$((order+1))
  line=$(jq -c -n --arg h "$handle" --arg id "r-$order" --arg k "$key" --argjson o "$order" '{write:{request_id:$id,handle:$h,source:"host_references",write_id:("w-"+$id),deadline_ms:5000,refer:{key:$k,revision:1,order:$o,fields:$ARGS.positional}}}' --args "$@")
  ask "$what" "$line"; word=$(printf '%s' "$answer" | jq -r '.outcome // .refusal')
}
ask "Bind" "$(jq -c -n --arg ws "$ws" '{bind:{request_id:"b",versions:[2],workspace:$ws,principal:"p-1",host_session:"s-bisect",sources:["memory","host_references"],operations:["find","read","write","end"]}}')"
handle=$(printf '%s' "$answer" | jq -r .handle)
refer "the record as the host holds it: the key and ${#fields[@]} fields" "${fields[@]}"
if [ "$word" = denied ]; then
  ask "a retire of a key never handed in" "$(jq -c -n --arg h "$handle" '{write:{request_id:"probe",handle:$h,source:"host_references",write_id:"w-probe",deadline_ms:5000,retire:{key:"probe/never-handed-in",revision:0,order:0}}}')"
  refer "the key with no field"
  lo=0; hi=${#fields[@]}
  while [ "$word" = written ] && [ $((hi-lo)) -gt 1 ]; do
    mid=$(((lo+hi)/2))
    refer "fields $((lo+1)) to $mid" "${fields[@]:lo:mid-lo}"
    if [ "$word" = denied ]; then hi=$mid; word=written; else lo=$mid; fi
  done
  bad=$lo
  good=("${fields[@]:0:bad}" "${fields[@]:bad+1}")
  refer "the record without field $((bad+1))" "${good[@]}"
  ask "a Find for a word of the record" "$(jq -c -n --arg h "$handle" --arg q "${fields[0]}" '{find:{request_id:"f",handle:$h,query:$q,sources:["host_references"],limit:8,deadline_ms:5000}}')"
fi
exec {GW[1]}>&-; wait "$GW_PID"
awk -F'\t' '{print $1"\t"$2"\t"$4}' "$tsv" | sed 's/"handle":"[0-9a-f]\{64\}"/"handle":"<handle>"/' > "$out.table.tsv"
printf 'lines sent: %s; orders used: %s; the field found: %s (%s)\n' "$n" "$order" "$((bad+1))" "${fields[bad]}" >> "$out.table.tsv"
