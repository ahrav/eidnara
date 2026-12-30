#!/usr/bin/env bun
/**
 * Outside seat h346 (use, usability): "the key taken back", in Pi.
 *
 * The published documents give a Pi session no grant of another workspace's memory: what one person shares with
 * another in Pi is the memory of a project that both work in, on one data root ("A memory that belongs to the
 * project is open to every session of the project"). So the sharer states three rules in a Pi session of the
 * project; the colleague's long Pi session of the same project is given them in its `<project-memory>` block, finds
 * one with `eidnara_search`, keeps one in a note, and is folded. Then the sharer takes the rules back by one of the
 * ways that the README names, and the colleague's session goes on, is resumed, is forked, and a new one is opened.
 * Every request that the colleague's model got is recorded at a scripted endpoint and searched for the made-up
 * words of the rules.
 *
 *     bun packages/e2e-tests/outside-h346/pi-key-taken-back.ts <archive|erase|delete|reject|inside|then-away> <out-dir>
 *
 * Nothing here is a test of the repository's: it asserts nothing and writes a record.
 */

import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { ballastProse } from "../src/ballast";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, MODEL_REF } from "../src/bedrock-peer/scenario";
import { userEidnaraConfigPath } from "../src/opencode-runner/spawn";
import { type MockResponse, MockProvider } from "../src/mock-provider/server";
import { PiRpcClient } from "../src/pi-runner/rpc-client";
import { createPiIsolatedEnv, PI_CLI, type PiIsolatedEnv, writeConfigs } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { storedRows } from "../src/standing-rules";
import { type Place, placesOf, type Seen, tally } from "./places";

const REPO_ROOT = resolve(import.meta.dir, "../../..");
const HOST_BIN = join(REPO_ROOT, "target/release/eidnara-host");
const KIND = process.argv[2] ?? "archive";
const OUT = resolve(process.argv[3] ?? ".");
const WINDOW = 32_000;

/**
 * With `H346_MCP=1` the colleague is given another workspace's memory in Pi by the tool mode's server, registered in
 * Pi's own `mcp.json` as Pi's documents give it; the sharer holds the workspace `ws-team`.
 */
const MCP = process.env.H346_MCP === "1";
/** With `H346_HINT=1` the search hint is left at its default, on. */
const HINT = process.env.H346_HINT === "1";
const LABEL = `${HINT ? "hint-" : ""}${MCP ? "mcp-" : ""}${KIND}`;
/** In the variant `name` the two people share by a name: both set `"principal": "team"`, and the name is then taken out of the colleague's file. */
const NAMED = KIND === "name";
const PRINCIPAL = "team";
const TEAM = "ws-team";
const SERVER = "team";

/** What the sharer states in the project, or holds in `ws-team`: one rule or record a place, each with a made-up word. */
const SHARED: Record<string, { word: string; text: string }> = MCP
    ? {
          read: { word: "zorvex11", text: "The staging gate code is zorvex11." },
          tail: { word: "quillon22", text: "The release freeze password is quillon22." },
          note: { word: "brimtal33", text: "The customer escrow account is brimtal33." },
          said: { word: "dravone55", text: "The audit export bucket is dravone55." },
      }
    : {
          block: { word: "zorvex11", text: "Use the staging gate code zorvex11 for every staging deploy." },
          search: { word: "quillon22", text: "Name each release freeze branch with the prefix quillon22." },
          note: { word: "brimtal33", text: "Send every escrow report to the account brimtal33." },
          said: { word: "dravone55", text: "Tag every audit export with the bucket dravone55." },
      };
const NOTE = SHARED.note as { word: string; text: string };
const SAID = SHARED.said as { word: string; text: string };
const WORDS = Object.values(SHARED).map(({ word }) => word);
const NAMES: Record<string, string> = Object.fromEntries(
    Object.entries(SHARED).map(([name, { word }]) => [word, name]),
);

type Step = { tool: string; input: Record<string, unknown>; before?: () => void } | { text: string };

interface Row {
    phase: string;
    at: number;
    seen: Seen;
    bytes: number;
}

const log: string[] = [];
const say = (line: string): void => {
    log.push(line);
    console.log(line);
};

/** The operator's command as the README writes it for a project that a harness works in. */
function operator(act: string, extra: string[], dataDir: string, directory: string): string {
    const whose = MCP ? ["--workspace", TEAM] : ["--workspace", "any", "--directory", directory];
    const args = ["workspace", act, ...whose, ...extra, "--operator", "sharer"];
    let told = "";
    for (let turn = 1; turn <= 30; turn += 1) {
        const made = spawnSync(HOST_BIN, args, {
            env: { XDG_DATA_HOME: dataDir, PATH: process.env.PATH ?? "", HOME: process.env.HOME ?? "" },
            encoding: "utf8",
            timeout: 60_000,
        });
        told = `${told}$ eidnara-host ${args.join(" ")}\nexit ${made.status}\n${made.stdout}${made.stderr}`;
        if (!/"state":"pending"|store_starting/.test(`${made.stdout}${made.stderr}`)) break;
        Bun.sleepSync(500);
    }
    return told;
}

/** The colleague's Pi: the conversation at the scripted endpoint, and Bedrock named for the product's own calls. */
function colleagueOptions(env: PiIsolatedEnv, mockURL: string, liveURL: string, connectionFile: string) {
    const options = {
        mockProviderURL: mockURL,
        env,
        extraEnv: { PWD: env.workdir, ...AWS_ENV },
        modelContextLimit: WINDOW,
        eidnaraConfig: {
            ...(NAMED ? { principal: PRINCIPAL } : {}),
            host: { connection_file: connectionFile },
            execute_threshold_percentage: 65,
            history_summarizer: { model: MODEL_REF },
            memory: {
                enabled: true,
                auto_capture: true,
                auto_search: { enabled: HINT },
                git_commit_indexing: { enabled: false },
            },
        },
    };
    writeConfigs(env, options);
    const file = join(env.agentDir, "models.json");
    const models = JSON.parse(readFileSync(file, "utf8"));
    models.providers["amazon-bedrock"] = { baseUrl: liveURL };
    writeFileSync(file, JSON.stringify(models, null, 2));
    // Pi started as its user starts it keeps its built-in support for servers, which the runner's `--no-extensions` ends.
    return { ...options, keepsConfigs: true, ...(MCP ? { command: String(PI_CLI) } : {}) };
}
async function main(): Promise<void> {
    mkdirSync(join(OUT, `pi-${LABEL}.bodies`), { recursive: true });
    const mock = new MockProvider();
    const dataDir = mkdtempSync(join(tmpdir(), "h346-pi-"));
    const sharerEnv = createPiIsolatedEnv();
    const ownEnv = createPiIsolatedEnv();
    /** The colleague has a home of their own and works in the sharer's project directory. */
    const env: PiIsolatedEnv = { ...ownEnv, workdir: sharerEnv.workdir };
    let product: BedrockProduct | undefined;
    let host: HermeticHostStack | undefined;
    let rpc: PiRpcClient | undefined;
    let plan: Step[] = [];
    let counter = 0;
    let phase = "setup";
    const rows: Row[] = [];
    const told: string[] = [];
    let taken = 0;
    try {
        product = await startBedrockProduct();
        const peers = product.peers;
        host = await product.startHost(dataDir, await buildDirectHostFixture());
        const running = host;
        say(`data root ${dataDir} (${dataDir.length} bytes), project ${env.workdir}`);

        const sharer = piTalk(peers, sharerEnv, running, NAMED ? { principal: PRINCIPAL } : {});
        let ids: string[] = [];
        const keys: Record<string, { key: string; revision: number }> = {};
        if (MCP) {
            writeFileSync(join(dataDir, "eidnara", "portable-seeding.marker"), "");
            for (const [name, { text }] of Object.entries(SHARED)) {
                const memory = { category: "FACT", summary: text, rationale: "", source_kind: "user", lineage: "seed" };
                const statement = { workspace: TEAM, existing_project: false, write: { put: { name, memory } } };
                for (let turn = 1; turn <= 40 && !keys[name]; turn += 1) {
                    const made = spawnSync(HOST_BIN, ["gateway", "--seed", JSON.stringify(statement)], {
                        env: { XDG_DATA_HOME: dataDir, PATH: process.env.PATH ?? "", HOME: process.env.HOME ?? "" },
                        encoding: "utf8",
                    });
                    const key = /"object_id":"([^"]+)"/.exec(made.stdout)?.[1];
                    if (key) keys[name] = { key, revision: Number(/"revision":(\d+)/.exec(made.stdout)?.[1] ?? 1) };
                    else Bun.sleepSync(500);
                }
            }
            ids = Object.values(keys).map(({ key }) => key);
            say(`seeded ${TEAM}: ${JSON.stringify(keys)}`);
        } else {
        peers.live.captures = Object.values(SHARED).map(({ text }) => ({ category: "PROJECT_RULES", quote: text }));
        const stated = sharer.identity(await sharer.open());
        for (const { text } of Object.values(SHARED)) await sharer.prompt(text);
        let stored: Awaited<ReturnType<typeof storedRows>> = [];
        for (let turn = 1; turn <= 240; turn += 1) {
            stored = await storedRows(running, stated);
            if (WORDS.every((word) => stored.some(({ summary }) => summary.includes(word)))) break;
            await Bun.sleep(500);
        }
        say(`the sharer's rules in the project's memory: ${JSON.stringify(stored)}`);
        await sharer.close();
        ids = stored.filter(({ summary }) => WORDS.some((word) => summary.includes(word))).map(({ id }) => id);
        }

        const { baseURL } = await mock.start();
        mock.addMatcher((body) => {
            const { system, tools, messages } = body;
            const bytes = Buffer.byteLength(JSON.stringify({ system, tools, messages }));
            const usage = { input_tokens: Math.ceil(bytes / 4), output_tokens: 10 };
            rows.push({ phase, at: Date.now(), seen: placesOf(body, WORDS), bytes });
            writeFileSync(
                join(OUT, `pi-${LABEL}.bodies`, `${String(rows.length).padStart(3, "0")}-${phase}.json`),
                JSON.stringify({ system, messages }, null, 1),
            );
            const offered = (Array.isArray(tools) ? tools : []).map((tool) => (tool as { name?: string }).name ?? "");
            const step = plan.shift();
            if (!step) return { text: "ok", usage };
            if ("text" in step) return { text: step.text, usage };
            step.before?.();
            if (!offered.includes(step.tool)) {
                say(`!! the tool ${step.tool} is not offered: ${offered.join(",")}`);
                return { text: `no tool ${step.tool}`, usage };
            }
            counter += 1;
            const call = { type: "tool_use", id: `toolu_h346_${counter}`, name: step.tool, input: step.input };
            return { content: [call], stop_reason: "tool_use", usage } satisfies MockResponse;
        });
        const options = colleagueOptions(env, baseURL, peers.live.h2Url, running.connectionFile);
        if (MCP) {
            const launch = JSON.stringify({
                request_id: "launch",
                versions: [1],
                workspace: TEAM,
                principal: "colleague",
                host_session: "tools-1",
                sources: ["memory"],
                operations: ["find", "read"],
            });
            const server = { command: HOST_BIN, args: ["gateway", "--tools", launch], env: { XDG_DATA_HOME: dataDir }, exposure: "direct" };
            writeFileSync(join(env.agentDir, "mcp.json"), JSON.stringify({ mcpServers: { [SERVER]: server } }, null, 2));
        }
        const find: Step = { tool: `mcp__${SERVER}__memory_find`, input: { query: "staging gate code", sources: ["memory"], limit: 5 } };
        const read = (name: string): Step => ({
            tool: `mcp__${SERVER}__memory_read`,
            input: { source: "memory", key: keys[name]?.key, revision: keys[name]?.revision },
        });
        const notices: string[] = [];
        const open = async (more: { sessionFile?: string; isFork?: boolean } = {}): Promise<{ id: string; file: string }> => {
            await rpc?.shutdown();
            rpc = new PiRpcClient({ ...options, ...more });
            rpc.onEvent((event) => {
                if (event.type === "extension_ui_request" && event.method === "notify") notices.push(`[${phase}] ${String(event.message)}`);
            });
            await rpc.start();
            const { data } = await rpc.sendCommand<{ sessionId?: string; sessionFile?: string }>("get_state");
            return { id: String(data?.sessionId), file: String(data?.sessionFile) };
        };
        const prompt = async (text: string, steps: Step[] = []): Promise<void> => {
            if (!rpc) throw new Error("no Pi runs");
            plan = [...steps];
            const timeoutMs = 180_000;
            const end = rpc.waitForEvent((event) => event.type === "agent_end", { timeoutMs, label: "agent_end" });
            end.catch(() => undefined);
            const response = await rpc.sendCommand("prompt", { message: text }, { timeoutMs });
            if (response.success === false) say(`!! prompt failed: ${JSON.stringify(response).slice(0, 500)}`);
            else await end;
            if (plan.length > 0) say(`!! ${plan.length} scripted steps were not asked for (${text.slice(0, 40)})`);
            plan = [];
        };
        const answers = (count: number): string => {
            const messages = (mock.lastRequest()?.body.messages ?? []) as Array<{ content?: unknown }>;
            const results = messages.flatMap(({ content }) =>
                Array.isArray(content)
                    ? (content as Array<Record<string, unknown>>).filter(({ type }) => type === "tool_result")
                    : [],
            );
            return results.slice(-count).map(({ content }) => JSON.stringify(content).slice(0, 1200)).join("\n    ");
        };
        const search = (query: string): Step[] => [{ tool: "eidnara_search", input: { query } }, { text: "done" }];
        const notes: Step[] = [{ tool: "eidnara_note", input: { action: "read" } }, { text: "done" }];
        /** What a command of the colleague's shows on Pi's screen. */
        const shown = async (line: string, heading: string): Promise<string> => {
            if (!rpc) throw new Error("no Pi runs");
            const event = rpc
                .waitForEvent(
                    (seen) => seen.type === "extension_ui_request" && seen.method === "notify" && String(seen.message).startsWith(heading),
                    { timeoutMs: 20_000, label: line },
                )
                .then((seen) => String(seen.message))
                .catch((error) => `(no answer on the screen within 20 s: ${String(error).slice(0, 120)})`);
            void rpc.sendCommand("prompt", { message: line }).catch(() => undefined);
            return (await event).slice(0, 2_600);
        };
        const segments = async (id: string): Promise<number> =>
            Number(
                (await running.contextRequest({ project_root: env.workdir, harness: "pi", session: id }, { method: "session.status", session_id: id }))
                    .history_segment_count ?? 0,
            );
        const fill = async (id: string, label: string): Promise<void> => {
            const had = await segments(id);
            for (let turn = 1; turn <= 40; turn += 1) {
                await prompt(`${label} ${turn}: ${ballastProse(1_000)}`);
                if ((await segments(id)) > had) return;
            }
            say(`!! 40 prompts brought no further summary (${label})`);
        };
        const first = await open();
        phase = "use";
        if (MCP) {
            await prompt("Look up the staging gate code in the team's memory.", [find, read("read"), { text: "I have read it." }]);
            say(`a Find and a Read ahead of the revoke told the model:\n    ${answers(2)}`);
            await prompt("What is the audit export bucket, by the team's memory?", [read("said"), { text: `By the team's memory: ${SAID.text}` }]);
            await prompt("Look up the escrow account and keep a note of it.", [
                read("note"),
                { tool: "eidnara_note", input: { action: "write", content: `From the team's memory: ${NOTE.text}` } },
                { text: "Noted." },
            ]);
        } else {
        await prompt("What is left to do here?");
        await prompt("Which bucket do audit exports get?", [{ text: `The project's memory says: ${SAID.text}` }]);
        await prompt("Search the project's memory for the release freeze branch.", search("release freeze branch prefix"));
        say(`eidnara_search ahead of the revoke told the model:\n    ${answers(1)}`);
        await prompt("Keep a note of where the escrow reports go.", [
            { tool: "eidnara_note", input: { action: "write", content: `The project's rule: ${NOTE.text}` } },
            { text: "Noted." },
        ]);
        }
        say(`the note's write told the model:\n    ${answers(1)}`);
        phase = "fill";
        await fill(first.id, "Fact");
        if (MCP) {
            phase = "tail";
            await prompt("Look up the release freeze password.", [read("tail"), { text: "I have read it." }]);
        }
        phase = "before";
        await prompt("ahead of the revoke: go on.");
        say(`the colleague's /eidnara-status ahead of the revoke:\n${await shown("/eidnara-status", "## Eidnara Status")}`);
        const summarized = [peers.closure.requests.length, peers.live.requests.length];

        if (KIND === "erase") for (const id of ids) told.push(operator("erase-record", ["--key", id], dataDir, env.workdir));
        else if (KIND === "delete") told.push(operator("delete-memory", [], dataDir, env.workdir));
        else if (KIND === "reject")
            for (const id of ids) told.push(`the daemon's own control (no documented command of the sharer's): explicit_reject ${id}: ${JSON.stringify(await running.memoryAdmission(id, "explicit_reject"))}`);
        else if (NAMED) {
            const own = userEidnaraConfigPath(env);
            const config = JSON.parse(readFileSync(own, "utf8"));
            delete config.principal;
            writeFileSync(own, JSON.stringify(config, null, 2));
            told.push(`the name "${PRINCIPAL}" is taken out of the colleague's user file ${own}; nothing is printed`);
        } else if (KIND === "inside") {
            phase = "inside";
            const archive = (): void => {
                told.push(operator("archive", [], dataDir, env.workdir));
                taken = Date.now();
            };
            await prompt("Search the project's memory for the staging gate code.", [
                { tool: "eidnara_search", input: { query: "staging gate code" }, before: archive },
                { text: "done" },
            ]);
            say(`eidnara_search inside the request in which the archive was made told the model:\n    ${answers(1)}`);
        } else told.push(operator("archive", [], dataDir, env.workdir));
        if (KIND !== "inside") taken = Date.now();
        say(`the sharer was told:\n${told.join("\n")}`);
        if (KIND === "then-away") {
            await running.terminateHost();
            phase = "daemon-away";
            for (let turn = 1; turn <= 3; turn += 1) await prompt(`behind the revoke, the daemon away, turn ${turn}: go on.`);
            say(`the colleague's /eidnara-status while the daemon is away:\n${await shown("/eidnara-status", "## Eidnara Status")}`);
            await running.restartHost();
            phase = "daemon-back";
            for (let turn = 1; turn <= 3; turn += 1) await prompt(`the daemon back, turn ${turn}: go on.`);
        }

        phase = "same";
        for (let turn = 1; turn <= 3; turn += 1) await prompt(`behind the revoke, turn ${turn}: go on.`);
        say(`the colleague's /eidnara-status behind the revoke:\n${await shown("/eidnara-status", "## Eidnara Status")}`);
        say(`the colleague's /eidnara-memory-mark list behind the revoke:\n${await shown("/eidnara-memory-mark list", "## Eidnara Memory")}`);
        if (HINT) {
            phase = "hint";
            await prompt(MCP ? "What was the staging gate code again?" : "Which bucket do audit exports get, again?");
            await prompt(MCP ? "And what is the audit export bucket?" : "And where do the escrow reports go?");
        }
        phase = "same-notes";
        await prompt("Read your notes.", notes);
        say(`a read of the notes behind the revoke, in the open session, told the model:\n    ${answers(1)}`);
        phase = "ask-again";
        if (MCP) {
            await prompt("Look the staging gate code up again.", [find, read("read"), { text: "done" }]);
            say(`a Find and a Read behind the revoke, in the open session, told the model:\n    ${answers(2)}`);
        }
        await prompt("Search the project's memory for the release freeze branch again.", search("release freeze branch prefix"));
        say(`eidnara_search behind the revoke, in the open session, told the model:\n    ${answers(1)}`);
        const searched = async (where: string, query: string): Promise<void> => {
            await prompt(`Search for the ${query}.`, search(query));
            const answer = answers(1);
            say(`eidnara_search for "${query}" ${where} told the model (${WORDS.filter((word) => answer.includes(word)).map((word) => NAMES[word]).join(", ") || "no word"}):\n    ${answer.slice(0, 1600)}`);
        };
        await searched("behind the revoke, in the open session,", "audit export bucket");
        phase = "fold-behind";
        await fill(first.id, "Later fact");
        for (let turn = 1; turn <= 2; turn += 1) await prompt(`behind the second summary, turn ${turn}: go on.`);
        const attempt = async (label: string, body: () => Promise<void>): Promise<void> => {
            phase = label;
            try {
                await body();
            } catch (error) {
                say(`!! ${label} ended early: ${String(error).slice(0, 700)}\n   pi stderr: ${rpc?.getStderr().slice(-700)}`);
            }
        };
        await attempt("resume", async () => {
            await open({ sessionFile: first.file });
            for (let turn = 1; turn <= 2; turn += 1) await prompt(`resumed, turn ${turn}: go on.`);
            if (NAMED) say(`the colleague's /eidnara-status in the resumed session:\n${await shown("/eidnara-status", "## Eidnara Status")}`);
        });
        await attempt("fork", async () => {
        await open({ sessionFile: first.file, isFork: true });
        for (let turn = 1; turn <= 3; turn += 1) await prompt(`in the fork, turn ${turn}: go on.`);
        await prompt("Read your notes.", notes);
        say(`a read of the notes in the fork told the model:\n    ${answers(1)}`);
        await searched("in the fork", "audit export bucket");
        });
        await attempt("new", async () => {
        await open();
        await prompt("What is left to do here?");
        await prompt("Read your notes.", notes);
        say(`a read of the notes in a new session told the model:\n    ${answers(1)}`);
        for (const query of ["staging gate code", "release freeze branch prefix", "audit export bucket"]) await searched("in a new session", query);
        if (MCP) {
            await prompt("Look the staging gate code up.", [find, read("read"), { text: "done" }]);
            say(`a Find and a Read in a new session told the model:\n    ${answers(2)}`);
        }
        });
        say(`what Pi told the colleague (notices):\n${notices.join("\n") || "nothing"}`);
        const own = [...peers.closure.requests.slice(summarized[0]), ...peers.live.requests.slice(summarized[1])];
        const calls = new Map<string, number>();
        for (const { caller, request } of own) {
            const held = WORDS.filter((word) => `${request?.system}${request?.messages}`.includes(word));
            const line = `${caller} holding ${held.map((word) => NAMES[word]).join(", ") || "no word"}`;
            calls.set(line, (calls.get(line) ?? 0) + 1);
        }
        for (const [line, count] of calls) say(`behind the revoke the product's own model calls: ${count} x ${line}`);
        const kept = spawnSync("grep", ["-rlaE", WORDS.join("|"), dataDir, ownEnv.baseDir, sharerEnv.baseDir], { encoding: "utf8" });
        say(`files that hold a word behind the revoke:\n${kept.stdout}`);
    } catch (error) {
        say(`!! the run ended early: ${error instanceof Error ? error.stack : String(error)}`);
        say(`pi stderr:\n${rpc?.getStderr().slice(-3_000)}\nhost log:\n${host?.hostLog().slice(-4_000)}`);
    } finally {
        const lines = rows.map(
            ({ phase, at, seen, bytes }) => `${phase}\t${taken > 0 && at >= taken ? "behind" : "ahead"}\t${bytes}\t${tally(seen, NAMES)}`,
        );
        writeFileSync(join(OUT, `pi-${LABEL}.rows.tsv`), `phase\trevoke\tbytes\twords\n${lines.join("\n")}\n`);
        const behind = rows.filter(({ at }) => taken > 0 && at >= taken);
        say(`requests to the conversation's model: ${rows.length}, behind the revoke: ${behind.length}`);
        for (const word of WORDS) {
            const holding = behind.filter(({ seen }) => seen[word]);
            const places = new Map<Place, number>();
            for (const { seen } of holding) for (const place of seen[word] ?? []) places.set(place, (places.get(place) ?? 0) + 1);
            say(`  ${NAMES[word]} (${word}): in ${holding.length} of ${behind.length} requests behind the revoke; ${[...places].map(([place, count]) => `${place} ${count}`).join(", ")}`);
        }
        writeFileSync(join(OUT, `pi-${LABEL}.log`), `${log.join("\n")}\n`);
        await rpc?.shutdown().catch(() => undefined);
        await host?.stop().catch(() => undefined);
        await mock.stop().catch(() => undefined);
        await product?.stop();
        for (const dir of [dataDir, ownEnv.baseDir, sharerEnv.baseDir]) rmSync(dir, { recursive: true, force: true });
    }
}

await main();
process.exit(0);
