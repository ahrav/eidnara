# One line a record: the schedule, whether a cure was walked, and what each reader held.
def held: if . == null then "no state" elif .shown != null then "\(.shown), told \(.told)" elif .status == "killed at its half-way line" then "half way" else "status \(.status): " + ([.stderr | scan("(?m)^resumed_task: (.*)$") | .[0]] | join(" / ")) end;
def readers: [(.after.shown // "not read"), (.tools_v1.shown // "not read"), (.tools_v2.shown // "not read"), (.resume_n_n|held), (.resume_n_p|held), (.resume_p_n|held), (.resume_p_p|held)];
(.cell | sub("^none:";"nnn:") | sub("^start:";"aaa:") | sub("^between:";"naa:") | sub("^late:";"nna:")) as $cell
| ($cell | split(":")) as $parts
| [$parts[0], (if .error then "ERROR" else "whole" end), (.begin_n|held), (.begin_p|held), (.before.shown // "not read")] + readers
  + (if .cure then [(if .cure.marked then "mark_stale" else "restated" end)] + (.cure|readers) else ["no cure"] end)
| join(" | ")
