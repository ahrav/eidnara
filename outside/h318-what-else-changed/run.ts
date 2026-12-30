// One whole scripted run of the comparison of memory means, made by the outside seat h318 on the default branch's tip.
// It calls the repository's driver (packages/e2e-tests/src/ab-eval/compare.ts) as its own test does, with the
// repository's scripted model as the upstream. No provider is called and no credential is read.
// The mechanics follow the seat h309's `run-compare.ts`; the recorder and the plants are this seat's.
//
//   PATH=/opt/node/line-24/bin:$PATH bun outside/h318-what-else-changed/run.ts <out dir>
//
// Beside <out> it writes, through the two calls that the seat's commit adds to `runArm` (globalThis.h318):
//   <out>.requests.jsonl  every request that reached a gateway of an arm, whole, with its arm, gateway, turn and time
//   <out>.procs.jsonl     every process seen below the driver while an arm lived: exe, cwd, ids, limits and the names
//                         of its environment with a digest of each value (the value itself for a list of plain names)
//   <out>.arms.jsonl      each arm's start and end, its context, and the tree of its directories at its end
// Plants (one thing changed for one arm): H318_PLANT_ARM=<arm name> H318_PLANT='<kind>:<value>;;<kind>:<value>'
//   clock:<seconds, with H318_SHIM=<libh318clock.so>>  env:<NAME>=<value>  window:<tokens>  output:<tokens>
//   file:<path below the arm's root>=<text>  (tz:<zone> moves the driver's own zone alone: Bun hands it to no child)
import { createHash } from "node:crypto";
import { appendFileSync, cpSync, existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, readlinkSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { INPUTS, LABELS, OPENCODE_NAME, PI_NAME, TRUTH, WORKFLOW } from "./world";

const REPO = resolve(import.meta.dir, "../..");
const E2E = join(REPO, "packages/e2e-tests");
const { compare } = await import(join(E2E, "src/ab-eval/compare.ts"));
const gateway = await import(join(E2E, "src/ab-eval/gateway.ts"));
const { readHarness } = await import(join(E2E, "src/ab-eval/harness-file.ts"));
const { scriptedModel } = await import(join(E2E, "src/ab-eval/scripted-model.ts"));
const { readWorkflow } = await import(join(E2E, "src/ab-eval/workflow.ts"));
const { buildDirectHostFixture } = await import(join(E2E, "src/rust-runner/hermetic-host.ts"));
const { rustPrereqs } = await import(join(E2E, "src/rust-scenario-support.ts"));
const { detectHarnessRuntimeSources } = await import(join(E2E, "src/bedrock-peer/harness-runtime.ts"));

const out = resolve(process.argv[2] ?? "");
if (!process.argv[2]) throw new Error("name the out directory");
const sources = detectHarnessRuntimeSources();
if (!rustPrereqs.ok || !sources.ok) {
    throw new Error(`prerequisites: ${rustPrereqs.skipReason ?? ""} ${sources.ok ? "" : sources.reason}`);
}
// A proxy of the environment would else be asked for the loopback too.
for (const name of ["NO_PROXY", "no_proxy"]) {
    process.env[name] = [process.env[name], "127.0.0.1", "localhost"].filter(Boolean).join();
}

const sha = (text: string | Buffer) => createHash("sha256").update(text).digest("hex");
const HARNESS = process.env.H318_HARNESS ?? "opencode";
const MEANS = (process.env.H318_MEANS ?? "none,keyed,eidnara,eidnara_off").split(",");
const invented = (file: string, name: string, of: string) => ({
    ...readHarness(join(E2E, "harnesses", file)),
    note: `An invented name for ${of}, of the seat h318.`,
    name,
    version: "0.0.0",
});
const harnesses = [
    ...(HARNESS !== "pi" ? [invented("opencode.json", OPENCODE_NAME, "OpenCode")] : []),
    ...(HARNESS !== "opencode" ? [invented("pi.json", PI_NAME, "Pi")] : []),
];
const given = structuredClone(INPUTS) as typeof INPUTS;
// A stated budget of the caller's, for the plant of a budget that an arm overspends.
if (process.env.H318_MAX_MODEL_CALLS) given.budget.max_model_calls = Number(process.env.H318_MAX_MODEL_CALLS);
if (process.env.H318_WINDOW) given.budget.context_window_tokens = Number(process.env.H318_WINDOW);

mkdirSync(out, { recursive: true });
if (readdirSync(out).length > 0) throw new Error(`${out} is not empty`);
const file = (name: string) => `${out}.${name}`;
for (const name of ["requests.jsonl", "procs.jsonl", "arms.jsonl"]) writeFileSync(file(name), "");
const put = (name: string, line: unknown) => appendFileSync(file(name), `${JSON.stringify(line)}\n`);

// ---- processes -------------------------------------------------------------------------------------------------
const PLAIN = /^(PATH|HOME|PWD|OLDPWD|TZ|LANG|LANGUAGE|LC_[A-Z_]+|TMPDIR|TMP|TEMP|SHELL|USER|LOGNAME|TERM|HOSTNAME|SHLVL|XDG_[A-Z_]+|NODE_[A-Z_]+|BUN_[A-Z_]+|OPENCODE_[A-Z_]+|PI_[A-Z_]+|EIDNARA_[A-Z_]+|JITI_[A-Z_]+|NO_PROXY|no_proxy|CI|NO_COLOR|FORCE_COLOR|COLORTERM|EDITOR|PAGER|GIT_[A-Z_]+|CARGO_HOME|RUSTUP_HOME)$/;
const GUARDED = /KEY|TOKEN|SECRET|PASS|CRED|AUTH|COOKIE|SESSION_ID/i;
const seen = new Set<string>();
let living = "ahead-of-the-arms";

function statOf(pid: string): { ppid: number; start: string; comm: string } | undefined {
    try {
        const text = readFileSync(`/proc/${pid}/stat`, "utf8");
        const close = text.lastIndexOf(")");
        const rest = text.slice(close + 2).split(" ");
        return { ppid: Number(rest[1]), start: rest[19] as string, comm: text.slice(text.indexOf("(") + 1, close) };
    } catch {
        return undefined;
    }
}

/** Records each process below the driver, or with the run's directory in its command line, that it has not seen. */
function lookAtProcesses(): void {
    const stats = new Map<string, NonNullable<ReturnType<typeof statOf>>>();
    for (const pid of readdirSync("/proc")) {
        if (!/^\d+$/.test(pid)) continue;
        const stat = statOf(pid);
        if (stat) stats.set(pid, stat);
    }
    const below = (pid: string): boolean => {
        for (let at = pid, hops = 0; at !== "0" && at !== "1" && hops < 64; hops++) {
            if (at === String(process.pid)) return true;
            const stat = stats.get(at);
            if (!stat) return false;
            at = String(stat.ppid);
        }
        return false;
    };
    for (const [pid, stat] of stats) {
        const id = `${pid}:${stat.start}`;
        if (seen.has(id) || pid === String(process.pid)) continue;
        let cmdline: string[] = [];
        try {
            cmdline = readFileSync(`/proc/${pid}/cmdline`, "utf8").split("\0").filter(Boolean);
        } catch {
            continue;
        }
        if (!below(pid) && !cmdline.some((word) => word.includes(out))) continue;
        seen.add(id);
        const read = (of: () => string) => {
            try {
                return of();
            } catch (error) {
                return `unread: ${(error as NodeJS.ErrnoException).code}`;
            }
        };
        const status = read(() => readFileSync(`/proc/${pid}/status`, "utf8"));
        const field = (name: string) => new RegExp(`^${name}:\\s*(.*)$`, "m").exec(status)?.[1]?.replace(/\s+/g, " ");
        const limits = read(() => readFileSync(`/proc/${pid}/limits`, "utf8"));
        const limit = (name: string) => new RegExp(`^${name}\\s+(\\S+)\\s+(\\S+)`, "m").exec(limits)?.slice(1, 3).join("/");
        const environ = read(() => readFileSync(`/proc/${pid}/environ`, "utf8"));
        const env: Record<string, string> = {};
        const plain: Record<string, string> = {};
        if (!environ.startsWith("unread: ")) {
            for (const entry of environ.split("\0")) {
                const at = entry.indexOf("=");
                if (at <= 0) continue;
                const [name, value] = [entry.slice(0, at), entry.slice(at + 1)];
                env[name] = sha(value).slice(0, 16);
                if (PLAIN.test(name) && !GUARDED.test(name)) plain[name] = value;
            }
        }
        put("procs.jsonl", {
            arm: living,
            seen_epoch_ms: Date.now(),
            pid: Number(pid),
            ppid: stat.ppid,
            comm: stat.comm,
            exe: read(() => readlinkSync(`/proc/${pid}/exe`)),
            cwd: read(() => readlinkSync(`/proc/${pid}/cwd`)),
            cmdline,
            uid: field("Uid"),
            gid: field("Gid"),
            groups: field("Groups"),
            umask: field("Umask"),
            no_new_privs: field("NoNewPrivs"),
            seccomp: field("Seccomp"),
            nofile: limit("Max open files"),
            nproc: limit("Max processes"),
            env_unread: environ.startsWith("unread: ") ? environ : undefined,
            env,
            plain,
        });
    }
}

// ---- trees ------------------------------------------------------------------------------------------------------
/** Every entry below `dir`: its kind, mode, size, and for a file up to 4 MiB the digest of its bytes. */
function treeOf(dir: string, skip: (path: string) => boolean = () => false): Record<string, string> {
    const entries: Record<string, string> = {};
    const walk = (at: string) => {
        let names: string[] = [];
        try {
            names = readdirSync(at).sort();
        } catch {
            return;
        }
        for (const name of names) {
            const path = join(at, name);
            const rel = path.slice(dir.length + 1);
            if (skip(rel)) continue;
            let stat: ReturnType<typeof lstatSync>;
            try {
                stat = lstatSync(path);
            } catch {
                continue;
            }
            const mode = (stat.mode & 0o7777).toString(8);
            if (stat.isDirectory()) {
                entries[`${rel}/`] = `dir ${mode}`;
                walk(path);
            } else if (stat.isSymbolicLink()) {
                entries[rel] = `link ${readlinkSync(path)}`;
            } else if (stat.isFile()) {
                const digest = stat.size <= 4 * 1024 * 1024 ? sha(readFileSync(path)).slice(0, 16) : "large";
                entries[rel] = `file ${mode} ${stat.size} ${digest}`;
            } else {
                entries[rel] = `other ${mode}`;
            }
        }
    };
    walk(dir);
    return entries;
}

// ---- the two calls of `runArm` -----------------------------------------------------------------------------------
type Context = { root: string; workdir: string; resultsDir: string; model?: { id: string; contextTokens: number; outputTokens: number } };
const PLANT_ARM = process.env.H318_PLANT_ARM ?? "";
const PLANTS = (process.env.H318_PLANT ?? "").split(";;").filter(Boolean);
const kept: Record<string, string | undefined> = {};
/** The plugin's bundle as it stood ahead of a plant that changed it. */
const BUNDLE = join(REPO, "packages/opencode-plugin/dist/index.js");
let bundle: Buffer | undefined;
function restoreBundle(): void {
    if (bundle) writeFileSync(BUNDLE, bundle);
    bundle = undefined;
}
let open: { name: string; context: Context } | undefined;
let seq = 0;

function closeArm(): void {
    if (!open) return;
    const { name, context } = open;
    lookAtProcesses();
    put("arms.jsonl", {
        event: "end",
        arm: name,
        epoch_ms: Date.now(),
        // The stores and the harness's own databases change in size alone between two runs: their names are kept.
        work: treeOf(context.workdir, (rel) => rel.startsWith(".git/")),
        root: treeOf(context.root, (rel) => rel.startsWith("work/") || rel.startsWith("runtime/")),
    });
    open = undefined;
}

function plant(name: string, context: Context): string[] {
    // What an earlier arm's plant changed in the driver's environment goes back first.
    restoreBundle();
    for (const [variable, value] of Object.entries(kept)) {
        if (value === undefined) delete process.env[variable];
        else process.env[variable] = value;
        delete kept[variable];
    }
    if (name !== PLANT_ARM) return [];
    for (const one of PLANTS) {
        const [kind, value = ""] = [one.slice(0, one.indexOf(":")), one.slice(one.indexOf(":") + 1)];
        const setEnv = (variable: string, to: string) => {
            if (!(variable in kept)) kept[variable] = process.env[variable];
            process.env[variable] = to;
        };
        if (kind === "tz") setEnv("TZ", value);
        else if (kind === "clock") {
            // Bun hands a TZ that is set while it runs to no child, so the wall clock itself is moved, by a preloaded shim.
            setEnv("LD_PRELOAD", process.env.H318_SHIM ?? "");
            setEnv("H318_CLOCK_OFFSET_S", value);
        }
        else if (kind === "env") setEnv(value.slice(0, value.indexOf("=")), value.slice(value.indexOf("=") + 1));
        else if (kind === "window" && context.model) context.model.contextTokens = Number(value);
        else if (kind === "output" && context.model) context.model.outputTokens = Number(value);
        else if (kind === "model" && context.model) context.model.id = value;
        else if (kind === "bundle") {
            // Another build of the product's TypeScript half for one arm: one text of the plugin's bundle is replaced.
            const [from, to] = value.split("=>") as [string, string];
            bundle = readFileSync(BUNDLE);
            const text = bundle.toString("utf8");
            if (!text.includes(from)) throw new Error(`the bundle does not hold ${from}`);
            writeFileSync(BUNDLE, text.replace(from, to));
        }
        else if (kind === "file") {
            const path = join(context.root, value.slice(0, value.indexOf("=")));
            mkdirSync(dirname(path), { recursive: true });
            writeFileSync(path, value.slice(value.indexOf("=") + 1).replaceAll("\\n", "\n"));
        } else throw new Error(`no plant of the kind ${kind}`);
    }
    return PLANTS;
}

// With H318_RECORD=off the driver runs as the default branch has it: no call of the seat is set.
const seat = {
    /** Ahead of the arm's making: its context can still be changed. */
    before(name: string, context: Context) {
        closeArm();
        living = name;
        const planted = plant(name, context);
        open = { name, context };
        put("arms.jsonl", {
            event: "start",
            arm: name,
            epoch_ms: Date.now(),
            planted,
            context: { root: context.root, workdir: context.workdir, resultsDir: context.resultsDir, model: context.model },
            driver_tz: process.env.TZ ?? null,
            work: treeOf(context.workdir, (rel) => rel.startsWith(".git/")),
            root: treeOf(context.root, (rel) => rel.startsWith("work/")),
        });
    },
    /** Behind the arm's last session and ahead of its stop, which removes the daemon's data: the stores are copied. */
    lived(name: string) {
        const data = open ? join(open.context.root, "host-data") : "";
        if (!open || !existsSync(data)) return;
        // A socket or a pipe of the daemon's is left where it is.
        const isKept = (path: string) => {
            const stat = lstatSync(path);
            return stat.isDirectory() || stat.isFile();
        };
        cpSync(data, join(file("stores"), name), { recursive: true, filter: isKept });
        put("arms.jsonl", { event: "lived", arm: name, epoch_ms: Date.now(), host_data: treeOf(data) });
    },
    /** Behind the arm's making and ahead of its start: every request to one of its two gateways is written down. */
    after(name: string, arm: { main: Tapped; closure: Tapped }) {
        for (const role of ["main", "closure"] as const) {
            const tapped = arm[role];
            const handle = tapped.handle.bind(tapped);
            tapped.handle = (request, response) => {
                const text = request.body.toString("utf8");
                let body: Record<string, any> | undefined;
                try {
                    body = JSON.parse(text);
                } catch {
                    body = undefined;
                }
                const system = JSON.stringify(body?.system ?? null);
                const tools = (body?.toolConfig?.tools ?? []).map((tool: any) => tool.toolSpec?.name);
                put("requests.jsonl", {
                    seq: ++seq,
                    arm: name,
                    gateway: role,
                    turn: tapped.scope?.key ?? null,
                    epoch_ms: Date.now(),
                    path: request.path,
                    caller: body ? gateway.classify(body) : "unparsed",
                    bytes: request.body.length,
                    sha256: sha(request.body),
                    system_bytes: Buffer.byteLength(system),
                    system_sha256: sha(system),
                    tools,
                    tool_config_sha256: sha(JSON.stringify(body?.toolConfig ?? null)),
                    inference: body?.inferenceConfig ?? null,
                    additional: body?.additionalModelRequestFields ?? null,
                    other_members: Object.keys(body ?? {}).filter((member) => !["system", "messages", "toolConfig", "inferenceConfig", "additionalModelRequestFields"].includes(member)),
                    messages: body?.messages?.length ?? null,
                    body: text,
                });
                lookAtProcesses();
                return handle(request, response);
            };
        }
    },
};
if (process.env.H318_RECORD !== "off") (globalThis as Record<string, unknown>).h318 = seat;
interface Tapped {
    scope: { key: string } | null;
    handle(request: { path: string; body: Buffer }, response: unknown): Promise<void>;
}

// ---- the run ----------------------------------------------------------------------------------------------------
const workflow = readWorkflow(JSON.stringify(WORKFLOW));
for (const [name, value] of Object.entries({ workflow: WORKFLOW, labels: LABELS, truth: TRUTH, inputs: given })) {
    writeFileSync(file(`${name}.json`), `${JSON.stringify(value, null, 2)}\n`);
}
const started = Date.now();
let ended: Record<string, unknown>;
try {
    const reports = await compare({
        workflow,
        harnesses,
        means: MEANS,
        inputs: given,
        upstream: scriptedModel(TRUTH),
        fixtureBin: await buildDirectHostFixture(),
        dir: out,
    });
    ended = { ended: "the run", arms: reports.length };
} catch (error) {
    ended = { ended: "refused", error: String(error).slice(0, 2000) };
}
closeArm();
restoreBundle();
console.log(JSON.stringify({ ...ended, ms: Date.now() - started, requests: seq, existed: existsSync(join(out, "records")) }));
process.exit("error" in ended ? 1 : 0);
