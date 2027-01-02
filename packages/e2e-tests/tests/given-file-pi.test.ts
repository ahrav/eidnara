/**
 * A file that a person gives with her message to the real Pi, at a terminal or beside piped input, while
 * `retention.transient_tools` names `read`. Each file holds a made-up line where an earlier build lost the file's end:
 * behind a line `</file>` of its own, behind 80 KiB, or anywhere beside piped input. Behind a fold no file below Eidnara's
 * data directory, and no request of the summarizer, holds that line, and what was typed stands in both and goes to
 * memory alone. What she types in the form that Pi gives a file goes as one, and Pi tells her. With an empty list they do
 * hold it, which shows that the search sees it.
 */

import { afterEach, describe, expect, it } from "bun:test";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { filesWith } from "../src/files-with";
import { MockProvider } from "../src/mock-provider/server";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import {
    childEnv,
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_CLI,
    writeConfigs,
} from "../src/pi-runner/spawn";
import { captureJobs } from "../src/rust-runner/capture-jobs";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";

const pi = detectPiPrereqs();
const prereqs = pi.ok ? detectRustModePrereqs() : pi;
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";

const PLANTED = "amber lantern folds seven quiet maps";
const OTHER = "copper kettle hums beside the north stair";
const TYPED = "Always indent the ledger with tabs.";
/** What she types in the form that Pi gives a file is read as one, and she is told. No file has this text. */
const FORM = "Keep each heron report short.";
const IN_FORM = `<file name="/no/heron.md">\n${FORM}\n</file>\nGo on.`;
const ANSWER = "The mock has answered.";

/** Gives each message that the summarizer is shown back as a row of its own. */
const SUMMARIZER = `#!${process.execPath}
const { prompt } = JSON.parse(await Bun.stdin.text());
const body = prompt.split("<new_messages>")[1]?.split("</new_messages>")[0] ?? "";
let [rows, next] = ["", 0];
for (const [, start, end, text] of body.matchAll(/^\\[(\\d+)(?:-(\\d+))?\\] (.*)$/gm)) {
    next = Number(end ?? start) + 1;
    const told = text.replace(/[<>&"]/g, " ");
    rows += '<history_segment start="' + start + '" end="' + (end ?? start) + '" title="said" episode_type="feature" importance="50"><p1>' + told + "</p1><p2>" + told + "</p2><p3>" + told + "</p3><p4 /></history_segment>";
}
process.stdout.write("<output><history_segments>" + rows + "</history_segments><meta><unprocessed_from>" + next + "</unprocessed_from></meta></output>");
`;

async function until(what: string, is: () => boolean, detail = () => "", timeoutMs = 90_000) {
    for (const end = Date.now() + timeoutMs; !is(); await Bun.sleep(50))
        if (Date.now() > end) throw new Error(`${what} did not come\n${detail()}`);
}

describe.skipIf(!prereqs.ok)("a file given with a message in Pi", () => {
    const cleanups: (() => unknown)[] = [];
    afterEach(async () => {
        for (const cleanup of cleanups.splice(0).reverse()) await cleanup();
    });

    /** Pi with Eidnara's plugin and daemon, and a directory that holds `files`. */
    async function start(listed: string[], files: Record<string, string>) {
        const root = noteFixtureRoot(
            realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-given-"))),
        );
        cleanups.push(() => removeFixtureRoot(root));
        const dataDir = join(root, "data");
        mkdirSync(dataDir);
        const [summarizer, dump] = [join(root, "summarizer"), join(root, "summaries.jsonl")];
        writeFileSync(summarizer, SUMMARIZER, { mode: 0o700 });
        const retention = { transient_tools: listed };
        const history_summarizer = { model: "anthropic/claude-haiku-4-5" };
        const stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
            daemonEnv: {
                EIDNARA_FIXTURE_SUMMARIZER_COMMAND: summarizer,
                EIDNARA_FIXTURE_SUMMARIZER_DUMP: dump,
            },
            daemonConfig: {
                history_summarizer: {
                    ...history_summarizer,
                    module_model: "fixture/deterministic",
                },
                memory: { auto_capture: true },
                source_capture: { enabled: true },
                retention,
            },
        });
        cleanups.push(() => stack.stop());
        const env = createPiIsolatedEnv();
        cleanups.push(() => rmSync(env.baseDir, { recursive: true, force: true }));
        await awaitStore(stack, env.workdir);
        for (const [name, text] of Object.entries(files))
            writeFileSync(join(env.workdir, name), text);
        const mock = new MockProvider();
        const { baseURL } = await mock.start();
        cleanups.push(() => mock.stop());
        const usage = { input_tokens: 100, output_tokens: 10, cache_creation_input_tokens: 100 };
        mock.setDefault({ text: ANSWER, usage });
        const host = { connection_file: stack.connectionFile };
        writeConfigs(env, {
            mockProviderURL: baseURL,
            eidnaraConfig: {
                host,
                history_summarizer,
                retention,
                memory: {
                    enabled: true,
                    auto_capture: true,
                    auto_search: { enabled: false },
                    git_commit_indexing: { enabled: false },
                },
            },
        });
        const session = join(env.baseDir, "session.jsonl");
        const flags = [
            "--no-extensions",
            "--extension",
            env.pluginDir,
            "--no-skills",
            "--no-themes",
        ];
        const command = ["node", PI_CLI as string, ...flags, "--session", session];

        /** `pi -p` with `args`, which ends by itself; `input` is piped into it. */
        async function print(args: string[], input: string) {
            const child = Bun.spawn([...command, "-p", ...args], {
                cwd: env.workdir,
                env: childEnv(env),
                stdin: new TextEncoder().encode(input),
                stdout: "pipe",
                stderr: "pipe",
            });
            const said = [new Response(child.stdout).text(), new Response(child.stderr).text()];
            const [stdout, stderr] = (await Promise.all(said)) as [string, string];
            expect(stdout, stderr).toContain(ANSWER);
            return stderr;
        }

        /** Pi at a terminal with `args`. Types each of `lines` once the one ahead is answered, and folds. */
        async function terminal(args: string[], lines: string[]) {
            let screen = "";
            const child = Bun.spawn([...command, ...args], {
                cwd: env.workdir,
                env: { ...childEnv(env), TERM: "xterm-256color" },
                terminal: {
                    cols: 200,
                    rows: 60,
                    data: (_, bytes) => void (screen += Buffer.from(bytes)),
                },
            });
            cleanups.push(() => child.kill());
            const detail = () => Bun.stripANSI(screen).slice(-3_000);
            const type = async (text: string) => {
                // A terminal marks what is pasted, so that a line break in it sends nothing.
                child.terminal?.write(`\x1b[200~${text}\x1b[201~`);
                await Bun.sleep(300);
                child.terminal?.write("\r");
            };
            // Pi writes an answer into its session file once it has read it whole.
            const answers = () =>
                existsSync(session)
                    ? readFileSync(session, "utf8").split('"role":"assistant"').length - 1
                    : 0;
            const before = answers();
            if (args.length === 0)
                await until("the prompt", () => screen.includes("claude"), detail);
            let turns = before + (args.length > 0 ? 1 : 0);
            const answered = () =>
                until("an answer", () => answers() >= turns, detail).then(() => Bun.sleep(1_500));
            await answered();
            for (const line of lines) {
                turns += 1;
                await type(line);
                await answered();
            }
            await type("/eidnara-wrapup 1");
            await until(
                "a fold",
                () => existsSync(dump) && Bun.stripANSI(screen).includes("round"),
                detail,
            );
            await type("/quit");
            const timer = setTimeout(() => child.kill(), 30_000);
            await child.exited;
            clearTimeout(timer);
            return Bun.stripANSI(screen);
        }

        const settle = () => stack.settledSourceCapture();
        const holding = (text: string) =>
            filesWith(managedSubtreePath(dataDir), text).map((path) => path.slice(dataDir.length));
        const summaries = () => readFileSync(dump, "utf8");
        /** What memory was offered as the person's. */
        const offered = () =>
            captureJobs(dataDir)
                .filter(({ role }) => role === "user")
                .map(({ text }) => text);
        return { mock, print, terminal, settle, holding, summaries, offered };
    }

    const long = Array.from(
        { length: 2_200 },
        (_, at) => `made line ${at + 1} of a long and quiet file`,
    );
    for (const [road, files, piped] of [
        [
            "a closing line within it",
            { "notes.md": `first\n</file>\n${PLANTED}\n`, "more.md": `${OTHER}\n` },
            "",
        ],
        [
            "piped input beside it",
            { "notes.md": `${PLANTED}\n`, "more.md": `${OTHER}\n` },
            "The build log is empty.",
        ],
        [
            "a length above 80 KiB",
            { "notes.md": [...long, PLANTED, OTHER].join("\n"), "more.md": "" },
            "",
        ],
    ] as const) {
        for (const listed of [["read"], []])
            it(`leaves no line with ${road} where the list is ${JSON.stringify(listed)}`, async () => {
                const h = await start(listed, files);
                const given = ["@notes.md", "@more.md", TYPED];
                if (piped) await h.print(given, piped);
                const screen = await h.terminal(piped ? [] : given, [IN_FORM, "And on."]);
                await h.settle();
                // The model is sent the file as ever.
                expect(JSON.stringify(h.mock.requests()[0]?.body)).toContain(PLANTED);
                const isKept = listed.length === 0;
                for (const text of [PLANTED, OTHER, FORM]) {
                    expect(h.holding(text).length > 0, `${text}: ${h.holding(text)}`).toBe(isKept);
                    expect(h.summaries().includes(text), text).toBe(isKept);
                }
                expect(h.summaries()).toContain(TYPED);
                expect(h.holding(TYPED)).not.toEqual([]);
                // Of the files the command knows the end, and of the form that she typed nobody does.
                expect(screen.split("Eidnara cannot tell where a file").length - 1 > 0).toBe(
                    !isKept,
                );
                // Nothing of a run with no terminal counts as typed. Else her words are offered as those of any message, and
                // with an empty list the file ahead of them too, in as many parts as it takes.
                const said = [isKept ? IN_FORM : "Go on.", "And on."];
                if (isKept && !piped) expect(h.offered().slice(-2)).toEqual(said);
                else expect(h.offered()).toEqual([...(piped ? [] : [TYPED]), ...said]);
            }, 300_000);
    }
});

describe.skipIf(prereqs.ok || !PI_REQUIRED)("prerequisites of a given file in Pi", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(prereqs.skipReason ?? "present").toBe("present");
    });
});
