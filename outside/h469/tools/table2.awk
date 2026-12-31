# table2.awk: one row a stage from the lines of h469_dead_rows_table: results and median ms a question, the page, the seeding.
/^h469 version=/ {
  delete f
  for (i = 2; i <= NF; i++) { n2 = index($i, "="); if (n2 > 0) f[substr($i, 1, n2 - 1)] = substr($i, n2 + 1) }
  key = f["made"]
  if (!(key in seen)) { seen[key] = 1; order[++n] = key }
  if ($6 == "page") { page[key] = f["median_ms"]; seed[key] = f["seeding_s"] }
  else if ($6 == "store") { }
  else { q = f["find"]; med[key, q] = f["median_ms"]; res[key, q] = f["results"]; out[key, q] = f["outcome"]; first[key, q] = f["first_ms"] }
}
END {
  for (i = 1; i <= n; i++) { k = order[i]
    gsub(/[{}]/, "", res[k, "term-8"]); gsub(/[{}]/, "", res[k, "term-16"]); gsub(/[{}]/, "", res[k, "absent-8"])
    gsub(/"/, "", out[k, "term-8"]); gsub(/"/, "", out[k, "term-16"]); gsub(/"/, "", out[k, "absent-8"])
    printf "| %s | %s | %s of 8, %s | %s of 8, %s | %s, %s | %s | %s | %s | %s | %s |\n", label, k, res[k, "term-8"], out[k, "term-8"], res[k, "term-16"], out[k, "term-16"], res[k, "absent-8"], out[k, "absent-8"], first[k, "term-8"], med[k, "term-8"], med[k, "term-16"], med[k, "absent-8"], page[k] }
}
