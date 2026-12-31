// Outside seat h442: whether each `file#name` citation of one Markdown file names a definition, by the repository's own reader.
import { readFileSync, existsSync } from "node:fs";
import { definedNames, findDefinitionCitations } from "../../scripts/check-doc-anchors.ts";
const root = process.argv[3] ?? ".";
for (const citation of findDefinitionCitations(readFileSync(process.argv[2], "utf8"))) {
    const path = `${root}/${citation.path}`;
    const stands = existsSync(path) && definedNames(citation.path, readFileSync(path, "utf8")).has(citation.name);
    console.log(`${stands ? "ok  " : "MISS"} ${citation.path}#${citation.name}`);
}
