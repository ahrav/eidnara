#!/bin/bash
# Seat h288's changes to its own cell.ts, in order: (1) a decide argument and a tag argument; (2) diagnostics where the
# first session's capture was not read: /eidnara-status, the daemon's log and the plugin's log are kept.
f=/data/tsw/tmp/h288.RugW/rig/cell.ts
sed -i 's|const \[laneName, port, direction, place, kind, build, corr = "typed"\] = process.argv.slice(2) as \[string, string, "PO" \| "OP", "repo" \| "plain", "H" \| "D" \| "K" \| "U", "rel" \| "tip", string \| undefined\];|const [laneName, port, direction, place, kind, build, corr = "typed", decide = "typed", tag = ""] = process.argv.slice(2) as [string, string, "PO" \| "OP", "repo" \| "plain", "H" \| "D" \| "K" \| "U", "rel" \| "tip", string \| undefined, string \| undefined, string \| undefined];|' $f
sed -i 's|const cell = `${direction}-${place}-${kind}-${build}${corr === "typed" ? "" : `-${corr}`}`;|const cell = `${direction}-${place}-${kind}-${build}${corr === "typed" ? "" : `-${corr}`}${decide === "typed" ? "" : `-d${decide}`}${tag ? `-${tag}` : ""}`;|' $f
sed -i 's|^const DECISION = "We deploy from the release branch only.";|const DECISION = decide === "tool" ? "Record this decision with the memory tool: We deploy from the release branch only." : "We deploy from the release branch only.";|' $f
sed -i 's|    await h1.quit();\n    const decisionId|XX|' $f
