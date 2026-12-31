/**
 * Outside seat h416 (use, ergonomics; O5.3): real OpenCode sessions (OpenCode as `opencode serve`, the repository's
 * plugin, the fixture daemon, the mock provider) with a known outcome for each pass, and then the report for a
 * public issue, `eidnara doctor --issue --harness opencode`, at a pseudo terminal over the same directories.
 * The question "Post it?" is answered with Enter, which posts nothing; the `gh` on the path is a stand-in.
 *
 * `H416_SCRATCH=<dir> TMPDIR=<dir>/t bun outside-h416/walk-oc.ts`. It asserts nothing about the product and is no
 * part of a tree that lands.
 */
import { chmodSync, copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createIsolatedEnv, openCodeChildEnv } from "../src/opencode-runner/spawn";
import { REPO_ROOT } from "../src/pi-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { runAtTerminal, type TtyStep } from "./tty";

type Json = Record<string, unknown>;
const SCRATCH = process.env.H416_SCRATCH ?? "";
if (!SCRATCH) throw new Error("H416_SCRATCH names the seat's scratch directory");
const NAME = process.env.H416_NAME ?? "oc";
const OUT = join(process.env.H416_OUT ?? join(SCRATCH, "out"), NAME);
const SESSIONS = (process.env.H416_SESSIONS ?? "plain,paused").split(",").filter(Boolean);
const TURNS = Number(process.env.H416_TURNS ?? 12);
const FILL = "The build reads its settings from a file and writes down what it found there. ".repeat(30);
const CLI = join(REPO_ROOT, "packages/cli/dist/index.js");

rmSync(OUT, { recursive: true, force: true });
mkdirSync(OUT, { recursive: true });
mkdirSync(tmpdir(), { recursive: true });
const uid = process.getuid?.() ?? 0;
// The plugin of an OpenCode that this rig starts writes under this process's temporary directory.
let logPath = join(tmpdir(), `eidnara-${uid}`, "opencode", "eidnara.log");



const record: Json = { cell: NAME, sessions: [] as unknown[], doctors: [] as unknown[], paths: { log: logPath } };
const sessions = record.sessions as Json[];
const doctors = record.doctors as Json[];
const factLines = (session: string): string[] =>
    existsSync(logPath)
        ? readFileSync(logPath, "utf8")
              .split("\n")
              .filter((line) => line.includes(`[eidnara][${session}] fact `))
        : [];

let h: RustTestHarness | undefined;
try {
    // H416_OC_PLUGIN=1: a plugin of the person's own in OpenCode's configuration directory. Its hook takes each message that
    // holds a history block out of the request, and writes down what it met.
    const own = process.env.H416_OC_PLUGIN === "1" ? createIsolatedEnv() : undefined;
    const met = join(OUT, "second-plugin.jsonl");
    if (own) {
        mkdirSync(join(own.configDir, "plugin"), { recursive: true });
        writeFileSync(
            join(own.configDir, "plugin", "second.js"),
            `import { appendFileSync } from "node:fs";\nexport const Second = async () => ({\n    "experimental.chat.messages.transform": async (_input, output) => {\n        const holds = (message) => JSON.stringify(message).includes("<session-history>");\n        const before = output.messages.length;\n        const with_block = output.messages.filter(holds).length;\n        for (let at = output.messages.length - 1; at >= 0; at -= 1) if (holds(output.messages[at])) output.messages.splice(at, 1);\n        appendFileSync(${JSON.stringify(met)}, JSON.stringify({ before, with_block, after: output.messages.length }) + "\\n");\n    },\n});\n`,
        );
    }
    h = await RustTestHarness.create({
        ...(own ? { env: own } : {}),
        modelContextLimit: 70_000,
        mockDefault: { text: `Done. ${FILL}`, usage: { input_tokens: 60_200, output_tokens: 20 } },
    });
    const harness = h;
    // The repository's runner names the log by EIDNARA_LOG_PATH; the doctor is given the same name.
    logPath = harness.logPath;
    (record.paths as Json).log = logPath;
    const host = harness.host as unknown as { pauseHost: () => Promise<void>; resumeHost: () => Promise<void>; hostLog: () => string };
    const bin = join(harness.env.workdir, "..", "bin-h416");
    mkdirSync(bin, { recursive: true });
    const ghCalls = join(OUT, "gh-calls.txt");
    writeFileSync(join(bin, "gh"), `#!/bin/sh\necho "gh $*" >> "${ghCalls}"\nexit 1\n`);
    chmodSync(join(bin, "gh"), 0o755);

    for (const name of SESSIONS) {
        const from = harness.mock.requests().length;
        const marks: Json[] = [];
        const mark = (what: string) => marks.push({ what, at: new Date().toISOString(), requests: harness.mock.requests().length - from });
        const session = await harness.createSession();
        console.log(`${name}: session ${session}`);
        const steps: Json[] = [];
        const say = async (text: string, timeoutMs = 180_000): Promise<void> => {
            const before = harness.mock.requests().length;
            const at = Date.now();
            let failure: string | undefined;
            try {
                await harness.sendPrompt(session, text, { timeoutMs });
            } catch (error) {
                failure = (error as Error).message.slice(0, 200);
            }
            steps.push({ typed: text.slice(0, 60), ms: Date.now() - at, requests: harness.mock.requests().length - before, ...(failure ? { failure } : {}) });
        };
        const turns = async (first: number, last: number) => {
            for (let k = first; k <= last; k += 1) await say(`Step ${k} of the build. ${FILL}`);
        };
        await say("RULE Always run the linter before a commit.");
        if (name === "plain") {
            await turns(1, TURNS);
        } else if (name === "paused") {
            await turns(1, TURNS - 4);
            await host.pauseHost();
            mark("daemon held");
            await say(`Step ${TURNS - 3} of the build. ${FILL}`, 240_000);
            mark("turn over");
            await host.resumeHost();
            mark("daemon let go");
            await Bun.sleep(5_000);
            await turns(TURNS - 2, TURNS);
        }
        await Bun.sleep(1_500);
        const requests = harness.mock
            .requests()
            .slice(from)
            .map((request, at) => {
                const text = JSON.stringify(request.body ?? {});
                const messages = ((request.body as Json | undefined)?.messages as unknown[] | undefined) ?? [];
                return { n: at + 1, messages: messages.length, bytes: text.length, has_session_history: JSON.stringify(messages).includes("<session-history>"), history_in_system: JSON.stringify((request.body as Json | undefined)?.system ?? "").includes("<session-history>"), first_roles: messages.slice(0, 3).map((message) => String((message as Json).role)).join(","), steps_held: (text.match(/Step \d+ of the build/g) ?? []).length };
            });
        const daemonLog = host.hostLog();
        sessions.push({
            name,
            session,
            steps,
            marks,
            requests,
            facts: factLines(session),
            daemon_passes: daemonLog.split("\n").filter((line) => line.includes("eidnara-pass-timing") && line.includes(`session=${session}`)).length,
        });
    }

    if (existsSync(logPath)) copyFileSync(logPath, join(OUT, "plugin.eidnara.log"));
    const title = "The agent lost the plan after a fold";
    const description = "Behind step twelve the agent no longer knew the first steps. I expected the summary to hold them.";
    const environment = { ...openCodeChildEnv(harness.env, { fixtureKey: true, extraEnv: { EIDNARA_LOG_PATH: logPath } }), PATH: `${bin}:${process.env.PATH ?? ""}` };
    const doctor = async (name: string, downs: number, told = description): Promise<void> => {
        const before = new Set(readdirSync(tmpdir()).filter((entry) => entry.startsWith("eidnara-issue-")));
        const steps: TtyStep[] = [
            { after: "Issue title", send: `${title}<ENTER>` },
            { after: "Issue description", send: `${told}<ENTER>` },
            ...(sessions.length > 1 ? [{ after: "Which session", send: `${"<DOWN>".repeat(downs)}<ENTER>` }] : []),
            { after: "Post it?", send: "<ENTER>" },
        ];
        const run = await runAtTerminal(["node", CLI, "doctor", "--issue", "--harness", "opencode"], steps, { env: environment, cwd: harness.env.workdir, timeoutMs: 180_000 });
        writeFileSync(join(OUT, `doctor-${name}.screen.txt`), `${run.screen}\n--- exit ${String(run.exit)}\n${run.stepsDone < steps.length ? `--- only ${run.stepsDone} of ${steps.length} steps were typed\n` : ""}`);
        const written = readdirSync(tmpdir()).filter((entry) => entry.startsWith("eidnara-issue-") && !before.has(entry));
        for (const entry of written) {
            copyFileSync(join(tmpdir(), entry), join(OUT, `doctor-${name}.${entry}`));
            rmSync(join(tmpdir(), entry), { force: true });
        }
        doctors.push({ name, exit: run.exit, reports: written });
        console.log(`doctor ${name}: exit ${String(run.exit)}, reports ${JSON.stringify(written)}`);
    };
    await doctor("one", 0);
    for (let at = 1; at < sessions.length; at += 1) await doctor(`session-${at + 1}`, at);
    await doctor("all", sessions.length);
    // A description of four lines, pasted with line feeds, as in the Pi cell of the same name.
    if (process.env.H416_PASTE === "1") await doctor("paste", 0, "The agent lost the plan.\nIt happened behind step twelve.\nyes\nI expected the summary to hold the first steps.");
} catch (error) {
    record.failure = { message: (error as Error).message.slice(0, 2000), stack: (error as Error).stack?.slice(0, 1500) };
    console.error(`${NAME} failed: ${(error as Error).message.slice(0, 600)}`);
} finally {
    writeFileSync(join(OUT, "record.json"), `${JSON.stringify(record, null, 1)}\n`);
    await h?.dispose().catch((error) => console.error(`dispose: ${(error as Error).message.slice(0, 300)}`));
}
for (const session of sessions) {
    console.log(`== ${String(session.name)} ${String(session.session)} requests=${(session.requests as Json[]).length} facts=${(session.facts as string[]).length}`);
    for (const fact of session.facts as string[]) console.log(`   ${fact.replace(/\[eidnara\]\[[^\]]+\] /, "")}`);
    console.log(`   requests: ${(session.requests as Json[]).map((request) => `${request.messages}m/${request.has_session_history ? "H" : "-"}`).join(" ")}`);
}
process.exit(0);
