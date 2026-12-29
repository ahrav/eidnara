// Seat h231: hold N version 1 bindings at once, one gateway process for each scope, and print each Bind's answer.
// usage: bun hold.ts <gateway program> <project dir> [tool]
// With `tool`, each scope gets a tool-mode server (`gateway --tools`) and one memory_find call in place of a gateway.
const [program, project, mode] = process.argv.slice(2);
if (!program || !project) throw new Error("usage: bun hold.ts <gateway program> <project dir> [tool]");
const scopes: [string, Record<string, unknown>][] = [
    ["personal+project", { workspace: "acme/orchard", directory: project, existing_project: true }],
    ["task", { workspace: "acme/task-pruning" }],
    ["team", { workspace: "acme/team-red" }],
    ["shared", { workspace: "acme/shared-ana-ben" }],
    ["organization", { workspace: "acme/org" }],
    ["person", { workspace: "acme/person-ana" }],
];
const held: { name: string; child: ReturnType<typeof Bun.spawn>; first: Promise<string> }[] = [];
const decoder = new TextDecoder();
async function firstLine(stream: ReadableStream<Uint8Array>): Promise<string> {
    const reader = stream.getReader();
    let text = "";
    for (;;) {
        const { value, done } = await reader.read();
        if (done) return text || "(ended with no line)";
        text += decoder.decode(value, { stream: true });
        const at = text.indexOf("\n");
        if (at >= 0) {
            reader.releaseLock();
            return text.slice(0, at);
        }
    }
}
for (const [name, ws] of scopes) {
    const bind = { request_id: `b-${name}`, versions: [1], principal: "ana", host_session: `hold-${name}`, sources: ["memory"], operations: ["find", "read"], ...ws };
    if (mode === "tool") {
        const child = Bun.spawn([program, "gateway", "--tools", JSON.stringify(bind)], { stdin: "pipe", stdout: "pipe", stderr: "pipe" });
        child.stdin.write('{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"h231","version":"0"}}}\n');
        child.stdin.flush();
        const first = Promise.race([firstLine(child.stdout as ReadableStream<Uint8Array>), child.exited.then((code) => `(server exited with status ${code} before any answer)`)]);
        held.push({ name, child, first });
    } else {
        const child = Bun.spawn([program, "gateway"], { stdin: "pipe", stdout: "pipe", stderr: "pipe" });
        child.stdin.write(`${JSON.stringify({ bind })}\n`);
        child.stdin.flush();
        held.push({ name, child, first: firstLine(child.stdout as ReadableStream<Uint8Array>) });
    }
    // One at a time, each held open while the next binds.
    const answer = await held[held.length - 1]!.first;
    const shown = answer.replace(/"handle":"[^"]*"/, '"handle":"<handle>"').slice(0, 260);
    console.log(`${held.length}. ${name}: ${shown}`);
}
for (const { child } of held) {
    child.stdin.end();
}
await Promise.all(held.map(({ child }) => child.exited));
console.log(`held at once: ${held.length}; exits: ${held.map(({ child }) => child.exitCode).join(",")}`);
