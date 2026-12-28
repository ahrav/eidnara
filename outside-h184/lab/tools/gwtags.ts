// gwtags.ts BIN ROOT OUT PROJECT:PREFIX:COUNT...: as gwread.ts, for tags PREFIX000 to PREFIX<COUNT-1> of each named
// project directory under <S>: one Find a tag and one Read a key, each answer without its request id and handle.
import { writeFileSync } from "node:fs";
import { Gw } from "./gw.ts";

const [bin, root, out, ...sets] = process.argv.slice(2) as [string, string, string, ...string[]];
const S = process.env.H184_S as string;
const strip = (raw: string): string => {
    const answer = JSON.parse(raw) as Record<string, unknown>;
    delete answer.request_id;
    delete answer.handle;
    return JSON.stringify(answer);
};
const lines: string[] = [];
const counts: Record<string, { finds: number; found: number; reads: number; content: number }> = {};
for (const set of sets) {
    const [project, prefix, count] = set.split(":") as [string, string, string];
    const gw = new Gw(root, bin, { HOME: `${S}/home`, XDG_CONFIG_HOME: `${S}/home/.config` });
    const bound = await gw.bind({ versions: [1], workspace: `h184-${project}`, principal: "h184-person", host_session: `h184-${project}-${prefix}`, sources: ["memory"], operations: ["find", "read"], directory: `${S}/${project}`, existing_project: true });
    const tally = (counts[set] = { finds: 0, found: 0, reads: 0, content: 0 });
    for (let n = 0; n < Number(count); n += 1) {
        const query = `${prefix}${String(n).padStart(3, "0")}`;
        const { raw, answer } = await gw.call("find", { handle: bound.handle, query, sources: ["memory"], limit: 32, deadline_ms: 5000 });
        tally.finds += 1;
        const results = (answer.results ?? []) as Array<{ key: string; revision: string }>;
        if (results.length > 0) tally.found += 1;
        lines.push(`${project} find ${query} ${strip(raw)}`);
        for (const result of results) {
            const read = await gw.call("read", { handle: bound.handle, source: "memory", key: result.key, revision: result.revision, deadline_ms: 5000 });
            tally.reads += 1;
            if (read.answer.outcome === "content") tally.content += 1;
            lines.push(`${project} read ${query} ${strip(read.raw)}`);
        }
    }
    await gw.close();
}
writeFileSync(out, `${lines.join("\n")}\n`);
console.log(JSON.stringify(counts));
