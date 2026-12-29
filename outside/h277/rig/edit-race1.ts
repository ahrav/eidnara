// Changes to the seat's own runner after its first two cells: the host's window is launched again where its daemon
// went (and the record says so), and the list is read once more at the cell's end, since a correction can land late.
import { readFileSync, writeFileSync } from "node:fs";
const swapIn = (file: string, pairs: Array<[string, string]>): void => {
    let t = readFileSync(file, "utf8");
    for (const [from, to] of pairs) {
        if (!t.includes(from)) throw new Error(`not found in ${file}: ${from.slice(0, 70)}`);
        t = t.replace(from, to);
    }
    writeFileSync(file, t);
};
swapIn("/data/tsw/tmp/h277.Cm7obu/rig/hands.ts", [
    [
        `        await this.up();\n        const result = (await this.ask("tools/call", { name, arguments: args })) as { structuredContent?: unknown; content?: Array<{ text?: string }> } | string;\n        if (typeof result === "string") return { answer: result, texts: [] };`,
        `        await this.up();\n        let result = (await this.ask("tools/call", { name, arguments: args })) as { structuredContent?: unknown; content?: Array<{ text?: string }> } | string;\n        const lost = (r: unknown): boolean => typeof r === "string" || (r as { structuredContent?: { refusal?: { kind?: string } } })?.structuredContent?.refusal?.kind === "unavailable";\n        if (lost(result)) {\n            // The server's daemon went: a host launches it again, as the README says a harness may.\n            this.relaunches.push(\`\${new Date().toISOString().slice(11, 23)} \${typeof result === "string" ? result : JSON.stringify(result.structuredContent)}\`);\n            await new Promise((r) => setTimeout(r, 300));\n            this.child?.kill("SIGKILL");\n            this.exited = true;\n            await this.up();\n            result = (await this.ask("tools/call", { name, arguments: args })) as { structuredContent?: unknown; content?: Array<{ text?: string }> } | string;\n        }\n        if (typeof result === "string") return { answer: result, texts: [] };`,
    ],
    [`    log = "";\n    private next = 10;`, `    log = "";\n    relaunches: string[] = [];\n    private next = 10;`],
]);
swapIn("/data/tsw/tmp/h277.Cm7obu/rig/race.ts", [
    [
        `    await w.pi.quit();\n    await w.oc.quit();`,
        `    const late: Record<string, unknown> = {};\n    for (const item of items) {\n        const rows = await w.listOf(item.topic);\n        late[item.topic] = rows.map((r) => \`\${r.id} \${r.line}\`);\n    }\n    record.listAtCellEnd = late;\n    record.hostRelaunches = w.host.relaunches;\n    await w.pi.quit();\n    await w.oc.quit();`,
    ],
]);
console.log("changed");
