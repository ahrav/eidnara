// The seat's changes to its copy of h229's lib.ts: a confirm dialog that the walk can hold (the person reads before
// answering), a command that returns as soon as Pi has told its answer, and a read of the session's stderr.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/rig/lib.ts";
let t = readFileSync(file, "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`not found: ${from.slice(0, 60)}`);
    t = t.replace(from, to);
};
swap(
    `    stderr = "";\n    private buffer = "";`,
    `    stderr = "";\n    /** How the person answers a confirm dialog: after a wait, yes or no. Unset: yes at once. */\n    confirmHook?: (text: string) => Promise<boolean>;\n    private buffer = "";`,
);
swap(
    `            if (method === "confirm") this.child.stdin?.write(\`\${JSON.stringify({ type: "extension_ui_response", id: event.id, confirmed: true })}\\n\`);`,
    `            if (method === "confirm") {\n                const answer = (yes: boolean): void => {\n                    this.child.stdin?.write(\`\${JSON.stringify({ type: "extension_ui_response", id: event.id, confirmed: yes })}\\n\`);\n                };\n                if (this.confirmHook) void this.confirmHook(text).then(answer);\n                else answer(true);\n            }`,
);
swap(
    `    async quit(timeoutMs = 30_000): Promise<void> {\n        if (this.child.exitCode !== null || this.child.signalCode !== null) return;\n        const gone = new Promise<void>((r) => this.child.once("exit", () => r()));\n        this.child.kill("SIGTERM");`,
    `    /** A command of the product's; returns once Pi has told something new and stayed quiet for settleMs, or at maxMs. */\n    async commandFast(text: string, maxMs = 15_000, settleMs = 250, wantNotify = true): Promise<string[]> {\n        const from = this.told.length;\n        await this.send("prompt", { message: text }, 60_000);\n        const has = (): boolean => this.told.slice(from).some((x) => !wantNotify || x.startsWith("[notify]"));\n        await waitFor(has, maxMs, 25);\n        let seen = this.told.length;\n        for (;;) {\n            await sleep(settleMs);\n            if (this.told.length === seen) break;\n            seen = this.told.length;\n        }\n        return this.told.slice(from).filter((x) => !x.startsWith("[setStatus]"));\n    }\n\n    async quit(timeoutMs = 30_000): Promise<void> {\n        if (this.child.exitCode !== null || this.child.signalCode !== null) return;\n        const gone = new Promise<void>((r) => this.child.once("exit", () => r()));\n        this.child.kill("SIGTERM");`,
);
writeFileSync(file, t);
console.log("lib.ts changed");
