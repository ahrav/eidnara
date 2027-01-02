/**
 * OUTSIDE SEAT h588 (explore, fields), a walk and no gate: an operator archives a project's memory under an open Pi
 * session, on a daemon of the built payload, with a scripted model. Two memories are followed by a made-up word each:
 * one that the agent wrote with `eidnara_memory` (stored for search), and one seeded as a statement of the user's.
 * The walk prints, for each request that the scripted provider got, where each word stands (the system text, or a
 * message by its place, role and kinds of part), what the session's own `eidnara_search` answers, and which files
 * under the data root hold the words. It asserts only that the walk ran.
 *
 * Run from packages/e2e-tests with the payload built:
 *   EIDNARA_E2E_PAYLOAD_DIR=<checkout>/packages/host-linux-x64-gnu bun test tests/outside-h588-archive-pi.test.ts
 */
import { describe, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { PiTestHarness } from "../src/pi-harness";
import { createPiIsolatedEnv } from "../src/pi-runner/spawn";
import { PAYLOAD_DIR_ENV, PayloadHost } from "../src/rust-runner/payload-host";
import { runScriptedPiToolCall } from "../src/scripted-pi-tool-call";
import { git } from "../src/source-corpus/materialize";

const PAYLOAD_DIR = process.env[PAYLOAD_DIR_ENV];
const TOOL_WORD = "zorvath";
const RULE_WORD = "quillon";
const TOOL_MEMORY = `The ${TOOL_WORD} staging password is rotated every ninety days.`;
const RULE = `Name every ${RULE_WORD} branch after its ticket.`;
const WORDS = [TOOL_WORD, RULE_WORD];
const USAGE = { input_tokens: 100, output_tokens: 10 };
/** The seeded rule's source kind and lineage, by the environment, so that a second run can try another pair. */
const SOURCE_KIND = process.env.H588_SOURCE_KIND ?? "user";
const LINEAGE = process.env.H588_LINEAGE ?? "eidnara_memory";

/** Where each word stands in one request of the provider. */
function placesOf(body: Record<string, unknown>): Record<string, unknown> {
    const count = (text: string, word: string) => text.split(word).length - 1;
    const system = JSON.stringify(body.system ?? "");
    const messages = Array.isArray(body.messages) ? body.messages : [];
    const places: Record<string, unknown> = {};
    for (const word of WORDS) {
        const inMessages: string[] = [];
        messages.forEach((message, index) => {
            const text = JSON.stringify(message);
            if (!text.includes(word)) return;
            const role = (message as { role?: string }).role ?? "?";
            const content = (message as { content?: unknown }).content;
            const kinds = Array.isArray(content) ? content.map((part: { type?: string }) => part.type).join("+") : "text";
            inMessages.push(`${index}:${role}:${kinds}:${count(text, word)}`);
        });
        const at = system.indexOf(word);
        places[word] = {
            system: count(system, word),
            systemExcerpt: at < 0 ? "" : system.slice(Math.max(0, at - 260), at + 90),
            messages: inMessages,
        };
    }
    return places;
}

/** The files under `root` that hold a word, with the count of each word in them. */
function filesHolding(root: string): string[] {
    const held: string[] = [];
    const walk = (dir: string) => {
        for (const name of readdirSync(dir)) {
            const path = join(dir, name);
            const stat = statSync(path);
            if (stat.isDirectory()) walk(path);
            else if (stat.isFile() && stat.size < 512 * 1024 * 1024) {
                const text = readFileSync(path).toString("latin1");
                const counts = WORDS.map((word) => `${word}=${text.split(word).length - 1}`);
                if (counts.some((entry) => !entry.endsWith("=0"))) held.push(`${path.slice(root.length + 1)}: ${counts.join(" ")}`);
            }
        }
    };
    walk(root);
    return held.sort();
}

describe.skipIf(!PAYLOAD_DIR)("outside seat h588: an archive under an open Pi session", () => {
    it(
        "walks two memories through a second session, an archive, a restore and a third session",
        async () => {
            const payload = PAYLOAD_DIR as string;
            const env = createPiIsolatedEnv();
            git(env.workdir, ["init", "-q"]);
            const hostData = join(env.baseDir, "hostdata");
            mkdirSync(hostData, { mode: 0o700 });
            const host = PayloadHost.start(hostData, payload);
            const launcher = join(payload, "payload", "bin", "eidnara-host");
            const hostEnv = { PATH: process.env.PATH ?? "/usr/bin:/bin", XDG_DATA_HOME: hostData };
            const operator = (act: string) => {
                const started = performance.now();
                const args = ["workspace", act, "--workspace", "any", "--directory", env.workdir, "--operator", "h588"];
                const ran = spawnSync(launcher, args, { encoding: "utf8", env: hostEnv });
                const ended = performance.now();
                return { act, ms: +(ended - started).toFixed(1), status: ran.status, stdout: ran.stdout.trim(), stderr: ran.stderr.trim().slice(0, 160), ended };
            };
            const eidnaraConfig = { host: { connection_file: host.connectionFile } };
            const notes: string[] = [];
            const files = (step: string) => notes.push(`FILES ${step}: ${JSON.stringify(filesHolding(hostData))}`);
            const ask = async (pi: PiTestHarness, step: string, prompt: string, answer: string, since: number) => {
                pi.mock.reset();
                pi.mock.setDefault({ text: answer, usage: USAGE });
                const sent = performance.now();
                const turn = await pi.sendPrompt(prompt);
                pi.mock.requests().forEach((request, index) => {
                    const places = placesOf(request.body as Record<string, unknown>);
                    notes.push(`SEEN ${JSON.stringify({ step, request: index, sent_ms_behind: +(sent - since).toFixed(1), places })}`);
                });
                notes.push(`TURN ${step}: exit=${turn.exitCode} requests=${pi.mock.requests().length}`);
            };
            const search = async (pi: PiTestHarness, step: string, query: string, sources: string[] | null = ["memory"]) => {
                const input = sources === null ? { query } : { query, sources };
                const result = await runScriptedPiToolCall(pi, "eidnara_search", input);
                notes.push(`SEARCH ${step} (${query}, sources ${JSON.stringify(sources ?? "none named")}): ${JSON.stringify(result.slice(0, 700))}`);
            };
            try {
                // Session 1 writes one memory with the plugin's own tool; the other is seeded as the user's statement.
                const first = await PiTestHarness.create({ env, eidnaraConfig });
                const created = await runScriptedPiToolCall(first, "eidnara_memory", { action: "create", content: TOOL_MEMORY, category: "PROJECT_RULES" });
                notes.push(`CREATED: ${created.slice(0, 200)}`);
                await first.dispose();
                writeFileSync(join(hostData, "eidnara", "portable-seeding.marker"), "");
                const memory = { category: "PROJECT_RULES", summary: RULE, rationale: "", source_kind: SOURCE_KIND, lineage: LINEAGE };
                const statement = { workspace: "any", directory: env.workdir, existing_project: true, write: { put: { name: "rule", memory } } };
                const seeded = host.seed(statement);
                notes.push(`SEEDED (${SOURCE_KIND}, ${LINEAGE}): exit=${seeded.status} ${seeded.stdout.trim()} ${seeded.stderr.trim().slice(0, 300)}`);
                files("behind session 1 and the seeding");

                // Session 2 is shown the memories: in its first request, and by its own search; its model restates both.
                const second = await PiTestHarness.create({ env, eidnaraConfig });
                const opened = performance.now();
                await ask(second, "2a first request of session 2", "What are the rules here?", `They are: ${TOOL_MEMORY} ${RULE}`, opened);
                await search(second, "2b before the archive", TOOL_WORD);
                await search(second, "2b before the archive", RULE_WORD);
                await ask(second, "2c last request before the archive", "Thanks.", "Welcome.", opened);
                files("behind four turns of session 2");
                const archived = operator("archive");
                notes.push(`OPERATOR: ${JSON.stringify(archived)}`);
                await ask(second, "2d first request behind the archive", "What comes next?", "Nothing.", archived.ended);
                await search(second, "2e behind the archive", TOOL_WORD);
                await search(second, "2e behind the archive", RULE_WORD);
                await search(second, "2e behind the archive", TOOL_WORD, null);
                await search(second, "2e behind the archive", TOOL_WORD, ["session"]);
                await ask(second, "2f a later request behind the archive", "And then?", "Nothing.", archived.ended);
                files("behind the archive and four turns");

                // A session that starts under the archive.
                const third = await PiTestHarness.create({ env, eidnaraConfig });
                await ask(third, "3a first request of a session that starts under the archive", "What are the rules here?", "I do not know.", archived.ended);
                await search(third, "3b under the archive", RULE_WORD);
                await third.dispose();

                const restored = operator("restore");
                notes.push(`OPERATOR: ${JSON.stringify(restored)}`);
                await ask(second, "2g first request behind the restore", "And now?", "Nothing.", restored.ended);
                await second.dispose();
                files("at the end");
                const log = host.hostLog().split("\n").filter((line) => !line.includes("eidnara-pass-timing"));
                notes.push(`HOST LOG (without the pass timings): ${log.slice(-14).join(" | ")}`);
            } finally {
                console.log("H588-WALK-BEGIN");
                for (const note of notes) console.log(note);
                console.log("H588-WALK-END");
                await host.stop().catch((error) => console.log(`host stop: ${error}`));
            }
            expect(notes.length).toBeGreaterThan(0);
        },
        900_000,
    );
});
