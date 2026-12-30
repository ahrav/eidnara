// Seat h302: one gateway of one build, bound once, asked a list of Finds with a Read behind each result.
// Usage: bun probe.ts <eidnara-host> <data root> <workspace> <principal> <versions json> <queries json>
// Prints one JSON object: the Bind answer without its handle, and for each query the Find answer and the Reads.
import { spawn } from "node:child_process";

const [host, dataRoot, workspace, principal, versionsJson, queriesJson] = process.argv.slice(2);
const versions = JSON.parse(versionsJson ?? "[1]") as number[];
const queries = JSON.parse(queriesJson ?? "[]") as string[];

const child = spawn(host as string, ["gateway"], {
    env: {
        XDG_DATA_HOME: dataRoot as string,
        EIDNARA_HOST_TEST_PHASE_CAP_MS: "30000",
        EIDNARA_HOST_TEST_ALLOW_SELF_EXEC: "1",
    },
    stdio: ["pipe", "pipe", "ignore"],
});

let buffer = "";
const waiting: Array<(line: string | null) => void> = [];
const lines: string[] = [];
let ended = false;
child.stdout.setEncoding("utf8");
child.stdout.on("data", (chunk: string) => {
    buffer += chunk;
    for (let at = buffer.indexOf("\n"); at >= 0; at = buffer.indexOf("\n")) {
        const line = buffer.slice(0, at);
        buffer = buffer.slice(at + 1);
        const next = waiting.shift();
        if (next) next(line);
        else lines.push(line);
    }
});
child.stdout.on("end", () => {
    ended = true;
    for (const next of waiting.splice(0)) next(null);
});

function answer(): Promise<string | null> {
    const line = lines.shift();
    if (line !== undefined) return Promise.resolve(line);
    if (ended) return Promise.resolve(null);
    return new Promise((resolve) => {
        const timer = setTimeout(() => resolve(null), 70_000);
        waiting.push((value) => {
            clearTimeout(timer);
            resolve(value);
        });
    });
}

async function ask(request: unknown): Promise<any> {
    child.stdin.write(`${JSON.stringify(request)}\n`);
    const line = await answer();
    if (line === null) return { h302: "no answer line (the gateway ended or 70 s passed)" };
    try {
        return JSON.parse(line);
    } catch {
        return { h302: "answer is no JSON", line };
    }
}

const out: any = { finds: [] };
const bound = await ask({
    bind: {
        request_id: "b-1",
        versions,
        workspace,
        principal,
        host_session: "s-h302",
        sources: ["memory"],
        operations: ["find", "read"],
    },
});
const handle = bound.handle;
out.bind = { ...bound, handle: handle === undefined ? undefined : "<handle>" };
if (typeof handle === "string") {
    let n = 0;
    for (const query of queries) {
        let found: any = null;
        for (let attempt = 0; attempt < 40; attempt++) {
            n += 1;
            found = await ask({
                find: {
                    request_id: `f-${n}`,
                    handle,
                    query,
                    sources: ["memory"],
                    limit: 8,
                    deadline_ms: 5000,
                },
            });
            const report = Array.isArray(found.sources) ? found.sources[0] : undefined;
            const starting =
                JSON.stringify(found).includes("store_starting") ||
                (report && report.outcome === "unavailable" && attempt < 20);
            if (!starting) break;
            await Bun.sleep(1500);
        }
        if (found) delete found.request_id;
        const reads: any[] = [];
        for (const result of Array.isArray(found?.results) ? found.results : []) {
            n += 1;
            const read = await ask({
                read: {
                    request_id: `r-${n}`,
                    handle,
                    source: result.source ?? "memory",
                    key: result.key,
                    revision: result.revision,
                    deadline_ms: 5000,
                },
            });
            delete read.request_id;
            reads.push(read);
        }
        out.finds.push({ query, found, reads });
    }
}
child.stdin.end();
await new Promise((resolve) => {
    const timer = setTimeout(() => {
        child.kill("SIGKILL");
        resolve(null);
    }, 15_000);
    child.on("exit", (code) => {
        clearTimeout(timer);
        out.exit = code;
        resolve(null);
    });
});
console.log(JSON.stringify(out));
