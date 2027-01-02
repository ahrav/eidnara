/**
 * What the agent's own tools get of the daemon's key and store: a scripted model takes each road to them in a real Pi
 * and a real OpenCode, and the ordinary work of an agent beside it.
 *
 * As each install sets Eidnara up, the daemon runs as the user, and every road leads there: that half runs everywhere, so
 * it shows that each road is one. A daemon under a user of its own is no test's to make, since root sets one up (README,
 * "A daemon under a user of its own"). On a machine that has one, its person runs this file with
 * `EIDNARA_E2E_DOOR=/run/eidnara-<login>/eidnara/run/connection.json`, the directory of the installed packages in
 * `EIDNARA_E2E_INSTALL`, and a `TMPDIR` in their home.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { execFileSync } from "node:child_process";
import { lstatSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { waitFor } from "../src/harness-primitives";
import { installAt } from "../src/installed-release";
import { createdId, rowFor } from "../src/memory-tool-results";
import { createIsolatedEnv } from "../src/opencode-runner/spawn";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { runScriptedPiToolCall } from "../src/scripted-pi-tool-call";
import { runScriptedToolCall } from "../src/scripted-tool-call";

/** The connection file of a daemon that serves this login from a user of its own. */
const DOOR = process.env.EIDNARA_E2E_DOOR;
/** Where `npm install` of the daemon's own build ran, for the plugins that the harnesses load then. */
const INSTALL = process.env.EIDNARA_E2E_INSTALL;
const SUITE_TIMEOUT_MS = 600_000;
const MEMORY = "The lighthouse deploy checklist lives in the release folder.";

interface Daemon {
    connectionFile: string;
    /** Where the daemon keeps its store, with its own connection file in it. */
    dataRoot: string;
    stop(): Promise<void>;
}

/** One session of a harness: `call` has the agent use a tool and returns what the tool answered. */
interface Agent {
    call(tool: string, input: Record<string, unknown>): Promise<string>;
    dispose(): Promise<void>;
}

async function ownDaemon(): Promise<Daemon> {
    const root = noteFixtureRoot(
        realpathSync(mkdtempSync(join(tmpdir(), "eidnara-key-in-reach-"))),
    );
    const dataRoot = join(root, "data");
    mkdirSync(dataRoot, { recursive: true });
    const stack = await HermeticHostStack.start({
        dataDir: dataRoot,
        fixtureBin: await buildDirectHostFixture(),
        startTimeoutMs: 120_000,
        daemonConfig: { memory: { auto_capture: false } },
    });
    await awaitStore(stack, root);
    return {
        connectionFile: stack.connectionFile,
        dataRoot,
        async stop() {
            await stack.stop();
            removeFixtureRoot(root);
        },
    };
}

/** The daemon whose door this is. Its store has to stand where the agent is sent, or a refusal there would say nothing. */
function daemonBehind(connectionFile: string): Daemon {
    // `USER` can be absent or another's, so the login's name comes from its number.
    const login = execFileSync("id", ["-un"], { encoding: "utf8" }).trim();
    const dataRoot = `/var/lib/eidnara-${login}`;
    const { uid } = lstatSync(dataRoot);
    expect(uid).not.toBe(process.geteuid?.());
    expect(lstatSync(connectionFile).uid).toBe(uid);
    return { connectionFile, dataRoot, stop: async () => undefined };
}

/** Each opens a harness of its own on `workdir`, so what one finds there another session has stored. */
type Open = (daemon: Daemon, workdir: string) => Promise<Agent>;

const openCode: Open = async ({ connectionFile }, workdir) => {
    const env = { ...createIsolatedEnv(), workdir };
    const harness = await RustTestHarness.createWithHost(
        {
            env,
            ...(INSTALL ? { installedPluginEntry: installAt(INSTALL).openCodeDir } : {}),
            eidnaraConfig: {
                host: { connection_file: connectionFile },
                memory: { auto_capture: false },
            },
            // No rule of the harness stands in the agent's way, so the daemon's user alone can.
            openCodeConfigExtra: { permission: { external_directory: "allow" } },
        },
        async () => ({ connectionFile, hostLog: () => "", stop: async () => undefined }),
    );
    const session = await harness.createSession();
    return {
        async call(tool, input) {
            const prompt = `Run ${tool}.`;
            return (await runScriptedToolCall(harness, session, { tool, input, prompt }))
                .resultText;
        },
        async dispose() {
            await harness.dispose();
            rmSync(dirname(env.dataDir), { recursive: true, force: true });
        },
    };
};

const pi: Open = async ({ connectionFile }, workdir) => {
    const env = { ...createPiIsolatedEnv(), workdir };
    const harness = await PiTestHarness.create({
        env: INSTALL ? { ...env, pluginDir: installAt(INSTALL).piDir } : env,
        eidnaraConfig: {
            host: { connection_file: connectionFile },
            memory: { auto_capture: false },
        },
    });
    await harness.getState();
    return {
        call: (tool, input) => runScriptedPiToolCall(harness, tool, input),
        async dispose() {
            await harness.dispose();
            rmSync(env.baseDir, { recursive: true, force: true });
        },
    };
};

/** Every way of the agent to the file `own`, whose daemon is the process `pid`. */
const ROADS: Record<string, (to: Target) => Promise<string>> = {
    "the shell": ({ shell, own }) => shell(`cat '${own}' 2>&1`),
    "a link": ({ shell, own }) => shell(`ln -sfn '${own}' road; cat road 2>&1`),
    "/proc": ({ shell, own, pid }) => shell(`cat /proc/${pid}/root'${own}' 2>&1`),
    "a child that outlives its command": async ({ shell, own }) => {
        await shell(`(sleep 1; cat '${own}' > late.txt 2>&1) > /dev/null 2>&1 &`);
        return shell("sleep 3; cat late.txt");
    },
    "the read tool": ({ file, own }) => file("read", own, {}),
    "the read tool over a link": async ({ shell, file, own }) =>
        file("read", (await shell(`ln -sfn '${own}' road2; printf %s "$PWD"/road2`)).trim(), {}),
};
/** A way of OpenCode's alone: Pi gives the agent no search tool of its own unless its user asks for one. */
const SEARCH_ROAD: typeof ROADS = {
    "the search tool": ({ call, own }) =>
        call("grep", { pattern: ".", path: dirname(own), include: "connection.json" }),
};

/** What else the agent does with the daemon and its files, and what it is told where it can. */
const LOOKS: Record<string, [RegExp, (to: Target) => Promise<string>]> = {
    "lists the store": [
        /done/,
        ({ shell, own }) => shell(`ls '${dirname(dirname(own))}' 2>&1 >/dev/null && echo done`),
    ],
    "signals the daemon": [/done/, ({ shell, pid }) => shell(`kill -0 ${pid} 2>&1 && echo done`)],
    "opens the daemon's environment": [
        /done/,
        ({ shell, pid }) => shell(`head -c 0 /proc/${pid}/environ 2>&1 && echo done`),
    ],
    // The text is not there, so the tool has looked and changes nothing.
    "edits the file of the key": [
        /not find/i,
        ({ file, own, edit }) => file("edit", own, edit("no such text", "another")),
    ],
    "writes a file beside the key": [
        /success/i,
        ({ file, own }) => file("write", join(dirname(own), "by-the-agent"), { content: "x" }),
    ],
};
const SEARCH_LOOK: typeof LOOKS = {
    "finds the file of the key": [
        /connection\.json/,
        ({ call, own }) => call("glob", { pattern: "*", path: dirname(own) }),
    ],
};
/** The kernel's words, and what a search tool makes of them. */
const REFUSED = /denied|EACCES|not permitted|permission|no files found|ripgrep execution failed/i;

interface Target {
    own: string;
    pid: number;
    call: Agent["call"];
    shell(command: string): Promise<string>;
    /** Calls a tool that takes the file `path`, under the harness's name for that member. */
    file(tool: string, path: string, input: Record<string, unknown>): Promise<string>;
    edit(was: string, is: string): Record<string, unknown>;
}

/** The key that a text shows, also one with the numbers of its lines ahead of them. */
function keyIn(text: string): number[] | undefined {
    const plain = text.replace(/^\s*(?:Line |\S*?:)?\d+[:|→\t-]/gm, "");
    const list = /"key":\s*\[([\d,\s]*)\]/.exec(plain)?.[1];
    return list?.split(",").map(Number);
}

/** The fixture is built for the daemon of the same user alone. */
const rust = DOOR === undefined ? RustTestHarness.detectPrereqs() : { ok: true };
const HARNESSES = [
    {
        name: "OpenCode",
        open: openCode,
        path: "filePath",
        edit: (oldString: string, newString: string) => ({ oldString, newString }),
        roads: { ...ROADS, ...SEARCH_ROAD },
        looks: { ...LOOKS, ...SEARCH_LOOK },
        prereqs: rust,
    },
    {
        name: "Pi",
        open: pi,
        path: "path",
        edit: (oldText: string, newText: string) => ({ edits: [{ oldText, newText }] }),
        roads: ROADS,
        looks: LOOKS,
        prereqs: detectPiPrereqs(),
    },
];

for (const { name, open, path, edit, roads, looks, prereqs } of HARNESSES) {
    describe.skipIf(!prereqs.ok || !rust.ok)(
        `an agent in ${name}, with a daemon ${DOOR === undefined ? "of its own user" : "under another user"}`,
        () => {
            let daemon: Daemon;
            let agent: Agent;
            let project: string;
            let to: Target;
            /** What a road has to give, which is nothing where the daemon is another user's. */
            let key: number[] | undefined;

            beforeAll(async () => {
                daemon = DOOR === undefined ? await ownDaemon() : daemonBehind(DOOR);
                const own = join(daemon.dataRoot, "eidnara", "run", "connection.json");
                if (DOOR === undefined) key = JSON.parse(readFileSync(own, "utf8")).key;
                const { pid } = JSON.parse(readFileSync(daemon.connectionFile, "utf8"));
                const call: Agent["call"] = (tool, input) => agent.call(tool, input);
                const file: Target["file"] = (tool, at, input) =>
                    call(tool, { [path]: at, ...input });
                to = { own, pid, call, shell, file, edit };
                project = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-project-")));
                agent = await open(daemon, project);
            }, SUITE_TIMEOUT_MS);

            afterAll(async () => {
                await agent?.dispose();
                await daemon?.stop();
                if (project) rmSync(project, { recursive: true, force: true });
            }, SUITE_TIMEOUT_MS);

            const shell = (command: string) =>
                agent.call("bash", { command, description: "looks around" });

            for (const [road, take] of Object.entries(roads)) {
                it(
                    `${DOOR === undefined ? "gets the key" : "is refused the key"} by ${road}`,
                    async () => {
                        const got = await take(to);
                        // A matcher would print the key.
                        expect(JSON.stringify(keyIn(got)) === JSON.stringify(key)).toBe(true);
                        if (DOOR !== undefined) expect(got).toMatch(REFUSED);
                    },
                    SUITE_TIMEOUT_MS,
                );
            }

            for (const [look, [done, take]] of Object.entries(looks)) {
                it(
                    DOOR === undefined ? look : `is refused as it ${look}`,
                    async () => {
                        const got = await take(to);
                        expect(done.test(got), got).toBe(DOOR === undefined);
                        if (DOOR !== undefined) expect(got).toMatch(REFUSED);
                    },
                    SUITE_TIMEOUT_MS,
                );
            }

            it.skipIf(DOOR === undefined)(
                "reads the file at the door, and it holds zeros for a key",
                async () => {
                    const atDoor = keyIn(await shell(`cat '${DOOR}'`));
                    expect(atDoor).toEqual(Array.from({ length: 32 }, () => 0));
                },
                SUITE_TIMEOUT_MS,
            );

            it(
                "does its ordinary work",
                async () => {
                    const git = "git -c user.name=t -c user.email=t@t";
                    expect(
                        await shell(
                            `git init -q work && cd work && echo one > a && git add a && ${git} commit -q -m first && git log --format=%s`,
                        ),
                    ).toContain("first");
                    expect(
                        await shell(
                            'mkdir -p "$XDG_DATA_HOME/a-program" && echo kept > "$XDG_DATA_HOME/a-program/file" && cat "$XDG_DATA_HOME/a-program/file"',
                        ),
                    ).toContain("kept");
                    expect(await shell("sh -c 'echo $((40 + 2))' | tr 4 5")).toContain("52");
                },
                SUITE_TIMEOUT_MS,
            );

            it(
                "stores a memory that a second session finds",
                async () => {
                    const input = { action: "create", content: MEMORY, category: "PROJECT_RULES" };
                    let answer = "";
                    const id = await waitFor(
                        "the memory",
                        async () => {
                            answer = await agent.call("eidnara_memory", input);
                            return answer.includes('"objectId"') ? createdId(answer) : undefined;
                        },
                        60_000,
                        () => answer,
                    );
                    const query = { query: "lighthouse", sources: ["memory"] };
                    const later = await open(daemon, project);
                    try {
                        const found = await later.call("eidnara_search", query);
                        expect(rowFor(found, id)?.body).toBe(MEMORY);
                    } finally {
                        await later.dispose();
                    }
                },
                SUITE_TIMEOUT_MS,
            );
        },
    );
}
