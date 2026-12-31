# A fourth rule, by arithmetic over the records: the task prints, in the place of the record that it used, the first
# record named since that the query names ahead of it and that is at least 50 hundredths alike. `meets`: the record that
# it then prints is what the person expects. `switched`: histories in which it took another record; `wrongly`: of those,
# the ones in which the record it left was the expected one.
def taken($h):
  [range(0; $h.listed.since | length) as $i
   | select($h.listed.alike[$i] >= 50 and (($h.listed.since_ahead | index($h.listed.since[$i])) != null))
   | $h.listed.since[$i]] | first // null;
[inputs] | {
  n: length,
  tip: (map(select(.resumed.meets)) | length),
  clean: (map(select(.clean.meets)) | length),
  meets: (map(. as $h | (taken($h)) as $t | select(if $t != null then $t == $h.expected else $h.listed.meets end)) | length),
  switched: (map(. as $h | select(taken($h) != null)) | length),
  wrongly: (map(. as $h | select(taken($h) != null and $h.listed.meets)) | length)
}
