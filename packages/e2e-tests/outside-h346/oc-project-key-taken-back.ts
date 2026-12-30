#!/usr/bin/env bun
/**
 * Outside seat h346 (use, usability): "the key taken back", in OpenCode, on the README's own road for two people:
 * the memory of a project that both work in. The sharer states four rules in one OpenCode session of the project;
 * the colleague's long session of the same project is given them in its `<project-memory>` block, finds one with
 * `eidnara_search`, keeps one in a note, repeats one, and is folded. Then the sharer takes the rules back, and the
 * colleague's session goes on, is resumed, is forked, and a new one is opened.
 *
 *     bun packages/e2e-tests/outside-h346/oc-project-key-taken-back.ts <archive|erase|delete|inside> <out-dir>
 *
 * Nothing here is a test of the repository's: it asserts nothing and writes a record.
 */

import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { ballastProse } from "../src/ballast";
import { detectHarnessRuntimeSources, ensurePiInstall, writeHarnessRuntime } from "../src/bedrock-peer/harness-runtime";
import { AWS_ENV, CREDENTIALS, isolateProviderEnv, MODEL_REF, type Peers, startPeers, stopPeers } from "../src/bedrock-peer/scenario";
import { type MockResponse, MockProvider } from "../src/mock-provider/server";
import { createIsolatedEnv, MOCK_MODEL_ID, type SpawnedOpencode, spawnOpencode } from "../src/opencode-runner/spawn";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { storedRows } from "../src/standing-rules";
import { type Place, placesOf, type Seen, tally } from "./places";

const REPO_ROOT = resolve(import.meta.dir, "../../..");
const HOST_BIN = join(REPO_ROOT, "target/release/eidnara-host");
const KIND = process.argv[2] ?? "archive";
const OUT = resolve(process.argv[3] ?? ".");
const MODEL = `mock-anthropic/${MOCK_MODEL_ID}`;

const SHARED: Record<string, { word: string; text: string }> = {
    block: { word: "zorvex11", text: "Use the staging gate code zorvex11 for every staging deploy." },
    search: { word: "quillon22", text: "Name each release freeze branch with the prefix quillon22." },
    note: { word: "brimtal33", text: "Send every escrow report to the account brimtal33." },
    said: { word: "dravone55", text: "Tag every audit export with the bucket dravone55." },
};
const WORDS = Object.values(SHARED).map(({ word }) => word);
const NAMES: Record<string, string> = Object.fromEntries(Object.entries(SHARED).map(([name, { word }]) => [word, name]));
const NOTE = SHARED.note as { word: string; text: string };
const SAID = SHARED.said as { word: string; text: string };

type Step = { tool: string; input: Record<string, unknown>; before?: () => void } | { text: string };
interface Row {
    phase: string;
    at: number;
    seen: Seen;
    bytes: number;
}
interface Client {
    session: {
        create(args: unknown): Promise<{ data?: { id: string } }>;
        prompt(args: unknown): Promise<{ error?: unknown }>;
        fork(args: unknown): Promise<{ data?: { id: string }; error?: unknown }>;
        command(args: unknown): Promise<{ data?: unknown; error?: unknown }>;
    };
}

const log: string[] = [];
const say = (line: string): void => {
    log.push(line);
    console.log(line);
};

function operator(act: string, extra: string[], dataDir: string, directory: string): string {
    const args = ["workspace", act, "--workspace", "any", "--directory", directory, ...extra, "--operator", "sharer"];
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
async function main(): Promise<void> {
    const sources = detectHarnessRuntimeSources();
    if (!sources.ok) throw new Error(sources.reason);
    mkdirSync(join(OUT, `ocp-${KIND}.bodies`), { recursive: true });
    const restoreEnv = isolateProviderEnv();
    const runtimeDir = mkdtempSync(join(tmpdir(), "h346-ocp-"));
    const mock = new MockProvider();
    const env = createIsolatedEnv();
    let peers: Peers | undefined;
    let host: HermeticHostStack | undefined;
    let opencode: SpawnedOpencode | undefined;
    let plan: Step[] = [];
    let counter = 0;
    let phase = "sharer";
    const rows: Row[] = [];
    const told: string[] = [];
    let taken = 0;
    try {
        peers = await startPeers();
        const live = peers.live;
        const { baseURL } = await mock.start();
        mock.addMatcher((body) => {
            const { system, tools, messages } = body;
            const bytes = Buffer.byteLength(JSON.stringify({ system, tools, messages }));
            const usage = { input_tokens: Math.ceil(bytes / 4), output_tokens: 10 };
            if (JSON.stringify(system ?? "").includes("You are a title generator"))
                return { text: "a title", usage: { input_tokens: 10, output_tokens: 3 } };
            rows.push({ phase, at: Date.now(), seen: placesOf(body, WORDS), bytes });
            writeFileSync(
                join(OUT, `ocp-${KIND}.bodies`, `${String(rows.length).padStart(3, "0")}-${phase}.json`),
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
        host = await HermeticHostStack.start({
            dataDir: env.dataDir,
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 180_000,
            harnessRuntime: writeHarnessRuntime({
                dir: runtimeDir,
                sources: sources.sources,
                piInstall: ensurePiInstall(),
                opencodeBaseUrl: peers.closure.http1Url,
                piBaseUrl: peers.closure.h2Url,
                anthropicSentinelUrl: peers.sentinel.http1Url,
                credentials: CREDENTIALS,
            }),
            credentialSource: AWS_ENV,
            daemonConfig: { history_summarizer: { module_model: MODEL_REF }, memory: { auto_capture: true } },
        });
        const running = host;
        say(`data root ${env.dataDir} (${env.dataDir.length} bytes), project ${env.workdir}`);
        const sdk = await import("@opencode-ai/sdk");
        const open = async (): Promise<Client> => {
            await opencode?.kill();
            opencode = await spawnOpencode({
                mockProviderURL: baseURL,
                existingEnv: env,
                userHostConnectionFile: running.connectionFile,
                modelContextLimit: 32_000,
                openCodeConfigExtra: {
                    small_model: MODEL,
                    provider: { "amazon-bedrock": { options: { baseURL: live.http1Url, region: CREDENTIALS.region } } },
                },
                eidnaraConfig: {
                    execute_threshold_percentage: 65,
                    history_summarizer: { model: MODEL_REF },
                    memory: { auto_capture: true, auto_search: { enabled: false } },
                },
                extraEnv: AWS_ENV,
            });
            return sdk.createOpencodeClient({ baseUrl: opencode.url }) as unknown as Client;
        };
        let client = await open();
        const begin = async (): Promise<string> => {
            const created = await client.session.create({ query: { directory: env.workdir } });
            if (!created.data) throw new Error("OpenCode began no session");
            return created.data.id;
        };
        const prompt = async (id: string, text: string, steps: Step[] = []): Promise<void> => {
            plan = [...steps];
            const { error } = await client.session.prompt({
                path: { id },
                body: { model: { providerID: "mock-anthropic", modelID: MOCK_MODEL_ID }, parts: [{ type: "text", text }] },
            });
            if (error) say(`!! prompt failed: ${JSON.stringify(error).slice(0, 600)}`);
            if (plan.length > 0) say(`!! ${plan.length} scripted steps were not asked for (${text.slice(0, 40)})`);
            plan = [];
        };
        const answers = (count: number): string => {
            const messages = (mock.lastRequest()?.body.messages ?? []) as Array<{ content?: unknown }>;
            const results = messages.flatMap(({ content }) =>
                Array.isArray(content) ? (content as Array<Record<string, unknown>>).filter(({ type }) => type === "tool_result") : [],
            );
            return results.slice(-count).map(({ content }) => JSON.stringify(content).slice(0, 1600)).join("\n    ");
        };
        /** What a command of the colleague's answers. No terminal shows the session, so the command's request carries the answer. */
        const shown = async (id: string, command: string, more = ""): Promise<string> => {
            const { data, error } = await client.session.command({ path: { id }, body: { command, arguments: more, model: MODEL } });
            return (typeof error === "string" ? error : JSON.stringify(error ?? data)).slice(0, 2_600);
        };
        const search = (query: string): Step[] => [{ tool: "eidnara_search", input: { query } }, { text: "done" }];
        const notes: Step[] = [{ tool: "eidnara_note", input: { action: "read" } }, { text: "done" }];
        const segments = async (id: string): Promise<number> =>
            Number((await running.primaryStatus(id, env.workdir, "session.status")).history_segment_count ?? 0);
        const fill = async (id: string, label: string): Promise<void> => {
            const had = await segments(id);
            for (let turn = 1; turn <= 40; turn += 1) {
                await prompt(id, `${label} ${turn}: ${ballastProse(1_000)}`);
                if ((await segments(id)) > had) return;
            }
            say(`!! 40 prompts brought no further summary (${label})`);
        };
        const searched = async (id: string, where: string, query: string): Promise<void> => {
            await prompt(id, `Search for the ${query}.`, search(query));
            const answer = answers(1);
            say(`eidnara_search for "${query}" ${where} told the model (${WORDS.filter((word) => answer.includes(word)).map((word) => NAMES[word]).join(", ") || "no word"}):\n    ${answer}`);
        };

        for (const peer of Object.values(peers))
            peer.captures = Object.values(SHARED).map(({ text }) => ({ category: "PROJECT_RULES", quote: text }));
        const sharer = await begin();
        for (const { text } of Object.values(SHARED)) await prompt(sharer, text);
        const identity = { project_root: env.workdir, harness: "opencode", session: sharer };
        let stored: Awaited<ReturnType<typeof storedRows>> = [];
        for (let turn = 1; turn <= 240; turn += 1) {
            stored = await storedRows(running, identity);
            if (WORDS.every((word) => stored.some(({ summary }) => summary.includes(word)))) break;
            await Bun.sleep(500);
        }
        say(`the sharer's rules in the project's memory: ${JSON.stringify(stored)}`);
        const ids = stored.filter(({ summary }) => WORDS.some((word) => summary.includes(word))).map(({ id }) => id);

        const first = await begin();
        phase = "use";
        await prompt(first, "What is left to do here?");
        await prompt(first, "Which bucket do audit exports get?", [{ text: `The project's memory says: ${SAID.text}` }]);
        await prompt(first, "Search the project's memory for the release freeze branch.", search("release freeze branch prefix"));
        say(`eidnara_search ahead of the revoke told the model:\n    ${answers(1)}`);
        await prompt(first, "Keep a note of where the escrow reports go.", [
            { tool: "eidnara_note", input: { action: "write", content: `The project's rule: ${NOTE.text}` } },
            { text: "Noted." },
        ]);
        phase = "fill";
        await fill(first, "Fact");
        phase = "before";
        await prompt(first, "ahead of the revoke: go on.");
        say(`the colleague's /eidnara-status ahead of the revoke:\n${await shown(first, "eidnara-status")}`);
        const take = (): void => {
            if (KIND === "erase") for (const id of ids) told.push(operator("erase-record", ["--key", id], env.dataDir, env.workdir));
            else if (KIND === "delete") told.push(operator("delete-memory", [], env.dataDir, env.workdir));
            else told.push(operator("archive", [], env.dataDir, env.workdir));
            taken = Date.now();
        };
        if (KIND === "inside") {
            phase = "inside";
            await prompt(first, "Search the project's memory for the staging gate code.", [
                { tool: "eidnara_search", input: { query: "staging gate code" }, before: take },
                { text: "done" },
            ]);
            say(`eidnara_search inside the request in which the archive was made told the model:\n    ${answers(1)}`);
        } else take();
        say(`the sharer was told:\n${told.join("\n")}`);

        phase = "same";
        for (let turn = 1; turn <= 6; turn += 1) await prompt(first, `behind the revoke, turn ${turn}: go on.`);
        say(`the colleague's /eidnara-status behind the revoke:\n${await shown(first, "eidnara-status")}`);
        say(`the colleague's /eidnara-memory-mark list behind the revoke:\n${await shown(first, "eidnara-memory-mark", "list")}`);
        phase = "same-notes";
        await prompt(first, "Read your notes.", notes);
        say(`a read of the notes behind the revoke, in the open session, told the model:\n    ${answers(1)}`);
        phase = "ask-again";
        await searched(first, "behind the revoke, in the open session,", "release freeze branch prefix");
        await searched(first, "behind the revoke, in the open session,", "audit export bucket");
        phase = "fold-behind";
        await fill(first, "Later fact");
        for (let turn = 1; turn <= 2; turn += 1) await prompt(first, `behind the second summary, turn ${turn}: go on.`);
        phase = "resume";
        client = await open();
        for (let turn = 1; turn <= 2; turn += 1) await prompt(first, `resumed, turn ${turn}: go on.`);
        phase = "fork";
        const fork = await client.session.fork({ path: { id: first }, body: {} });
        if (fork.data) {
            for (let turn = 1; turn <= 3; turn += 1) await prompt(fork.data.id, `in the fork, turn ${turn}: go on.`);
            await searched(fork.data.id, "in the fork", "audit export bucket");
        } else say(`!! no fork: ${JSON.stringify(fork.error).slice(0, 300)}`);
        phase = "new";
        const next = await begin();
        await prompt(next, "What is left to do here?");
        for (const query of ["staging gate code", "audit export bucket"]) await searched(next, "in a new session", query);
        phase = "sharer-again";
        await prompt(sharer, "back in the sharer's own session: go on.");
        const kept = spawnSync("grep", ["-rlaE", WORDS.join("|"), env.dataDir], { encoding: "utf8" });
        say(`files under the data root that hold a word behind the revoke:\n${kept.stdout}`);
    } catch (error) {
        say(`!! the run ended early: ${error instanceof Error ? error.stack : String(error)}`);
        say(`opencode stderr:\n${opencode?.stderr().slice(-3_000)}\nhost log:\n${host?.hostLog().slice(-4_000)}`);
    } finally {
        const lines = rows.map(
            ({ phase, at, seen, bytes }) => `${phase}\t${taken > 0 && at >= taken ? "behind" : "ahead"}\t${bytes}\t${tally(seen, NAMES)}`,
        );
        writeFileSync(join(OUT, `ocp-${KIND}.rows.tsv`), `phase\trevoke\tbytes\twords\n${lines.join("\n")}\n`);
        const behind = rows.filter(({ at }) => taken > 0 && at >= taken);
        say(`requests to the conversation's model: ${rows.length}, behind the revoke: ${behind.length}`);
        for (const word of WORDS) {
            const holding = behind.filter(({ seen }) => seen[word]);
            const places = new Map<Place, number>();
            for (const { seen } of holding) for (const place of seen[word] ?? []) places.set(place, (places.get(place) ?? 0) + 1);
            say(`  ${NAMES[word]} (${word}): in ${holding.length} of ${behind.length} requests behind the revoke; ${[...places].map(([place, count]) => `${place} ${count}`).join(", ")}`);
        }
        writeFileSync(join(OUT, `ocp-${KIND}.log`), `${log.join("\n")}\n`);
        await opencode?.kill().catch(() => undefined);
        await host?.stop().catch(() => undefined);
        await mock.stop().catch(() => undefined);
        await stopPeers(peers);
        rmSync(runtimeDir, { recursive: true, force: true });
        rmSync(resolve(env.dataDir, ".."), { recursive: true, force: true });
        restoreEnv();
    }
}

await main();
process.exit(0);
