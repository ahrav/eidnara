#!/bin/bash
# wordscan.sh ROOT: for each made-up marker of seat h187, the files under ROOT (the harness closures left out) that
# hold it as plain bytes, with the count of occurrences. A raw scan: it also sees free pages and a write-ahead log.
root=$1
markers="h187rulepi h187ruleoc h187waitpi h187waitoc h187tooloutpi h187tooloutoc h187filebodypi h187filebodyoc k4-notes-pi k4-notes-oc h187foldfirstoc h187foldoc0 h187notepi001 h187noteoc001 h187notedismpi002 h187notedismoc002 h187stalepi h187staleoc h187delruleoc h187delplainoc h187deltooloutoc h187delpromptoc h187delnoteoc h187delrulepi h187delplainpi h187laterpi h187lateroc"
for m in $markers; do
  total=0; where=""
  while IFS= read -r f; do
    n=$(grep -a -o "$m" "$f" | wc -l)
    if [ "$n" -gt 0 ]; then total=$((total+n)); where="$where ${f#$root/}=$n"; fi
  done < <(find "$root" -type f -not -path '*/harness-closures/*')
  echo "$m total=$total$where"
done
