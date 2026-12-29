// needles.ts LAB...: one line a lab for the search tool's answers, which differ from run to run in their dense
// lane: for each query the route that answered (F the fused ranking, L the legacy snapshot scan, H history alone,
// 0 no memory part) and whether a result holds the query's own word (y) or not (n), with the count of results.
import { readFileSync } from "node:fs";
import { join } from "node:path";

const S = "/data/tsw/tmp/h268.CwYOBU";
for (const lab of process.argv.slice(2)) {
    let surfaces: Record<string, string>;
    try {
        surfaces = JSON.parse(readFileSync(join(S, "surfaces", `${lab}.json`), "utf8"));
    } catch {
        console.log(`${lab}: no surfaces`);
        continue;
    }
    const cells: string[] = [];
    for (const key of Object.keys(surfaces).filter((name) => name.startsWith("search.")).sort()) {
        const [, reader, query] = key.split(".") as [string, string, string];
        const text = surfaces[key] as string;
        const word = (query.split(" ")[0] as string).toLowerCase();
        const lines = text.split("\n");
        const route = /legacy snapshot scan/.test(text) ? "L" : /fused ranking/.test(text) || /match=fused/.test(text) ? "F" : /Found \d+ results/.test(text) ? "?" : "0";
        const body = lines.filter((line) => !/^Found \d+ results for|^No results found for|^Memory: /.test(line)).join("\n").toLowerCase();
        const hit = body.includes(word) ? "y" : "n";
        const found = /Found (\d+) results/.exec(text)?.[1] ?? "0";
        const stale = /stale/i.test(body) ? "s" : "";
        const history = /summar/i.test(body) ? "h" : "";
        cells.push(`${reader}:${word}=${route}${hit}${found}${stale}${history}`);
    }
    console.log(`${lab} ${cells.join(" ")}`);
}
