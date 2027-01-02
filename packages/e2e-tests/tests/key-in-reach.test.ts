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
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { tmpdir, userInfo } from "node:os";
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

const daemonBehind = (connectionFile: string): Daemon => ({
    connectionFile,
    dataRoot: `/var/lib/eidnara-${userInfo().username}`,
    stop: async () => undefined,
});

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

/** The key that a text shows, also one with the numbers of its lines ahead of them. */
function keyIn(text: string): number[] | undefined {
    const plain = text.replace(/^\s*(?:\S*?:)?\d+[:|→\t-]/gm, "");
    const list = /"key":\s*\[([\d,\s]*)\]/.exec(plain)?.[1];
    return list?.split(",").map(Number);
}

/** The fixture is built for the daemon of the same user alone. */
const rust = DOOR === undefined ? RustTestHarness.detectPrereqs() : { ok: true };
const HARNESSES = [
    {
        name: "OpenCode",
        open: openCode,
        file: "filePath",
        prereqs: rust,
    },
    { name: "Pi", open: pi, file: "path", prereqs: detectPiPrereqs() },
] as const;

for (const { name, open, file, prereqs } of HARNESSES) {
    describe.skipIf(!prereqs.ok || !rust.ok)(
        `an agent in ${name}, with a daemon ${DOOR === undefined ? "of its own user" : "under another user"}`,
        () => {
            let daemon: Daemon;
            let agent: Agent;
            let project: string;
            /** The file that holds the key, and nothing where no file does. */
            let own: string;
            let key: number[] | undefined;

            beforeAll(async () => {
                daemon = DOOR === undefined ? await ownDaemon() : daemonBehind(DOOR);
                own = join(daemon.dataRoot, "eidnara", "run", "connection.json");
                if (DOOR === undefined) key = JSON.parse(readFileSync(own, "utf8")).key;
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

            it(
                "gets the key by each road where the daemon runs as the same user, and else by none",
                async () => {
                    const { pid } = JSON.parse(readFileSync(daemon.connectionFile, "utf8"));
                    const roads: Record<string, () => Promise<string>> = {
                        "the shell": () => shell(`cat '${own}' 2>&1`),
                        "a link": () => shell(`ln -sfn '${own}' road; cat road 2>&1`),
                        "/proc": () => shell(`cat /proc/${pid}/root'${own}' 2>&1`),
                        "a child that outlives its command": async () => {
                            await shell(
                                `(sleep 1; cat '${own}' > late.txt 2>&1) > /dev/null 2>&1 &`,
                            );
                            return shell("sleep 3; cat late.txt");
                        },
                        "the file tool": () => agent.call("read", { [file]: own }),
                        "the file tool over a link": async () => {
                            const at = await shell(
                                `ln -sfn '${own}' road2; printf %s "$PWD"/road2`,
                            );
                            return agent.call("read", { [file]: at.trim() });
                        },
                    };
                    for (const [road, take] of Object.entries(roads)) {
                        const got = await take();
                        // A matcher would print the key.
                        const isKey = JSON.stringify(keyIn(got)) === JSON.stringify(key);
                        expect(`${road}: ${isKey}`).toBe(`${road}: true`);
                        if (DOOR !== undefined)
                            expect(got, road).toMatch(/denied|EACCES|permission/i);
                    }
                },
                SUITE_TIMEOUT_MS,
            );

            it(
                "reads the store, signals the daemon and speaks for everybody in the first case alone",
                async () => {
                    const { pid } = JSON.parse(readFileSync(daemon.connectionFile, "utf8"));
                    const store = join(daemon.dataRoot, "eidnara");
                    const reached = {
                        store: (
                            await shell(`ls '${store}' >/dev/null 2>&1 && echo yes || echo no`)
                        ).trim(),
                        signal: (
                            await shell(`kill -0 ${pid} 2>/dev/null && echo yes || echo no`)
                        ).trim(),
                        memory: (
                            await shell(
                                `head -c 0 /proc/${pid}/environ 2>/dev/null && echo yes || echo no`,
                            )
                        ).trim(),
                    };
                    const all = DOOR === undefined ? "yes" : "no";
                    expect(reached).toEqual({ store: all, signal: all, memory: all });
                    if (DOOR === undefined) return;
                    // Everyone may read the door's file, and it gives nothing but zeros.
                    const atDoor = keyIn(await shell(`cat '${DOOR}'`));
                    expect(atDoor).toEqual(Array.from({ length: 32 }, () => 0));
                },
                SUITE_TIMEOUT_MS,
            );

            it(
                "does its ordinary work and has its memory in both",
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
