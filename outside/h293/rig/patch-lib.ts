import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("lib.ts", "utf8");
const must = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`not found: ${a.slice(0, 80)}`);
    t = t.replace(a, b);
};
must(
    `    /** One typed message and the agent's whole turn; answers with the assistant's last text. */
    async prompt(text: string, timeoutMs = 180_000): Promise<string> {
        const from = this.events.length;`,
    `    /** A command of Pi's RPC mode, as a client of it sends one (compact, fork, get_fork_messages, get_state). */
    rpc(type: string, params: Record<string, unknown> = {}, timeoutMs = 240_000): Promise<Record<string, unknown>> {
        return this.send(type, params, timeoutMs);
    }

    /** One typed message and the agent's whole turn; answers with the assistant's last text. */
    async prompt(text: string, timeoutMs = 180_000): Promise<string> {
        const from = this.events.length;`,
);
must(
    `    /** One of the product's commands; its answer comes as the text of a failed request to every client but the terminal. */`,
    `    /** A call of OpenCode's own server, as its terminal makes one (summarize, revert, fork). */
    async api(method: string, path: string, body?: unknown, timeoutMs = 240_000): Promise<{ status: number; text: string }> {
        const response = await fetch(\`\${this.url}\${path}\`, { method, headers: { "content-type": "application/json" }, body: body === undefined ? undefined : JSON.stringify(body), signal: AbortSignal.timeout(timeoutMs) });
        const text = await response.text();
        appendFileSync(this.record, \`\${JSON.stringify({ at: now(), api: \`\${method} \${path}\`, status: response.status, answer: text.slice(0, 3000) })}\\n\`);
        return { status: response.status, text };
    }

    /** One of the product's commands; its answer comes as the text of a failed request to every client but the terminal. */`,
);
writeFileSync("lib.ts", t);
console.log("lib patched");
