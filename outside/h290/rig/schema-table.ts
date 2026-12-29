// Outside seat h290: the schema's keys as one Markdown table, for the fourth table request.
// usage: bun outside/h290/rig/schema-table.ts
import { readFileSync } from "node:fs";

const rows = readFileSync("outside/h290/tables/schema-classes.tsv", "utf8").split("\n").filter(Boolean).slice(1).map((line) => line.split("\t"));
console.log("| Key | Default | Read | Whose file |");
console.log("|---|---|---|---|");
for (const [path = "", , byDefault = "", , read = "", user = ""] of rows) {
    const shown = byDefault === "(none)" || byDefault === "null" ? "unset" : byDefault.length > 40 ? `${byDefault.slice(0, 37)}...` : byDefault;
    console.log(`| \`${path}\` | ${shown.replace(/\|/g, "\\|")} | ${read === "read" ? "yes" : "no: accepted without effect"} | ${user ? "the user's alone" : ""} |`);
}
