def first1(re): ([.steps[] | select(.step|test(re))] | .[0]);
def said1(re): ((first1(re).said // "") | split("\n") | map(select(length>0)) | .[0] // "" | .[0:70]);
def code: if test("^[0-9]+ memor") then (capture("^(?<n>[0-9]+) memor").n + " m")
  elif test("has no memory to list") then "none"
  elif test("internal error") then "X1"
  elif test("memory store did not open") then "X5"
  elif test("store failed or lost its lease") then "X2"
  elif test("while the store opens") then "X3"
  elif test("cancelled before it completed") then "X4"
  elif test("^NO ANSWER") then "(rig: no answer)"
  elif . == "-" then "-"
  else .[0:50] end;
def cnt(re): ((first1(re).count // "-") | code);
def del: (first1("^A07").said // "") | gsub("\n"; " ") |
  if test("\"state\":\"pending\"") then "pending"
  elif test("\"state\":\"done\"") then "done"
  elif test("daemon_unreachable") then "refused: daemon_unreachable"
  elif test("store_starting") then "unknown: store_starting"
  elif test("store_unavailable") then "refused: store_unavailable"
  elif test("insecure managed directory component") then "refused: insecure managed directory component"
  elif . == "" then "-" else .[0:60] end;
def copy: (first1("^A06").said // "") | gsub("\n"; " ") |
  if test("THE COPY IS A LINK") then "a link alone, 0 files"
  elif test("files in the copy") then (capture("links not followed: (?<f>[0-9]+) links in the copy: (?<l>[0-9]+)") | if .l == "0" then "\(.f) files" else "\(.f) files, \(.l) link in the place of a directory" end)
  elif . == "" then "-" else .[0:50] end;
def srch(re): ((first1(re).answered // "-") | gsub("\n"; " ") |
  if test("Found [0-9]+ results") then ("found " + capture("Found (?<n>[0-9]+) results").n)
  elif test("No results found") then "found 0"
  elif test("internal error") then "X1"
  elif test("store failed or lost its lease") then "X2"
  elif test("while the store opens") then "X3"
  else .[0:50] end);
def st(re): said1(re) | sub("Daemon (status|start|stop): "; "") | sub(" \\((not_running|wedged|healthy)\\)"; "") | sub("running \\((?<r>[a-z_]+)\\)"; "\(.r)") | sub("unavailable \\(data_dir_insecure\\)"; "data_dir_insecure");
def told: (((first1("-old: opened$").toldAtOpen // []) | .[0] // "nothing") | sub("^\\[[a-z ]*\\] "; "") |
  if test("daemon is not up yet") then "N1"
  elif test("its daemon did not start \\(wedged\\)") then "N2"
  elif test("Capture incomplete") then "N3"
  elif test("its daemon did not start \\(data_dir_insecure\\)") then "N4"
  elif test("Eidnara refuses its data root") then "N4"
  else .[0:70] end);
[ $p, $pl,
  "status0=" + st("^A01"), "told=" + told,
  "rulesAtStart=" + ((first1("-old: opened$").firstRequest.rules // []) | length | tostring),
  "shop0=" + cnt("COUNT shop, at the start"),
  "rule=" + (((first1("^wait: the extractor named zarquon40").extractorNamed) // "-") | tostring),
  "search=" + srch("-old: a search"),
  "fold=" + ((first1("FOLD").foldedAtTurn // "-") | tostring),
  "shop1=" + cnt("COUNT shop, behind the rule"),
  "status1=" + st("^A03"),
  "depot1=" + cnt("COUNT depot, behind the project.s first"),
  "copy=" + copy, "delete=" + del,
  "depotD=" + cnt("COUNT depot, behind the project.s deletion"),
  "shopD=" + cnt("COUNT shop, behind its deletion"),
  "shopR=" + cnt("COUNT shop, behind the restore"),
  "depotR=" + cnt("COUNT depot, behind the restore"),
  "npm=" + ((first1("^A11").said // "") | (capture("npm exit (?<e>[0-9]+)").e // "-")),
  "shopU=" + cnt("COUNT shop, behind the update"),
  "ruleU=" + (((first1("^wait: the extractor named zarquon41").extractorNamed) // "-") | tostring),
  "depotU=" + cnt("COUNT depot, behind the update"),
  "end=" + st("^A16"),
  "stop=" + ((((first1("^A17").said // "") | split("\n") | map(select(test("^Daemon"))) | .[0]) // "-") | sub("Daemon (status|start|stop): "; "") | sub(" \\((not_running|wedged)\\)"; "") | sub("unavailable \\(data_dir_insecure\\)"; "data_dir_insecure"))
] | join(" | ")
