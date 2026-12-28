// gwread.ts BIN ROOT OUT: through `BIN gateway` on the data root ROOT (whose daemon runs), under version 1 of the
// portable contract, binds each of the fill's two projects as an existing project, sends one Find for the tag of
// every line of the fill and one Read for every key a Find answered, and writes each answer to OUT without its
// request id and handle, one line an answer, so that two builds' files can be compared line by line.
import { writeFileSync } from "node:fs";
import { Gw } from "./gw.ts";

const [bin, root, out] = process.argv.slice(2) as [string, string, string];
const S = process.env.H184_S as string;
const pad = (n: number) => String(n).padStart(3, "0");
const tags: Record<string, string[]> = {
    pa: [
        ...Array.from({ length: 100 }, (_, n) => `pia${pad(n)}`),
        ...Array.from({ length: 100 }, (_, n) => `oca${pad(n)}`),
        ...Array.from({ length: 30 }, (_, n) => `pin${pad(n)}`),
        ...Array.from({ length: 8 }, (_, n) => `piw${pad(n)}`),
        ...Array.from({ length: 8 }, (_, n) => `ocw${pad(n)}`),
        ...Array.from({ length: 6 }, (_, n) => `ocg${pad(n)}`),
        "smk000", "smk001", "correction", "marrow pipeline", "port", "canary cluster", "sifter", "session store", "prefix", "revised",
    ],
    pb: [
        ...Array.from({ length: 30 }, (_, n) => `pib${pad(n)}`),
        ...Array.from({ length: 30 }, (_, n) => `ocb${pad(n)}`),
        ...Array.from({ length: 5 }, (_, n) => `pbn${pad(n)}`),
        "port", "prefix",
    ],
};
const strip = (raw: string): string => {
    const answer = JSON.parse(raw) as Record<string, unknown>;
    delete answer.request_id;
    delete answer.handle;
    return JSON.stringify(answer);
};
const lines: string[] = [];
const counts = { finds: 0, keys: 0, reads: 0, complete: 0 };
for (const [project, queries] of Object.entries(tags)) {
    const gw = new Gw(root, bin, { HOME: `${S}/home`, XDG_CONFIG_HOME: `${S}/home/.config` });
    const bound = await gw.bind({
        versions: [1],
        workspace: `h184-${project}`,
        principal: "h184-person",
        host_session: `h184-${project}-session`,
        sources: ["memory"],
        operations: ["find", "read"],
        directory: `${S}/${project}`,
        existing_project: true,
    });
    const handle = String(bound.handle);
    const { handle: _handle, request_id: _id, ...shown } = bound;
    lines.push(`${project} bind ${JSON.stringify(shown)}`);
    for (const query of queries) {
        const { raw, answer } = await gw.call("find", { handle, query, sources: ["memory"], limit: 32, deadline_ms: 5000 });
        counts.finds += 1;
        if (answer.outcome === "complete") counts.complete += 1;
        lines.push(`${project} find ${query} ${strip(raw)}`);
        for (const result of (answer.results ?? []) as Array<{ key: string; revision: string }>) {
            counts.keys += 1;
            const read = await gw.call("read", { handle, source: "memory", key: result.key, revision: result.revision, deadline_ms: 5000 });
            counts.reads += 1;
            lines.push(`${project} read ${query} ${strip(read.raw)}`);
        }
    }
    await gw.close();
}
writeFileSync(out, `${lines.join("\n")}\n`);
console.log(JSON.stringify({ out, lines: lines.length, ...counts }));
