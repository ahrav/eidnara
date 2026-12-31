// pi-walk.ts (seat h422): one real Pi 1.10.0 in RPC mode, in a project directory, on the daemon that the connection
// file names, with the suite's mock provider in the model's place. Each step is one thing a person or a model does,
// and behind each step the operator's command is run from a shell of its own: `eidnara projects`.
//
//   bun pi-walk.ts <connection.json> <data home> <project dir> <principal or -> <steps.json>
//
// A step: {"label": l, "kind": "say", "text": "..."}            a typed sentence; the mock answers plain text
//      or {"label": l, "kind": "tool", "input": {...}, "callId": "toolu_x"}
//            the model calls eidnara_memory with that input under that tool-call id (a repeated id is a call delivered again)
//      or {"label": l, "kind": "typed", "line": "/eidnara-memory-mark list"}   a command typed; the notice or the entry it leaves
//      or {"label": l, "kind": "projects"}                      only the operator's command
// A tool step with "as": "name" keeps the object id of its answer; a later step writes ${name} where that id belongs.
// Behind each step: `eidnara projects` and `eidnara-host workspace show --directory <project>`, each from a process of its own.
// One JSON line a step on standard output: what the step answered and the lines of `eidnara projects` behind it.
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";

const E2E = "/data/tsw/checkout/packages/e2e-tests/src";
const CLI = "/data/tsw/checkout/packages/cli/dist/index.js";
const HOST = "/data/tsw/checkout/target/release/eidnara-host";
const { MockProvider } = await import(`${E2E}/mock-provider/server.ts`);
const { PiRpcClient } = await import(`${E2E}/pi-runner/rpc-client.ts`);
const { createPiIsolatedEnv } = await import(`${E2E}/pi-runner/spawn.ts`);
const { findToolResultText } = await import(`${E2E}/scripted-tool-call.ts`);

const [connectionFile, dataHome, workdir, principal, stepsFile] = process.argv.slice(2);
const steps = JSON.parse(readFileSync(stepsFile, "utf8")) as Record<string, any>[];
const HEADING = "## Eidnara Memory";
const USAGE = { input_tokens: 2000, output_tokens: 20, cache_creation_input_tokens: 0, cache_read_input_tokens: 2000 };

/** The operator's command, from a shell with that data home and nothing else of this process. */
function projects(): { text: string; status: number | null } {
    const run = spawnSync("/opt/node/line-24/bin/node", [CLI, "projects"], {
        env: { PATH: "/opt/node/line-24/bin:/usr/bin:/bin", HOME: `${dataHome}.home`, XDG_DATA_HOME: dataHome },
        encoding: "utf8",
    });
    const show = spawnSync(HOST, ["workspace", "show", "--workspace", "w", "--directory", workdir], {
        env: { PATH: "/usr/bin:/bin", HOME: "/data/tsw/tmp/h422.yRZDYV/home", XDG_CONFIG_HOME: "/data/tsw/tmp/h422.yRZDYV/cfg", XDG_DATA_HOME: dataHome },
        encoding: "utf8",
    });
    return {
        text: (run.stdout + (run.stderr ? `stderr: ${run.stderr}` : "")).trim(),
        status: run.status,
        workspaceShow: (show.stdout + show.stderr).trim(),
    };
}
/** The ids that earlier steps were answered with, by the name a step gives its answer ("as"). */
const ids = new Map<string, string>(Object.entries(JSON.parse(process.env.H422_IDS ?? "{}")));
const filled = (value: unknown): any =>
    JSON.parse(JSON.stringify(value).replace(/\$\{(\w+)\}/g, (_all, name) => ids.get(name) ?? `${name}-unknown`));

const mock = new MockProvider();
const { baseURL } = await mock.start();
mock.setDefault({ text: "Done.", usage: USAGE });
const env = { ...createPiIsolatedEnv(), workdir };
const pi = new PiRpcClient({
    env,
    mockProviderURL: baseURL,
    extraEnv: { PWD: workdir },
    // Further arguments of Pi's own, such as --no-session, from H422_PI_ARGS.
    ...(process.env.H422_PI_ARGS ? { extraArgs: process.env.H422_PI_ARGS.split(" ") } : {}),
    eidnaraConfig: {
        host: { connection_file: connectionFile },
        ...(principal === "-" ? {} : { principal }),
    },
});
await pi.start();
console.log(JSON.stringify({ label: "pi started, nothing typed", projects: projects() }));

async function prompt(text: string): Promise<void> {
    let begun = false;
    const off = pi.onEvent((event: any) => {
        if (event.type === "agent_start") begun = true;
    });
    const end = pi.waitForEvent((event: any) => begun && event.type === "agent_end", { timeoutMs: 120_000, label: "agent_end" });
    end.catch(() => undefined);
    try {
        await pi.sendCommand("prompt", { message: text }, { timeoutMs: 120_000 });
        await end;
    } finally {
        off();
    }
}

async function typed(line: string): Promise<string> {
    const isNotice = (event: any) => String(event.message).startsWith(HEADING);
    const shown = pi.waitForEvent((event: any) => isNotice(event) || JSON.stringify(event).includes(`${HEADING}: `), {
        timeoutMs: 120_000,
        label: line,
    });
    shown.catch(() => undefined);
    await pi.sendCommand("prompt", { message: line }, { timeoutMs: 120_000 });
    const event: any = await shown;
    if (isNotice(event)) return String(event.message);
    const text = JSON.stringify(event);
    const at = text.indexOf(HEADING);
    let until = at;
    while (until < text.length && text[until] !== '"') until += text[until] === "\\" ? 2 : 1;
    return JSON.parse(`"${text.slice(at, until)}"`);
}

for (const raw of steps) {
    const step = filled(raw);
    let line: Record<string, unknown> = {};
    try {
        if (step.kind === "say") {
            mock.reset();
            mock.setDefault({ text: "Done.", usage: USAGE });
            await prompt(step.text);
            line = { said: step.text };
        } else if (step.kind === "tool") {
            mock.reset();
            let sent = false;
            mock.addMatcher(() => {
                if (sent) return null;
                sent = true;
                return {
                    content: [{ type: "tool_use", id: step.callId, name: "eidnara_memory", input: step.input }],
                    stop_reason: "tool_use" as const,
                    usage: USAGE,
                };
            });
            mock.setDefault({ text: "Done.", usage: USAGE });
            await prompt(step.prompt ?? "Use the memory tool.");
            const answer = findToolResultText({ mock }, step.callId);
            const id = /"objectId":"(mem_[0-9a-f]{32})"/.exec(answer ?? "")?.[1];
            if (step.as && id) ids.set(step.as, id);
            line = { call: step.input, callId: step.callId, answer };
        } else if (step.kind === "typed") {
            line = { typed: step.line, shown: await typed(step.line) };
        } else if (step.kind === "projects") {
            line = {};
        } else line = { threw: `unknown kind ${String(step.kind)}` };
    } catch (error) {
        line = { ...line, threw: String(error).slice(0, 600) };
    }
    console.log(JSON.stringify({ label: step.label, ...line, projects: projects() }));
}
await pi.shutdown().catch(() => undefined);
await mock.stop();
console.log(JSON.stringify({ label: "pi closed", projects: projects() }));
process.exit(0);
