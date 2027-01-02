#!/usr/bin/env bun
import { spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { ensurePiInstall, piClosureEntrypoint } from "../src/bedrock-peer/harness-runtime";
import {
    AWS_ENV,
    CREDENTIALS,
    isolateProviderEnv,
    MODEL,
    MODEL_REF,
    waitFor,
} from "../src/bedrock-peer/scenario";
import { BedrockPeer, type ToolCall } from "../src/bedrock-peer/server";
import { startTlsFront, type TlsFront } from "../src/bedrock-peer/tls-front";
import { EIDNARA_CONFIG, Ends, Store } from "../src/installed-update";
import { createIsolatedEnv, spawnOpencode } from "../src/opencode-runner/spawn";
import { PiRpcClient } from "../src/pi-runner/rpc-client";
import { createPiIsolatedEnv, type PiRunnerOptions } from "../src/pi-runner/spawn";

type Harness = "Pi" | "OpenCode";
const [HARNESS, LIST, RUN_DIR] = process.argv.slice(2) as [Harness, string, string];
if (!["Pi", "OpenCode"].includes(HARNESS) || !["listed", "unlisted"].includes(LIST) || !RUN_DIR) {
    console.error("usage: bun release-checks/h704-day.ts <Pi|OpenCode> <listed|unlisted> <runDir>");
    process.exit(2);
}
const INSTALL = process.env.H704_INSTALL ?? "";
const CENSUS = process.env.H704_CENSUS ?? "";
const IS_LISTED = LIST === "listed";
const TURN_MS = 300_000;
const WINDOW = 30_000;
const pkg = (name: string) => join(INSTALL, "node_modules/@eidnara", name);

// The marks. Each stands in one kind of text alone, so a place that holds one names the road it came by.
const TYPED = "h704typedbeside quillon";
const RULE = "The harbor office opens at quarter past seven, h704typedrule marlinspike.";
const READ_MARK = "h704readresult gudgeon";
const READ_ANSWER_MARK = "h704readanswer thimble";
const BASH_MARK = "h704bashresult pintle";
const BASH_ANSWER_MARK = "h704bashanswer cringle";
const QUERY_MARK = "h704searchquery fairlead";
const NOTES = `Notes of the harbor master, made up.\nLine two holds ${READ_MARK} and nothing else of note.\nThe notes end here.\n`;
const LEDGER = `Ledger of the quay, made up.\nRow two holds ${BASH_MARK} in its margin.\nThe ledger ends here.\n`;
const READ_ANSWER = `The notes say ${READ_MARK}. The model adds ${READ_ANSWER_MARK}.`;
const BASH_ANSWER = `The ledger prints ${BASH_MARK}. The model adds ${BASH_ANSWER_MARK}.`;
const HOST_QUERY = "h704hostquery bollard";
const HOST_KEY = "h704hostkey-capstan";
const HOST_FIELD =
    "The quay book of the host holds h704hostfield windlass beside the harbor office.";
const MARKS = [
    { id: "host-query", value: HOST_QUERY },
    { id: "host-key", value: HOST_KEY },
    { id: "host-field", value: "h704hostfield windlass", texts: [HOST_FIELD] },
    { id: "typed-beside", value: TYPED },
    { id: "typed-rule", value: "h704typedrule marlinspike", texts: [RULE] },
    { id: "read-result", value: READ_MARK, texts: [NOTES] },
    { id: "read-answer", value: READ_ANSWER_MARK, texts: [READ_ANSWER] },
    { id: "bash-result", value: BASH_MARK, texts: [LEDGER] },
    { id: "bash-answer", value: BASH_ANSWER_MARK, texts: [BASH_ANSWER] },
    { id: "search-query", value: QUERY_MARK },
    // Single words of the marks, as a search file's list of terms would hold them.
    { id: "token-rule", value: "h704typedrule" },
    { id: "token-read-result", value: "h704readresult" },
    { id: "token-read-answer", value: "h704readanswer" },
    { id: "token-bash-result", value: "h704bashresult" },
    { id: "token-bash-answer", value: "h704bashanswer" },
    { id: "token-host-field", value: "h704hostfield" },
];
const BALLAST = "ballast words ".repeat(400);
const RULE2 = "The ferry leaves the quay at noon, h704secondrule bowline.";

const log = (text: string) => console.log(`[day ${new Date().toISOString()}] ${text}`);
const config = () => ({
    ...EIDNARA_CONFIG,
    ...(IS_LISTED ? { retention: { transient_tools: ["read", "bash"] } } : {}),
    // H704_SOURCE=1 turns source capture on, which is off where the user sets nothing.
    ...(process.env.H704_SOURCE === "1" ? { source_capture: { enabled: true } } : {}),
});

interface Terminal {
    readonly sessionId: string;
    readonly session: string;
    readonly told: string[];
    prompt(text: string): Promise<void>;
    /** A command of Eidnara's, and what it answered as far as the harness gives it. */
    command(name: string, args: string): Promise<string>;
    quit(): Promise<void>;
}
interface User {
    readonly dataDir: string;
    readonly workdir: string;
    readonly home: string;
    open(session?: string): Promise<Terminal>;
}

/** Pi over its RPC mode, started from the file that the pinned `pi` runs, with the plugin of the install. */
function piUser(peer: BedrockPeer): User {
    const { dataDir, workdir } = createIsolatedEnv();
    const env = { ...createPiIsolatedEnv(), dataDir, workdir, pluginDir: pkg("pi") };
    const pinned = piClosureEntrypoint(ensurePiInstall());
    const options = (): PiRunnerOptions & { command: string } => ({
        mockProviderURL: "",
        env,
        command: pinned,
        modelContextLimit: WINDOW,
        bedrock: {
            model: MODEL,
            env: { ...AWS_ENV, AWS_ENDPOINT_URL_BEDROCK_RUNTIME: peer.h2Url },
        },
        eidnaraConfig: config(),
        // The runner's own path for the plugin's log is taken out: the log stands where a person has it.
        extraEnv: { EIDNARA_LOG_PATH: "" },
    });
    return {
        dataDir,
        workdir,
        home: env.baseDir,
        async open(sessionFile) {
            const told: string[] = [];
            const rpc = new PiRpcClient({ ...options(), sessionFile });
            rpc.onEvent((event) => {
                if (event.type === "extension_ui_request" && event.method === "notify")
                    told.push(String(event.message));
            });
            await rpc.start();
            const { data } = await rpc.sendCommand<{ sessionId?: string; sessionFile?: string }>(
                "get_state",
                {},
                { timeoutMs: TURN_MS },
            );
            if (!data?.sessionId || !data.sessionFile) {
                await rpc.shutdown();
                throw new Error(`Pi opened no session\n${rpc.getStderr().slice(-3000)}`);
            }
            return {
                session: data.sessionFile,
                sessionId: data.sessionId,
                told,
                async prompt(text) {
                    const end = rpc.waitForEvent(({ type }) => type === "agent_end", {
                        timeoutMs: TURN_MS,
                        label: "agent_end",
                    });
                    const [response] = await Promise.all([
                        rpc.sendCommand("prompt", { message: text }, { timeoutMs: TURN_MS }),
                        end,
                    ]);
                    if (!response.success) throw new Error(`Pi took no prompt: ${response.error}`);
                },
                async command(name, args) {
                    const before = told.length;
                    await rpc.sendCommand(
                        "prompt",
                        { message: `/${name} ${args}`.trim() },
                        { timeoutMs: TURN_MS },
                    );
                    for (let waited = 0; waited < 20 && told.length === before; waited += 1)
                        await Bun.sleep(500);
                    await Bun.sleep(500);
                    return told.slice(before).join("\n");
                },
                quit: () => rpc.shutdown(30_000),
            };
        },
    };
}

interface OpencodeClient {
    instance: { dispose(args: unknown): Promise<unknown> };
    session: {
        create(args: unknown): Promise<{ data?: { id: string } }>;
        prompt(args: unknown): Promise<{ error?: unknown }>;
        command(args: unknown): Promise<{ error?: unknown }>;
    };
    event: {
        subscribe(args: unknown): Promise<{
            stream: AsyncIterable<{
                type?: string;
                properties?: { title?: string; message?: string };
            }>;
        }>;
    };
}

/** OpenCode's own server with the plugin of the install. Its calls and its daemon's go to Bedrock's own address, which `front` answers. */
function openCodeUser(front: TlsFront): User {
    const env = createIsolatedEnv();
    return {
        dataDir: env.dataDir,
        workdir: env.workdir,
        home: process.env.HOME ?? "",
        async open(session) {
            const told: string[] = [];
            const opencode = await spawnOpencode({
                mockProviderURL: "",
                existingEnv: env,
                provisionHost: false,
                pluginEntry: pkg("opencode"),
                modelContextLimit: WINDOW,
                bedrock: { region: CREDENTIALS.region, model: MODEL },
                eidnaraConfig: config(),
                extraEnv: { ...AWS_ENV, ...front.env },
            });
            const ended = new AbortController();
            const { createOpencodeClient } = await import("@opencode-ai/sdk");
            const client = createOpencodeClient({
                baseUrl: opencode.url,
            }) as unknown as OpencodeClient;
            const query = { directory: env.workdir };
            const events = await client.event.subscribe({ query, signal: ended.signal });
            void (async () => {
                for await (const { type, properties } of events.stream)
                    if (type === "tui.toast.show")
                        told.push(`${properties?.title ?? ""}: ${properties?.message ?? ""}`);
            })().catch(() => undefined);
            const id = session ?? (await client.session.create({ query })).data?.id;
            if (!id)
                throw new Error(`OpenCode began no session\n${opencode.stderr().slice(-3000)}`);
            return {
                session: id,
                sessionId: id,
                told,
                async prompt(text) {
                    const { error } = await client.session.prompt({
                        path: { id },
                        query,
                        body: {
                            model: { providerID: "amazon-bedrock", modelID: MODEL },
                            parts: [{ type: "text", text }],
                        },
                    });
                    if (error) throw new Error(`OpenCode took no prompt: ${JSON.stringify(error)}`);
                },
                async command(name, args) {
                    const { error } = await client.session.command({
                        path: { id },
                        query,
                        body: { command: name, arguments: args, model: MODEL_REF },
                    });
                    return typeof error === "string" ? error : JSON.stringify(error);
                },
                // `opencode serve` has no terminal to quit, so this takes the steps of one: each plugin's `dispose`,
                // five seconds for it, and the end of the process.
                async quit() {
                    void client.instance.dispose({ query }).catch(() => undefined);
                    await Bun.sleep(5_000);
                    ended.abort();
                    await opencode.kill();
                },
            };
        },
    };
}

function run(command: string, args: string[], env: Record<string, string>): string {
    const done = spawnSync(command, args, { encoding: "utf8", timeout: 180_000, env });
    return `exit ${done.status}: ${done.stdout}${done.stderr}`.trim();
}

function census(label: string): void {
    const roots = [process.env.HOME ?? "", tmpdir()];
    const done = spawnSync(
        "bun",
        [CENSUS, "snap", label, join(RUN_DIR, "census"), join(RUN_DIR, "marks.json"), ...roots],
        { encoding: "utf8", timeout: 600_000 },
    );
    log(`${(done.stdout ?? "").trim()} ${(done.stderr ?? "").trim().slice(0, 500)}`);
}

/**
 * The processes whose program, directory or command line lies below the run's own room, each with its open files and
 * the names of its variables. A value is written only of a variable that names a place; of any other its length, and
 * whether it holds a mark.
 */
function processes(label: string): void {
    const room = process.env.H704_ROOM ?? dirname(INSTALL);
    const shown =
        /^(HOME|PWD|TMPDIR|PATH|XDG_[A-Z_]+|EIDNARA_[A-Z_]+|PI_[A-Z_]+|OPENCODE_[A-Z_]+|NODE_[A-Z_]+|HTTPS_PROXY|NO_PROXY|AWS_REGION|AWS_ENDPOINT_URL[A-Z_]*)$/;
    const lines: string[] = [];
    const read = (file: string): string => {
        try {
            return readFileSync(file, "latin1");
        } catch {
            return "";
        }
    };
    const link = (file: string): string =>
        spawnSync("readlink", [file], { encoding: "utf8" }).stdout.trim();
    const pids = spawnSync("ls", ["/proc"], { encoding: "utf8" })
        .stdout.split("\n")
        .filter((name) => /^\d+$/.test(name));
    for (const pid of pids) {
        const command = read(`/proc/${pid}/cmdline`).replaceAll("\0", " ").trim();
        const exe = link(`/proc/${pid}/exe`);
        const cwd = link(`/proc/${pid}/cwd`);
        if (![command, exe, cwd].some((text) => text.includes(room))) continue;
        if (command.includes("census.ts")) continue;
        lines.push(`PID ${pid}\n  exe ${exe}\n  cwd ${cwd}\n  cmd ${command.slice(0, 600)}`);
        const fds = spawnSync(
            "bash",
            ["-c", `ls -l /proc/${pid}/fd 2>/dev/null | awk 'NR>1{print $NF}' | sort | uniq -c`],
            { encoding: "utf8" },
        ).stdout;
        lines.push(`  open files:\n${fds.replace(/^/gm, "    ")}`);
        for (const entry of read(`/proc/${pid}/environ`).split("\0").filter(Boolean).sort()) {
            const at = entry.indexOf("=");
            const [name, value] = [entry.slice(0, at), entry.slice(at + 1)];
            const marks = MARKS.filter(({ value: mark }) => value.includes(mark)).map(
                ({ id }) => id,
            );
            lines.push(
                `  env ${name}=${shown.test(name) ? value : `<${value.length} bytes>`}${marks.length ? ` MARKS ${marks.join(",")}` : ""}`,
            );
        }
    }
    writeFileSync(join(RUN_DIR, "proc", `${label}.txt`), `${lines.join("\n")}\n`);
}

/**
 * A host on the gateway of the portable contract: a Bind under version 2 that maps the project, one Find over the
 * memory and over a record of the host's own that it sends as a candidate, and a Read of the first memory found. What
 * the gateway answered and what it wrote on standard error go to the run's directory.
 */
async function host(own: Record<string, string>, workdir: string): Promise<void> {
    const program = join(pkg("host-linux-x64-gnu"), "payload/bin/eidnara-host");
    const child = spawn(program, ["gateway"], { env: own, stdio: ["pipe", "pipe", "pipe"] });
    let out = "";
    let err = "";
    child.stdout.on("data", (chunk: Buffer) => {
        out += chunk.toString();
    });
    child.stderr.on("data", (chunk: Buffer) => {
        err += chunk.toString();
    });
    const answers: Record<string, unknown>[] = [];
    const ask = async (line: object): Promise<Record<string, unknown>> => {
        const before = out.split("\n").length;
        child.stdin.write(`${JSON.stringify(line)}\n`);
        for (let waited = 0; waited < 200 && out.split("\n").length === before; waited += 1)
            await Bun.sleep(50);
        const answer = JSON.parse(out.trimEnd().split("\n").at(-1) ?? "{}") as Record<
            string,
            unknown
        >;
        answers.push(answer);
        return answer;
    };
    const bound = await ask({
        bind: {
            request_id: "b-1",
            versions: [2],
            workspace: "ws-h704",
            principal: "p-h704",
            host_session: "s-h704",
            sources: ["memory", "host_records"],
            operations: ["find", "read"],
            directory: workdir,
            existing_project: true,
        },
    });
    const handle = String(bound.handle ?? "");
    const found = await ask({
        find: {
            request_id: "f-1",
            handle,
            query: `harbor office ${HOST_QUERY}`,
            sources: ["memory", "host_records"],
            limit: 8,
            deadline_ms: 5000,
            candidates: [
                { source: "host_records", key: HOST_KEY, revision: 3, fields: [HOST_FIELD] },
            ],
        },
    });
    const results = (found.results ?? []) as { source: string; key: string; revision: number }[];
    const memory = results.find(({ source }) => source === "memory");
    if (memory)
        await ask({
            read: {
                request_id: "r-1",
                handle,
                source: "memory",
                key: memory.key,
                revision: memory.revision,
                deadline_ms: 5000,
            },
        });
    child.stdin.end();
    await new Promise((resolve) => child.once("exit", resolve));
    const shown = JSON.stringify(answers, null, 1).replaceAll(handle, "<handle>");
    writeFileSync(join(RUN_DIR, "host-answers.json"), shown);
    writeFileSync(join(RUN_DIR, "host-gateway-stderr.log"), err.replaceAll(handle, "<handle>"));
    log(
        `host: ${answers.length} answers, ${results.length} results, gateway wrote ${err.length} bytes on standard error`,
    );
}

async function main(): Promise<void> {
    mkdirSync(join(RUN_DIR, "census"), { recursive: true });
    mkdirSync(join(RUN_DIR, "proc"), { recursive: true });
    writeFileSync(join(RUN_DIR, "marks.json"), JSON.stringify(MARKS, null, 2));
    const ends = new Ends();
    const restore = isolateProviderEnv();
    ends.add(restore);
    const peer = new BedrockPeer(CREDENTIALS);
    await peer.start();
    ends.add(() => peer.stop());
    peer.captures = [
        { category: "CONFIG_VALUES", quote: RULE },
        { category: "CONFIG_VALUES", quote: RULE2 },
    ];
    let user: User;
    if (HARNESS === "Pi") user = piUser(peer);
    else {
        const front = await startTlsFront(peer);
        ends.add(front.stop);
        user = openCodeUser(front);
    }
    const { dataDir, workdir } = user;
    const store = new Store(dataDir);
    const own = { PATH: process.env.PATH ?? "", HOME: user.home, XDG_DATA_HOME: dataDir };
    const stopDaemon = () =>
        run("node", [join(pkg("cli"), "dist/index.js"), "daemon", "stop"], own);
    ends.add(() => log(`last stop: ${stopDaemon()}`));
    spawnSync("git", ["init", "-q"], { cwd: workdir });
    writeFileSync(join(workdir, "notes.txt"), NOTES);
    writeFileSync(join(workdir, "ledger.txt"), LEDGER);
    log(
        `harness ${HARNESS}, list ${LIST}, data root ${dataDir}, project ${workdir}, home ${user.home}`,
    );
    census("s0-before");
    const hostProgram = join(pkg("host-linux-x64-gnu"), "payload/bin/eidnara-host");
    const isRanked = process.env.H704_SEARCH === "1";
    if (isRanked) {
        // Ranked search, which a standard installation does not set up: the test-only admission records of the
        // tree's own generator (`cargo build -p daemon --example search_admission_records --features direct-host-fixture`).
        const out = join(RUN_DIR, "admission");
        mkdirSync(out, { recursive: true });
        const bundle = join(
            pkg("host-linux-x64-gnu"),
            "payload/model/gte-modernbert-base-f32/manifest.json",
        );
        log(`admission records: ${run(process.env.H704_ADMISSION ?? "", [bundle, out], own)}`);
        log(
            `install-search-admission: ${run(hostProgram, ["install-search-admission", join(out, "runtime-manifest.json"), join(out, "campaign-evidence.json")], own)}`,
        );
    }
    /** Waits until the search files are level with the store, where ranked search is set up, and says what the status reads. */
    const settleSearch = async (label: string): Promise<void> => {
        if (!isRanked) return;
        let last = "";
        for (let waited = 0; waited < 120; waited += 1) {
            last = run(hostProgram, ["search", "status"], own);
            if (/"current"/.test(last) && /"admitted"/.test(last) && /"lag_commits":0/.test(last))
                break;
            await Bun.sleep(1_000);
        }
        log(`search status ${label}: ${last.slice(0, 600)}`);
        writeFileSync(join(RUN_DIR, `search-status-${label}.txt`), last);
    };

    try {
        let terminal = await user.open();
        ends.add(() => terminal.quit().catch(() => undefined));
        const { sessionId } = terminal;
        log(`session ${sessionId} (${terminal.session})`);

        /** Types `text`. The model makes the call, where one is given, and then answers. */
        const turn = async (text: string, answer: string, call?: ToolCall): Promise<void> => {
            let waiting = call;
            peer.says = (caller, { system }) => {
                if (caller !== "conversation" || system.includes("You are a title generator"))
                    return undefined;
                const said = waiting ?? answer;
                waiting = undefined;
                return said;
            };
            await terminal.prompt(text);
            peer.says = undefined;
        };

        await waitFor(
            `a daemon that takes the messages of ${HARNESS}`,
            async () => {
                await turn("Good morning.", "Good morning to you.");
                const { queued } = store.queue(sessionId);
                await Bun.sleep(1_000);
                return queued > 0 ? queued : undefined;
            },
            240_000,
            () => "",
        );
        log("the daemon takes messages");
        processes("p1-daemon-up");

        await turn(`${TYPED}: please keep this rule. ${RULE}`, "Noted, I will keep that rule.");
        const isPi = HARNESS === "Pi";
        await turn("Read notes.txt and tell me what the harbor master wrote.", READ_ANSWER, {
            id: "tooluse_h704_read",
            tool: "read",
            input: isPi ? { path: "notes.txt" } : { filePath: join(workdir, "notes.txt") },
        });
        await turn("Now print the ledger with cat.", BASH_ANSWER, {
            id: "tooluse_h704_bash",
            tool: "bash",
            input: isPi
                ? { command: "cat ledger.txt" }
                : { command: "cat ledger.txt", description: "Prints the ledger" },
        });
        await turn("Search what we know of the harbor office.", "The search is done.", {
            id: "tooluse_h704_search",
            tool: "eidnara_search",
            input: { query: `harbor office ${QUERY_MARK}` },
        });
        log("typed rule, read, bash and search are done");
        await waitFor(
            "the rule read for memory",
            async () => (store.queue(sessionId).waiting === 0 ? true : undefined),
            240_000,
            () => "",
        ).catch((error) => log(`capture did not settle: ${String(error).slice(0, 200)}`));
        await settleSearch("s1-turns");
        census("s1-turns");

        if (process.env.H704_MODE === "link" || process.env.H704_MODE === "join") {
            // "join" runs util-linux's `hardlink` with its defaults over the stopped data root in the place of the copy.
            const isJoin = process.env.H704_MODE === "join";
            // A copy of the stopped data root made with hard links, as `cp -al` makes one, and the day that follows it.
            const cli = join(pkg("cli"), "dist/index.js");
            const hostBin = join(pkg("host-linux-x64-gnu"), "payload/bin/eidnara-host");
            const said: string[] = [];
            const say = (what: string, text: string) => {
                said.push(`### ${what}\n${text}\n`);
                writeFileSync(join(RUN_DIR, "link-walk.txt"), said.join("\n"));
            };
            const daemonLog = () => {
                const file = join(dataDir, ".eidnara-coordination/eidnara.log");
                const lines = existsSync(file) ? readFileSync(file, "utf8").split("\n") : [];
                return lines
                    .filter((line) => !/eidnara-pass-timing|project memory block/.test(line))
                    .slice(-14)
                    .join("\n");
            };
            const searched = async (id: string): Promise<string> => {
                await turn(
                    "Search what we know of the harbor office and the ferry.",
                    "The search is done.",
                    {
                        id,
                        tool: "eidnara_search",
                        input: { query: "harbor office ferry quay" },
                    },
                );
                return (
                    peer.requests
                        .flatMap(({ toolResults }) => toolResults)
                        .find((result) => result.id === id)?.text ?? "(no result)"
                );
            };
            const objects = () =>
                run(
                    "bash",
                    [
                        "-c",
                        `find "${dataDir}/eidnara/context/kernel/artifacts/objects" -type f -printf "%n links %s bytes %f\\n" 2>&1 | sort | uniq -c`,
                    ],
                    own,
                );
            say("list before the copy", await terminal.command("eidnara-memory-mark", "list"));
            say("search before the copy", await searched("tooluse_h704_s1"));
            say("artifact objects before the copy", objects());
            await terminal.quit();
            say("stop", stopDaemon());
            const backup = join(RUN_DIR, "backup-eidnara");
            say(
                isJoin
                    ? "hardlink (defaults) over the stopped data root"
                    : "cp -al of the stopped data root",
                isJoin
                    ? run("hardlink", ["-v", join(dataDir, "eidnara")], own)
                    : run("cp", ["-al", join(dataDir, "eidnara"), backup], own),
            );
            say("artifact objects behind the copy", objects());
            census("s2-copied");
            terminal = await user.open(terminal.session);
            await waitFor(
                "a daemon that serves the session again",
                async () => {
                    const before = store.queue(sessionId).queued;
                    await turn("Good evening.", "Good evening to you.").catch(() => undefined);
                    await Bun.sleep(2_000);
                    return store.queue(sessionId).queued > before ? true : undefined;
                },
                isJoin ? 90_000 : 300_000,
                () => "",
            ).catch((error) => say("NO SECOND START", String(error).slice(0, 300)));
            await Bun.sleep(5_000);
            say("daemon status behind the start", run("node", [cli, "daemon", "status"], own));
            say("search status behind the start", run(hostBin, ["search", "status"], own));
            say("daemon log behind the start", daemonLog());
            say("notices", terminal.told.join("\n"));
            say("list behind the start", await terminal.command("eidnara-memory-mark", "list"));
            say("search behind the start", await searched("tooluse_h704_s2"));
            await turn(`Please keep a second rule. ${RULE2}`, "Noted, I will keep that one too.");
            await waitFor(
                "the second rule read for memory",
                async () => (store.queue(sessionId).waiting === 0 ? true : undefined),
                120_000,
                () => "",
            ).catch((error) => say("SECOND RULE NOT READ", String(error).slice(0, 200)));
            await Bun.sleep(8_000);
            say(
                "list behind the second rule",
                await terminal.command("eidnara-memory-mark", "list"),
            );
            say("search behind the second rule", await searched("tooluse_h704_s3"));
            say("daemon log behind the second rule", daemonLog());
            const listed = said.join("\n");
            const id = /mem_[0-9a-f]{32}/.exec(listed)?.[0] ?? "";
            const erase = () =>
                run(
                    hostBin,
                    [
                        "workspace",
                        "erase-record",
                        "--workspace",
                        "any",
                        "--directory",
                        workdir,
                        "--key",
                        id,
                        "--operator",
                        "h704",
                    ],
                    own,
                );
            say(`erase of ${id} with the copy standing`, erase());
            await Bun.sleep(10_000);
            say("the same erase 10 s later", erase());
            say("search status", run(hostBin, ["search", "status"], own));
            census("s3-linked");
            say(
                isJoin
                    ? "the joined files parted again (each copied to a file of its own)"
                    : "removal of the copy",
                isJoin
                    ? run(
                          "bash",
                          [
                              "-c",
                              `find "${dataDir}/eidnara" -type f -links +1 -print0 | while IFS= read -r -d "" f; do cp -p "$f" "$f.own" && mv -f "$f.own" "$f" && echo "parted $f"; done | wc -l`,
                          ],
                          own,
                      )
                    : run("rm", ["-rf", "--", backup], own),
            );
            await Bun.sleep(10_000);
            say("artifact objects behind the removal", objects());
            say("the same erase behind the removal", erase());
            await Bun.sleep(10_000);
            say("the same erase 10 s later again", erase());
            say("list at the end", await terminal.command("eidnara-memory-mark", "list"));
            say("daemon log at the end", daemonLog());
            await terminal.quit();
            say("last stop", stopDaemon());
            census("s4-end");
            return;
        }

        if (process.env.H704_MODE === "crash") {
            // The daemon is killed while a model run of its own is under way, and the harness starts it again.
            let release: (() => void) | undefined;
            let isHeld = false;
            const hold = new Promise<void>((resolve) => {
                release = resolve;
            });
            peer.holds = ({ caller }) => {
                if (caller !== "history_summarizer") return undefined;
                isHeld = true;
                return hold;
            };
            peer.conversationInputTokens = 3_000;
            for (let filler = 1; filler <= 10; filler += 1)
                await turn(`filler turn ${filler}: ${BALLAST}`, "bedrock peer answer");
            peer.conversationInputTokens = 27_000;
            await turn(`the turn that fills the window: ${BALLAST}`, "bedrock peer answer");
            peer.conversationInputTokens = 500;
            for (let behind = 1; behind <= 8 && !isHeld; behind += 1) {
                await turn(`behind the fold, turn ${behind}: go on.`, "bedrock peer answer");
                await Bun.sleep(3_000);
            }
            log(`the summarizer's request is held: ${isHeld}`);
            await Bun.sleep(1_000);
            census("s2-held");
            const daemons = spawnSync("ls", ["/proc"], { encoding: "utf8" })
                .stdout.split("\n")
                .filter((name) => /^\d+$/.test(name))
                .filter((pid) => {
                    const exe = spawnSync("readlink", [`/proc/${pid}/exe`], {
                        encoding: "utf8",
                    }).stdout.trim();
                    const command = existsSync(`/proc/${pid}/cmdline`)
                        ? readFileSync(`/proc/${pid}/cmdline`, "latin1")
                        : "";
                    return (
                        exe.startsWith(dataDir) &&
                        exe.endsWith("eidnara-host") &&
                        command.includes("serve")
                    );
                });
            for (const pid of daemons) process.kill(Number(pid), "SIGKILL");
            log(`killed the daemon: ${daemons.join(", ")}`);
            await Bun.sleep(3_000);
            processes("p3-killed");
            census("s3-killed");
            release?.();
            await waitFor(
                "a daemon that the harness started again",
                async () => {
                    const before = store.queue(sessionId).queued;
                    await turn("Good evening.", "Good evening to you.").catch(() => undefined);
                    await Bun.sleep(2_000);
                    return store.queue(sessionId).queued > before ? true : undefined;
                },
                300_000,
                () => "",
            ).catch((error) => log(`no second start: ${String(error).slice(0, 200)}`));
            await Bun.sleep(5_000);
            processes("p4-started-again");
            census("s4-restarted");
            await terminal.quit();
            log(`stop: ${stopDaemon()}`);
            await Bun.sleep(2_000);
            census("s5-end");
            return;
        }

        // The fold, as `foldSession` of `src/standing-rules.ts` brings one about.
        peer.conversationInputTokens = 3_000;
        for (let filler = 1; filler <= 10; filler += 1)
            await turn(`filler turn ${filler}: ${BALLAST}`, "bedrock peer answer");
        peer.conversationInputTokens = 27_000;
        await turn(`the turn that fills the window: ${BALLAST}`, "bedrock peer answer");
        peer.conversationInputTokens = 500;
        for (let behind = 1; behind <= 8 && store.summaries(sessionId).length === 0; behind += 1) {
            await turn(`behind the fold, turn ${behind}: go on.`, "bedrock peer answer");
            await Bun.sleep(3_000);
        }
        await waitFor(
            "a summary of the session",
            async () => (store.summaries(sessionId).length > 0 ? true : undefined),
            240_000,
            () => "",
        ).catch((error) => log(`NO FOLD: ${String(error).slice(0, 200)}`));
        const summaries = store.summaries(sessionId);
        log(`summaries: ${summaries.length}`);
        writeFileSync(join(RUN_DIR, "summaries.json"), JSON.stringify(summaries, null, 2));
        await turn("One more turn behind the fold: what do you hold?", "bedrock peer answer");
        processes("p2-folded");
        await settleSearch("s2-folded");
        census("s2-folded");

        await host(own, workdir).catch((error) =>
            log(`HOST FAILED: ${String(error).slice(0, 300)}`),
        );
        await Bun.sleep(2_000);
        await settleSearch("s3-host");
        census("s3-host");

        // The list of memories, and the erase of the typed rule by its id.
        const listed = await terminal.command("eidnara-memory-mark", "list");
        writeFileSync(
            join(RUN_DIR, "memory-list.txt"),
            `${listed}\n---told---\n${terminal.told.join("\n")}\n`,
        );
        let id = /mem_[0-9a-f]{32}/.exec(`${listed}\n${terminal.told.join("\n")}`)?.[0];
        if (!id) {
            const kernel = join(dataDir, "eidnara/context/kernel/kernel.sqlite");
            const held = existsSync(kernel) ? readFileSync(kernel).toString("latin1") : "";
            const at = held.indexOf("h704typedrule");
            id = /mem_[0-9a-f]{32}/.exec(held.slice(Math.max(0, at - 4_000), at + 4_000))?.[0];
            log(`the list gave no id; the store's bytes near the rule give ${id}`);
        }
        if (id) {
            const host = join(pkg("host-linux-x64-gnu"), "payload/bin/eidnara-host");
            const erased = run(
                host,
                [
                    "workspace",
                    "erase-record",
                    "--workspace",
                    "any",
                    "--directory",
                    workdir,
                    "--key",
                    id,
                    "--operator",
                    "h704",
                ],
                own,
            );
            log(`erase of ${id}: ${erased}`);
            writeFileSync(join(RUN_DIR, "erase.txt"), `${id}\n${erased}\n`);
        } else log("NO ERASE: no memory id was found");
        await Bun.sleep(3_000);
        await settleSearch("s4-erased");
        census("s4-erased");

        // The stop, and the start by the harness that goes on with the session.
        await terminal.quit();
        log(`stop: ${stopDaemon()}`);
        processes("p3-stopped");
        census("s5-stopped");
        terminal = await user.open(terminal.session);
        await waitFor(
            "a daemon that serves the session again",
            async () => {
                const before = store.queue(sessionId).queued;
                await turn("Good evening.", "Good evening to you.");
                await Bun.sleep(1_500);
                return store.queue(sessionId).queued > before ? true : undefined;
            },
            240_000,
            () => "",
        ).catch((error) => log(`no second start: ${String(error).slice(0, 200)}`));
        processes("p4-started-again");
        await terminal.quit();
        log(`stop: ${stopDaemon()}`);
        await Bun.sleep(2_000);
        census("s6-end");
    } finally {
        // What each request to the model held, by caller: the marks in it and its size, and no other text.
        const sent = peer.requests.map(({ caller, status, toolNames, toolResults, request }) => {
            const text = `${request?.system ?? ""}\n${request?.messages ?? ""}`;
            const results = toolResults.map(({ text: result }) => result).join("\n");
            return {
                caller,
                status,
                bytes: text.length,
                tools: toolNames.length,
                marks: MARKS.filter(({ value }) => text.includes(value)).map(({ id }) => id),
                resultMarks: MARKS.filter(({ value }) => results.includes(value)).map(
                    ({ id }) => id,
                ),
                resultBytes: results.length,
            };
        });
        writeFileSync(join(RUN_DIR, "peer-requests.json"), JSON.stringify(sent, null, 1));
        const tools = peer.requests.flatMap(({ toolResults }) => toolResults);
        writeFileSync(join(RUN_DIR, "tool-results.json"), JSON.stringify(tools, null, 1));
        await ends.run();
        log("the day has ended");
    }
}

await main().catch((error) => {
    console.error(error);
    process.exitCode = 1;
});
process.exit(process.exitCode ?? 0);
