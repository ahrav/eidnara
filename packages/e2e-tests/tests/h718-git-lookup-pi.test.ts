/**
 * Outside seat h718 (attack, faults): the memory tool of a real Pi session, started in a folder below a checkout whose
 * own file turns memory off, while the lookup of the checkout's `.git` fails. It stands on the seat's own branch and
 * belongs to no pull request.
 *
 * The checkout's `.git` is a link into a directory of another place. While that directory may be searched the lookup
 * works; while its search permission is taken away it answers `EACCES`, for the plugin's search of the project's root
 * and for the daemon's search of the checkout above the project alike. No tracer is used. The memory tool's call is
 * the scripted model's.
 *
 * At the default branch the session that is started while the lookup fails takes the folder itself for the project
 * and stores the memory, though `<checkout>/.eidnara/eidnara.jsonc` says `{ "memory": { "enabled": false } }`; the
 * prints say what each session's call answered and what the kernel store holds.
 */

import { Database } from "bun:sqlite";
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import {
    chmodSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    realpathSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";
import { DEFAULT_SCRIPTED_TOOL_USAGE, publishedToolName } from "../src/scripted-tool-call";

const active = detectPiPrereqs().ok && detectRustModePrereqs().ok && process.getuid?.() !== 0;

/** A made-up word that no other text of the store holds. */
const WORD = "vellumquay";
const RULE = {
    action: "create",
    category: "PROJECT_RULES",
    content: `Rotate the ${WORD} token of the staging account on mondays.`,
    reason: "the user asked the agent to remember it",
};

describe.skipIf(!active)(
    "the memory tool of Pi below a checkout whose .git cannot be looked up",
    () => {
        let stack: HermeticHostStack;
        let hostRoot: string;
        let volume: string;
        let folder: string;
        const bases: string[] = [];

        /** `scope|live` of each row of the kernel store's decisions whose text holds the word. */
        function rows(): string[] {
            const store = new Database(
                join(hostRoot, "data/eidnara/context/kernel/kernel.sqlite"),
                {
                    readonly: true,
                },
            );
            try {
                const found = store
                    .query(
                        "select scope_id as scope, invalidated_commit_seq is null as live from decisions where cast(decision_payload as text) like ?",
                    )
                    .all(`%${WORD}%`) as { scope: string; live: number }[];
                return found.map((row) => `${row.scope}|${row.live}`);
            } finally {
                store.close();
            }
        }

        /** One Pi session of its own in the folder, and one turn in which the scripted model calls `eidnara_memory` once. */
        async function sessionCalls(label: string): Promise<string> {
            const own = createPiIsolatedEnv();
            noteFixtureRoot(own.baseDir);
            bases.push(own.baseDir);
            const pi = await PiTestHarness.create({
                env: { ...own, workdir: folder },
                eidnaraConfig: { host: { connection_file: stack.connectionFile } },
            });
            try {
                let published = false;
                pi.mock.reset();
                pi.mock.addMatcher((body) => {
                    if (published) return null;
                    const name = publishedToolName(body, "eidnara_memory");
                    if (!name) return null;
                    published = true;
                    return {
                        content: [
                            { type: "tool_use", id: `toolu_h718_${label}`, name, input: RULE },
                        ],
                        stop_reason: "tool_use" as const,
                        usage: DEFAULT_SCRIPTED_TOOL_USAGE,
                    };
                });
                pi.mock.setDefault({
                    text: "scripted follow-up",
                    usage: DEFAULT_SCRIPTED_TOOL_USAGE,
                });
                const run = await pi.sendPrompt("Remember that.", { timeoutMs: 120_000 });
                const ends = (run.events as Record<string, unknown>[]).filter(
                    (event) => event.type === "tool_execution_end",
                );
                const answer = ends
                    .map((event) => {
                        const result = event.result as
                            | { content?: { text?: string }[] }
                            | undefined;
                        return result?.content?.map((part) => part.text ?? "").join("") ?? "";
                    })
                    .join("\n");
                return published ? answer : "the session was given no eidnara_memory tool";
            } finally {
                await pi.dispose();
            }
        }

        beforeAll(async () => {
            hostRoot = noteFixtureRoot(
                realpathSync(mkdtempSync(join(tmpdir(), "h718-git-lookup-"))),
            );
            const dataDir = join(hostRoot, "data");
            mkdirSync(dataDir, { recursive: true });
            volume = join(hostRoot, "volume");
            const checkout = join(hostRoot, "checkout");
            folder = join(checkout, "pkg/app");
            mkdirSync(join(volume, "gitdir"), { recursive: true });
            mkdirSync(folder, { recursive: true });
            mkdirSync(join(checkout, ".eidnara"), { recursive: true });
            symlinkSync(join(volume, "gitdir"), join(checkout, ".git"));
            writeFileSync(
                join(checkout, ".eidnara/eidnara.jsonc"),
                '{ "memory": { "enabled": false } }\n',
            );
            stack = await HermeticHostStack.start({
                dataDir,
                fixtureBin: await buildDirectHostFixture(),
                startTimeoutMs: 120_000,
                daemonConfig: { memory: { auto_capture: false } },
            });
            await awaitStore(stack, hostRoot);
        }, 600_000);

        afterAll(async () => {
            if (volume) chmodSync(volume, 0o755);
            await stack?.stop();
            for (const base of bases) removeFixtureRoot(base);
            if (hostRoot) removeFixtureRoot(hostRoot);
        });

        it("stores nothing while the checkout's own file turns memory off", async () => {
            const open = await sessionCalls("open");
            console.log(`H718 Pi, the lookup works: ${open}`);
            console.log(
                `H718 rows of the kernel store that hold the word (scope|live): ${JSON.stringify(rows())}`,
            );

            chmodSync(volume, 0o000);
            let closed: string;
            try {
                closed = await sessionCalls("closed");
            } finally {
                chmodSync(volume, 0o755);
            }
            console.log(`H718 Pi, the lookup of <checkout>/.git fails (EACCES): ${closed}`);
            console.log(
                `H718 rows of the kernel store that hold the word (scope|live): ${JSON.stringify(rows())}`,
            );

            const again = await sessionCalls("open-again");
            console.log(`H718 Pi, the lookup works again: ${again}`);
            console.log(
                `H718 rows of the kernel store that hold the word (scope|live): ${JSON.stringify(rows())}`,
            );

            expect(rows(), "a memory stands though the checkout's file turns memory off").toEqual(
                [],
            );
        }, 600_000);
    },
);

/** A made-up word of the typed rule. */
const TYPED_WORD = "tidewrackle";
const TYPED_RULE = `Always deploy the ${TYPED_WORD} service from the harbor branch.`;

describe.skipIf(!active)(
    "a rule typed in Pi below a checkout whose .git cannot be looked up",
    () => {
        let stack: HermeticHostStack;
        let hostRoot: string;
        let volume: string;
        let folder: string;
        const bases: string[] = [];

        /** How many messages that wait to be read for memory hold the typed word, over every store file of the data root. */
        function waiting(): number {
            let count = 0;
            const dataDir = join(hostRoot, "data");
            for (const name of readdirSync(dataDir, { recursive: true, encoding: "utf8" })) {
                if (!/\.(db|sqlite|sqlite3)$/.test(name)) continue;
                const db = new Database(join(dataDir, name), { readonly: true });
                try {
                    const table = db
                        .query(
                            "SELECT name FROM sqlite_master WHERE type='table' AND name='memory_capture_jobs'",
                        )
                        .get();
                    if (!table) continue;
                    const row = db
                        .query("SELECT count(*) AS n FROM memory_capture_jobs WHERE text LIKE ?")
                        .get(`%${TYPED_WORD}%`) as { n: number };
                    count += row.n;
                } finally {
                    db.close();
                }
            }
            return count;
        }

        /** One Pi session of its own in the folder types the rule; the most waiting messages with the word seen during the turn and a little behind it. */
        async function sessionTypes(): Promise<number> {
            const own = createPiIsolatedEnv();
            noteFixtureRoot(own.baseDir);
            bases.push(own.baseDir);
            const pi = await PiTestHarness.create({
                env: { ...own, workdir: folder },
                eidnaraConfig: {
                    host: { connection_file: stack.connectionFile },
                    memory: { enabled: true, auto_capture: true, auto_search: { enabled: false } },
                },
                mockDefault: {
                    text: "Noted.",
                    delayMs: 3_000,
                    usage: {
                        input_tokens: 100,
                        output_tokens: 10,
                        cache_creation_input_tokens: 100,
                    },
                },
            });
            try {
                let most = 0;
                let over = false;
                const watch = (async () => {
                    while (!over) {
                        most = Math.max(most, waiting());
                        await new Promise((done) => setTimeout(done, 100));
                    }
                })();
                await pi.sendPrompt(TYPED_RULE, { timeoutMs: 120_000 });
                await new Promise((done) => setTimeout(done, 1_500));
                over = true;
                await watch;
                return Math.max(most, waiting());
            } finally {
                await pi.dispose();
            }
        }

        beforeAll(async () => {
            hostRoot = noteFixtureRoot(
                realpathSync(mkdtempSync(join(tmpdir(), "h718-git-lookup-typed-"))),
            );
            const dataDir = join(hostRoot, "data");
            mkdirSync(dataDir, { recursive: true });
            volume = join(hostRoot, "volume");
            const checkout = join(hostRoot, "checkout");
            folder = join(checkout, "pkg/app");
            mkdirSync(join(volume, "gitdir"), { recursive: true });
            mkdirSync(folder, { recursive: true });
            mkdirSync(join(checkout, ".eidnara"), { recursive: true });
            symlinkSync(join(volume, "gitdir"), join(checkout, ".git"));
            writeFileSync(
                join(checkout, ".eidnara/eidnara.jsonc"),
                '{ "memory": { "enabled": false } }\n',
            );
            stack = await HermeticHostStack.start({
                dataDir,
                fixtureBin: await buildDirectHostFixture(),
                startTimeoutMs: 120_000,
                daemonConfig: { memory: { auto_capture: true } },
            });
            await awaitStore(stack, hostRoot);
        }, 600_000);

        afterAll(async () => {
            if (volume) chmodSync(volume, 0o755);
            await stack?.stop();
            for (const base of bases) removeFixtureRoot(base);
            if (hostRoot) removeFixtureRoot(hostRoot);
        });

        it("takes no typed message in for memory while the checkout's own file turns memory off", async () => {
            const open = await sessionTypes();
            console.log(`H718 Pi typed, the lookup works: ${open} waiting messages hold the word`);

            chmodSync(volume, 0o000);
            let closed: number;
            try {
                closed = await sessionTypes();
            } finally {
                chmodSync(volume, 0o755);
            }
            console.log(
                `H718 Pi typed, the lookup of <checkout>/.git fails (EACCES): ${closed} waiting messages hold the word`,
            );

            expect(open, "the control: memory is off by the checkout's file").toBe(0);
            expect(
                closed,
                "a typed message waits to be read for memory though the checkout's file turns memory off",
            ).toBe(0);
        }, 600_000);
    },
);

/** A made-up word of the create that is said again. */
const AGAIN_WORD = "marlinspoke";
const AGAIN_RULE = {
    action: "create",
    category: "PROJECT_RULES",
    content: `Tag every ${AGAIN_WORD} release from the harbor branch.`,
    reason: "the user asked the agent to remember it",
};

describe.skipIf(!active)(
    "a create said again in one Pi session while the lookup of the checkout's .git fails",
    () => {
        let stack: HermeticHostStack;
        let hostRoot: string;
        let volume: string;
        let pi: PiTestHarness;
        let piBase: string;

        /** `scope|live` of each row of the kernel store's decisions whose text holds the word. */
        function rows(): string[] {
            const store = new Database(
                join(hostRoot, "data/eidnara/context/kernel/kernel.sqlite"),
                { readonly: true },
            );
            try {
                const found = store
                    .query(
                        "select scope_id as scope, invalidated_commit_seq is null as live from decisions where cast(decision_payload as text) like ?",
                    )
                    .all(`%${AGAIN_WORD}%`) as { scope: string; live: number }[];
                return found.map((row) => `${row.scope.slice(0, 16)}|${row.live}`);
            } finally {
                store.close();
            }
        }

        /** One turn of the session in which the scripted model calls `eidnara_memory` once under `callId`. */
        async function calls(callId: string): Promise<string> {
            let published = false;
            pi.mock.reset();
            pi.mock.addMatcher((body) => {
                if (published) return null;
                const name = publishedToolName(body, "eidnara_memory");
                if (!name) return null;
                published = true;
                return {
                    content: [{ type: "tool_use", id: callId, name, input: AGAIN_RULE }],
                    stop_reason: "tool_use" as const,
                    usage: DEFAULT_SCRIPTED_TOOL_USAGE,
                };
            });
            pi.mock.setDefault({ text: "scripted follow-up", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
            const run = await pi.sendPrompt("Remember that.", { timeoutMs: 120_000 });
            const ends = (run.events as Record<string, unknown>[]).filter(
                (event) => event.type === "tool_execution_end",
            );
            return ends
                .map((event) => {
                    const result = event.result as { content?: { text?: string }[] } | undefined;
                    return result?.content?.map((part) => part.text ?? "").join("") ?? "";
                })
                .join("\n")
                .slice(0, 200);
        }

        beforeAll(async () => {
            hostRoot = noteFixtureRoot(
                realpathSync(mkdtempSync(join(tmpdir(), "h718-git-lookup-again-"))),
            );
            const dataDir = join(hostRoot, "data");
            mkdirSync(dataDir, { recursive: true });
            volume = join(hostRoot, "volume");
            const checkout = join(hostRoot, "checkout");
            const folder = join(checkout, "pkg/app");
            mkdirSync(join(volume, "gitdir"), { recursive: true });
            mkdirSync(folder, { recursive: true });
            symlinkSync(join(volume, "gitdir"), join(checkout, ".git"));
            stack = await HermeticHostStack.start({
                dataDir,
                fixtureBin: await buildDirectHostFixture(),
                startTimeoutMs: 120_000,
                daemonConfig: { memory: { auto_capture: false } },
            });
            await awaitStore(stack, hostRoot);
            const own = createPiIsolatedEnv();
            noteFixtureRoot(own.baseDir);
            piBase = own.baseDir;
            pi = await PiTestHarness.create({
                env: { ...own, workdir: folder },
                eidnaraConfig: { host: { connection_file: stack.connectionFile } },
            });
        }, 600_000);

        afterAll(async () => {
            if (volume) chmodSync(volume, 0o755);
            await pi?.dispose();
            await stack?.stop();
            if (piBase) removeFixtureRoot(piBase);
            if (hostRoot) removeFixtureRoot(hostRoot);
        });

        it("stores the memory once", async () => {
            const first = await calls("toolu_h718_again_1");
            console.log(`H718 Pi again, the first call, the lookup works: ${first}`);
            chmodSync(volume, 0o000);
            let second: string;
            try {
                second = await calls("toolu_h718_again_2");
            } finally {
                chmodSync(volume, 0o755);
            }
            console.log(`H718 Pi again, the same create, the lookup fails (EACCES): ${second}`);
            const third = await calls("toolu_h718_again_3");
            console.log(`H718 Pi again, the same create, the lookup works again: ${third}`);
            console.log(
                `H718 Pi again, rows of the kernel store that hold the word (scope|live): ${JSON.stringify(rows())}`,
            );
            expect(rows().length, "one create said three times in one session").toBe(1);
        }, 600_000);
    },
);

/** Two made-up words of two rules typed in one session. */
const FIRST_TYPED = "ospreyhalyard";
const SECOND_TYPED = "curlewbinnacle";

describe.skipIf(!active)(
    "two rules typed in one Pi session, the second while the lookup of the checkout's .git fails",
    () => {
        let stack: HermeticHostStack;
        let hostRoot: string;
        let volume: string;
        let pi: PiTestHarness;
        let piBase: string;

        /** The project of each message that waits to be read for memory and holds `word`, over every store file. */
        function projectsOf(word: string): string[] {
            const found = new Set<string>();
            const dataDir = join(hostRoot, "data");
            for (const name of readdirSync(dataDir, { recursive: true, encoding: "utf8" })) {
                if (!/\.(db|sqlite|sqlite3)$/.test(name)) continue;
                const db = new Database(join(dataDir, name), { readonly: true });
                try {
                    const table = db
                        .query(
                            "SELECT name FROM sqlite_master WHERE type='table' AND name='memory_capture_jobs'",
                        )
                        .get();
                    if (!table) continue;
                    const jobs = db
                        .query("SELECT project FROM memory_capture_jobs WHERE text LIKE ?")
                        .all(`%${word}%`) as { project: string }[];
                    for (const job of jobs) found.add(job.project);
                } finally {
                    db.close();
                }
            }
            return [...found];
        }

        /** Types `text`, and gives each project under which a message with `word` waited during the turn or behind it. */
        async function types(text: string, word: string): Promise<string[]> {
            const seen = new Set<string>();
            let over = false;
            const watch = (async () => {
                while (!over) {
                    for (const project of projectsOf(word)) seen.add(project);
                    await new Promise((done) => setTimeout(done, 100));
                }
            })();
            await pi.sendPrompt(text, { timeoutMs: 120_000 });
            await new Promise((done) => setTimeout(done, 1_500));
            over = true;
            await watch;
            return [...seen];
        }

        beforeAll(async () => {
            hostRoot = noteFixtureRoot(
                realpathSync(mkdtempSync(join(tmpdir(), "h718-git-lookup-two-"))),
            );
            const dataDir = join(hostRoot, "data");
            mkdirSync(dataDir, { recursive: true });
            volume = join(hostRoot, "volume");
            const checkout = join(hostRoot, "checkout");
            const folder = join(checkout, "pkg/app");
            mkdirSync(join(volume, "gitdir"), { recursive: true });
            mkdirSync(folder, { recursive: true });
            symlinkSync(join(volume, "gitdir"), join(checkout, ".git"));
            stack = await HermeticHostStack.start({
                dataDir,
                fixtureBin: await buildDirectHostFixture(),
                startTimeoutMs: 120_000,
                daemonConfig: { memory: { auto_capture: true } },
            });
            await awaitStore(stack, hostRoot);
            const own = createPiIsolatedEnv();
            noteFixtureRoot(own.baseDir);
            piBase = own.baseDir;
            pi = await PiTestHarness.create({
                env: { ...own, workdir: folder },
                eidnaraConfig: {
                    host: { connection_file: stack.connectionFile },
                    memory: { enabled: true, auto_capture: true, auto_search: { enabled: false } },
                },
                mockDefault: {
                    text: "Noted.",
                    delayMs: 3_000,
                    usage: {
                        input_tokens: 100,
                        output_tokens: 10,
                        cache_creation_input_tokens: 100,
                    },
                },
            });
        }, 600_000);

        afterAll(async () => {
            if (volume) chmodSync(volume, 0o755);
            await pi?.dispose();
            await stack?.stop();
            if (piBase) removeFixtureRoot(piBase);
            if (hostRoot) removeFixtureRoot(hostRoot);
        });

        /** The project as the checkout's, the folder's or neither, by the SHA-256 of each path. */
        function named(project: string): string {
            const of = (path: string) => new Bun.CryptoHasher("sha256").update(path).digest("hex");
            const checkout = join(hostRoot, "checkout");
            if (project === of(checkout)) return "the checkout's project";
            if (project === of(join(checkout, "pkg/app"))) return "the folder's project";
            return project;
        }

        it("takes the second rule in at the next turn, under the checkout's project", async () => {
            const first = await types(
                `Always run the ${FIRST_TYPED} check before a release.`,
                FIRST_TYPED,
            );
            console.log(
                `H718 Pi two, the first rule, the lookup works: waits under ${JSON.stringify(first)}`,
            );
            chmodSync(volume, 0o000);
            let second: string[];
            try {
                second = await types(
                    `Never push the ${SECOND_TYPED} branch on fridays.`,
                    SECOND_TYPED,
                );
            } finally {
                chmodSync(volume, 0o755);
            }
            console.log(
                `H718 Pi two, the second rule, the lookup fails (EACCES): waits under ${JSON.stringify(second)}`,
            );
            const later = await types("Thanks, go on with the changelog.", SECOND_TYPED);
            console.log(
                `H718 Pi two, one more turn with the lookup working again: the second rule waits under ${JSON.stringify(later)}`,
            );
            console.log(
                `H718 Pi two, at the end: the first rule waits under ${JSON.stringify(projectsOf(FIRST_TYPED))}, the second under ${JSON.stringify(projectsOf(SECOND_TYPED))}`,
            );
            console.log(
                `H718 Pi two, by name: the first rule under ${JSON.stringify(projectsOf(FIRST_TYPED).map(named))}, the second under ${JSON.stringify(projectsOf(SECOND_TYPED).map(named))}`,
            );
            expect(first.map(named)).toEqual(["the checkout's project"]);
            expect(second, "while the lookup fails the second rule is not taken in").toEqual([]);
            expect(projectsOf(SECOND_TYPED).map(named)).toEqual(["the checkout's project"]);
        }, 600_000);
    },
);
