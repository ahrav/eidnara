#!/bin/sh
# Outside seat h392: the tables of a records' directory that run-all.sh filled.
# usage: tables.sh <name of the records' directory>
# Writes into /home/tsw/research/outside/records/<name>/: rounds.tsv (every round line once), family-table.tsv (change
# by provider: rounds, variants, variants of cases that the provider passes, variants the loader refused, results
# turned), refused.tsv, turns.tsv, bases.txt (the digest of each base run's results by provider), kill-tree.tsv and
# kill-seat.tsv (the planted defects: files that fail as written, and places that turn from a pass, beyond those that
# turn under no defect).
name="$1"
out="/data/tsw/tmp/h392.HC42rX/$name"
rec="/home/tsw/research/outside/records/$name"
mkdir -p "$rec"
cat "$out"/*.tsv | grep '^round' > "$rec/rounds.tsv"
cat "$out"/*.tsv | grep '^turn' > "$rec/turns.tsv"
cat "$out"/*.tsv | grep '^refused' | sort -u > "$rec/refused.tsv"
cat "$out"/*.tsv | grep '^base' > "$rec/bases.tsv"
grep -v -e 'planted-' -e 'fault-' "$rec/rounds.tsv" | awk -F'\t' '
function fam(l) {
  if (l ~ /^rename-/) { split(l, p, "-"); return "rename " p[2]; }
  if (l ~ /^swap-/) return "swap";
  if (l ~ /^rebind-/) return "rebind";
  if (l ~ /^restart-/) return "restart";
  if (l ~ /^alone-/) return "alone";
  if (l ~ /^frame-/) return "frame";
  if (l ~ /^twin-/) return "twin";
  if (l ~ /^second-binding-/) return "second-binding";
  if (l ~ /^second-session-/) return "second-session";
  return l;
}
{
  f = fam($3); t = $2; key = f "\t" t; rounds[key]++;
  for (i = 4; i <= NF; i++) {
    split($i, kv, "=");
    if (kv[1] == "applied") applied[key] += kv[2];
    if (kv[1] == "of_passing") passing[key] += kv[2];
    if (kv[1] == "refused") refused[key] += kv[2];
    if (kv[1] == "turned") turned[key] += kv[2];
  }
}
END {
  n = split("control,rename workspace,rename principal,rename hostsession,rename directory,rename gateway,rename alias,rename writeid,rename memory,rename call,frame,twin,swap,stutter-same,stutter-equal,rebind,restart,bind-order,find-order,deadlines,query-case,query-spaces,query-repeat,query-words,text-case,second-binding,second-session,reversed,alone", order, ",");
  m = split("scripted.release,scripted-both.release,client.release,pinned.release,tip.release,tip-client.release,scripted-write.version-2,tip.version-2", tags, ",");
  printf "change";
  for (j = 1; j <= m; j++) printf "\t%s", tags[j];
  printf "\n";
  for (i = 1; i <= n; i++) {
    f = order[i]; printf "%s", f;
    for (j = 1; j <= m; j++) {
      key = f "\t" tags[j];
      printf "\t%d/%d/%d/%d/%d", rounds[key], applied[key], passing[key], refused[key], turned[key];
      tr[j] += rounds[key]; ta[j] += applied[key]; tp[j] += passing[key]; tf[j] += refused[key]; tt[j] += turned[key];
    }
    printf "\n";
  }
  printf "total";
  for (j = 1; j <= m; j++) printf "\t%d/%d/%d/%d/%d", tr[j], ta[j], tp[j], tf[j], tt[j];
  printf "\n";
}' > "$rec/family-table.tsv"
for tag in scripted.release scripted-both.release client.release pinned.release tip.release tip-client.release \
  scripted-write.version-2 tip.version-2; do
  for f in "$out"/reports/"$tag".base-*.json; do
    jq -c '[.cases[] | del(.name)]' "$f" | sha256sum | cut -c1-16
  done | sort | uniq -c | awk -v tag="$tag" '{printf "%s\t%s base runs with the results %s\n", tag, $1, $2}'
done > "$rec/bases.txt"
kills() {
  # kills <prefix> <the wrapper with no defect> <the defects>
  prefix="$1"; none="$2"; shift 2
  for dir in release version-2; do
    grep '^turn' "$out/$prefix-$none.$dir.0.tsv" | awk -F'\t' '$7=="{\"result\":\"pass\"}" {print $3"\t"$5}' \
      | sort -u > "$rec/.none.keys"
    for d in "$@"; do
      fixed=$(jq -r --slurpfile none "$out/reports/$prefix-$none.$dir.base-0.json" \
        '[range(0; .cases|length) as $i | select($none[0].cases[$i].result=="pass" and .cases[$i].result!="pass") | $i] | length' \
        "$out/reports/$prefix-$d.$dir.base-0.json")
      grep '^turn' "$out/$prefix-$d.$dir.0.tsv" | awk -F'\t' '$7=="{\"result\":\"pass\"}" {print $3"\t"$5}' \
        | sort -u > "$rec/.d.keys"
      places=$(comm -23 "$rec/.d.keys" "$rec/.none.keys" | wc -l)
      cases=$(comm -23 "$rec/.d.keys" "$rec/.none.keys" | cut -f2 | sort -u | wc -l)
      by=$(comm -23 "$rec/.d.keys" "$rec/.none.keys" | cut -f1 | sed 's/-[0-9][0-9]$//' | sort | uniq -c | sort -rn \
        | awk '{printf "%s x%s ", $2, $1}')
      printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$dir" "$d" "$fixed" "$places" "$cases" "$by"
    done
  done
  rm -f "$rec/.none.keys" "$rec/.d.keys"
}
kills planted Inert ChangedOneHop StaleContent DropsLastAtLimit SwapsTopTwo CompleteUnderBound DirectoryMaps \
  ExpiryForAnyCategory ExpiredReadsMissing CaseSensitive RebindKeepsFirst RefusedBindBinds ForeignHandleServes \
  > "$rec/kill-tree.tsv"
kills fault None UnstableOrder SessionReuse NeighbourTakesAPlace PrefixScope QueryCache SourcesOrder \
  PositionalOperations SpaceTerm RepeatedTerm TwinDedup > "$rec/kill-seat.tsv"
grep -h 'h392 lane' "$out"/logs/lane.*.log > "$rec/lane.txt"
cp "$out/logs/parts.txt" "$rec/parts.txt"
