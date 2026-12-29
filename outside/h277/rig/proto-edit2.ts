// The prototype's tests: the three tests that ticket #2070 wrote to hold "revise, archive and merge under an earlier id
// answer as today" now hold the new answer (no memory changed, the newest version named), and the seat's own test
// reads the two notes back in a fixed order.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/src/packages/opencode-plugin/src/tools/eidnara-memory/execute.test.ts";
let t = readFileSync(file, "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`not found: ${from.slice(0, 70)}`);
    t = t.replace(from, to);
};
swap(
    `    )("%s under an earlier id is refused as before: it changes no memory and looks for no newest version", async (action, args) => {`,
    `    )("%s under an earlier id is refused: it changes no memory and names the newest version", async (action, args) => {`,
);
swap(
    `        await expect(run(client, action, args, \`call-\${action}-earlier\`)).rejects.toThrow(
            \`memory not found or not visible from this project: \${id("1")}\`,
        );
        expect(transport.methods()).not.toContain("kernel.chain");
        expect(stored()).toBe(before);`,
    `        await expect(run(client, action, args, \`call-\${action}-earlier\`)).rejects.toThrow(
            \`\${id("1")} is an earlier version of \${id("2")}: a correction replaced it since you read it, and nothing was written. Read \${id("2")} with eidnara_memory get, then act on the newest version.\`,
        );
        expect(transport.methods().filter((method) => method === "kernel.chain")).toHaveLength(1);
        expect(stored()).toBe(before);`,
);
swap(
    `        expect(await summaries(client, "2", "3")).toEqual([
            \`\${id("2")} Version 2.\`,
            \`\${id("3")} Version 3.\`,
        ]);`,
    `        expect((await summaries(client, "2", "3")).sort()).toEqual([
            \`\${id("2")} Version 2.\`,
            \`\${id("3")} Version 3.\`,
        ]);`,
);
writeFileSync(file, t);
console.log("execute.test.ts changed");
