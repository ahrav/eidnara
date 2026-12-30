import { afterAll, beforeAll, describe, expect, it, setDefaultTimeout, spyOn } from "bun:test";
import { spawnSync } from "node:child_process";
import {
    appendFileSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    readlinkSync,
    renameSync,
    rmSync,
    statSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { createServer } from "node:http2";
import type { AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { probeCapabilities } from "@eidnara/shm-native";
import { Arm, armSpec, MODEL, type PromptResult } from "../src/ab-eval/arms";
import { BedrockGateway, type Upstream } from "../src/ab-eval/gateway";
import { appendRow, search } from "../src/ab-eval/keyed-log";
import { readJsonl } from "../src/ab-eval/results";
import { launcher, sandboxAvailable, shellQuote } from "../src/ab-eval/sandbox";
import { scriptedModel } from "../src/ab-eval/scripted-model";
import { buildWorld, type Fact, TIERS, type Turn, type World } from "../src/ab-eval/world";
import { pinnedNodeOnPath } from "../src/bedrock-peer/harness-runtime";
import { main, parseArgs, runArm, runArms } from "./eval-ab";

// A test here can wait for its spawned script up to the spawn's own 60 s timeout; under host load
// the spawning tests took up to 7.3 s against 0.8 to 4.7 s, past bun's 5 s default. The file's
// limit sits above the spawn timeout, so the spawn's own timeout ends a stuck script first.
setDefaultTimeout(90_000);

const REPO_ROOT = join(import.meta.dir, "../../..");

const SCRIPT = join(import.meta.dir, "eval-ab.ts");
const REPORT = join(import.meta.dir, "eval-ab-report.ts");

/** A provider of the test's own, which answers every call and opens no connection. */
const model = scriptedModel({ abstain: "UNKNOWN", tasks: [], captures: [] });

/** What this process prints from here on, a text a call, in the place of its own output. */
function heardConsole() {
    const lines: string[] = [];
    const spies = (["log", "warn", "error"] as const).map((name) =>
        spyOn(console, name).mockImplementation((text) => void lines.push(String(text))),
    );
    return {
        lines,
        restore: () => {
            for (const spy of spies) spy.mockRestore();
        },
    };
}

/** The script ran to its own exit and refused: a child that a signal or the spawn timeout ended is no refusal. */
function expectRefusal(result: { signal: NodeJS.Signals | null; status: number | null }) {
    expect(result.signal).toBeNull();
    expect(result.status).not.toBe(0);
}

// Arm-level behavior needs the pinned Node runtime on PATH, which the Pi arm launches.
const nodeBin = pinnedNodeOnPath();

// The tests' own calls to a gateway stay on the loopback, also where the environment names a proxy.
const proxied = ["NO_PROXY", "no_proxy"].map((name) => [name, process.env[name]] as const);
beforeAll(() => {
    for (const [name, value] of proxied)
        process.env[name] = [value, "127.0.0.1"].filter(Boolean).join();
});
afterAll(() => {
    for (const [name, value] of proxied) {
        if (value === undefined) delete process.env[name];
        else process.env[name] = value;
    }
});

/** What keeps a child's request at `endpoint` and away from the provider, whatever the host's own AWS files say. */
const offline = (endpoint = "http://127.0.0.1:9") => ({
    AWS_ENDPOINT_URL_BEDROCK_RUNTIME: endpoint,
    AWS_IGNORE_CONFIGURED_ENDPOINT_URLS: "false",
    AWS_CONFIG_FILE: "/dev/null",
    AWS_SHARED_CREDENTIALS_FILE: "/dev/null",
    AWS_EC2_METADATA_DISABLED: "true",
    AWS_REGION: "us-west-2",
    AWS_ACCESS_KEY_ID: "invented",
    AWS_SECRET_ACCESS_KEY: "invented",
});

/** The environment of a run in a process of its own. */
function childEnv(path: string, endpoint?: string) {
    return {
        ...process.env,
        ...offline(endpoint),
        FORCE_COLOR: "0",
        PATH: path,
        // More than the one attempt that the command makes.
        AWS_MAX_ATTEMPTS: "3",
        AWS_PROFILE: undefined,
        AWS_SESSION_TOKEN: undefined,
        AWS_BEARER_TOKEN_BEDROCK: undefined,
    };
}

function run(
    root: string,
    args: string[],
    extra: { path?: string; cwd?: string; out?: string; preload?: string } = {},
) {
    const loaded = extra.preload ? { BUN_OPTIONS: `--preload=${extra.preload}` } : {};
    return spawnSync(process.execPath, [SCRIPT, ...args, "--out", extra.out ?? join(root, "run")], {
        encoding: "utf8",
        // Without `opencode` on PATH an OpenCode arm fails as its first session opens.
        env: { ...childEnv(extra.path ?? "/usr/bin:/bin"), ...loaded },
        cwd: extra.cwd,
        timeout: 60_000,
    });
}

/** What `bash` puts out behind its first line: more than the log holds of one output. */
const LONG = "x".repeat(17_000);

/**
 * A harness of the test: each prompt sends the request that a turn with a call of `bash` and one of each tool of the
 * log ends on.
 */
class PlantedArm extends Arm {
    offers = ["bash", "mcp__keyed__lookup", "mcp__keyed__search"];
    /** What the results hold of the call log as each session closes. */
    readonly copies: (string | null)[] = [];
    /** What the harness does in its arm's root while a prompt runs, and as a session closes. */
    atPrompt = () => {};
    atClose = () => {};
    async openSession(): Promise<void> {}
    async prompt(user: string): Promise<PromptResult> {
        this.atPrompt();
        if (user === "refused") return { answer: "", ms: 1, error: "the harness took no prompt" };
        if (user === "broken") throw new Error("the harness broke");
        if (user === "lost") rmSync(join(this.keyedDir, "turns.jsonl"));
        const input = { command: "cat invented.txt" };
        const uses = [
            { toolUse: { toolUseId: "t1", name: "bash", input } },
            { toolUse: { toolUseId: "t2", name: "mcp__keyed__search", input: { query: user } } },
            { toolUse: { toolUseId: "t3", name: "mcp__keyed__lookup", input: { id: "0:0" } } },
        ];
        const seen = [{ json: { seen: `by ${user}` } }, { text: LONG }];
        const results = [
            { toolResult: { toolUseId: "t1", content: seen } },
            { toolResult: { toolUseId: "t2", content: [{ text: "a copy of a logged turn" }] } },
            { toolResult: { toolUseId: "t3", content: [{ text: "a copy of the first turn" }] } },
        ];
        // A harness whose tool server did not start goes on with its own tools.
        const offers = user === "bare" ? ["bash"] : this.offers;
        const response = await fetch(`${this.main.http1Url}/model/x/converse-stream`, {
            method: "POST",
            body: JSON.stringify({
                messages: [
                    { role: "user", content: [{ text: user }] },
                    { role: "assistant", content: uses },
                    { role: "user", content: results },
                ],
                toolConfig: { tools: offers.map((offer) => ({ toolSpec: { name: offer } })) },
            }),
        });
        expect(response.status).toBe(200);
        // The last turn runs out of time behind its tool call.
        const late = user === "delta" ? { error: "timeout" } : {};
        return { answer: `answer to ${user}`, ms: 1, ...late };
    }
    async closeSession(): Promise<void> {
        this.atClose();
        const copy = join(this.ctx.resultsDir, "keyed-calls.jsonl");
        this.copies.push(existsSync(copy) ? readFileSync(copy, "utf8") : null);
        // The first session calls no tool, and each later one calls one.
        if (this.spec.memory === "keyed" && this.copies.length > 1)
            appendFileSync(join(this.keyedDir, "calls.jsonl"), `${this.copies.length}\n`);
    }
    harnessPid(): number | undefined {
        return process.pid;
    }
    harnessDataDirs(): string[] {
        return [];
    }
    sessionId(): string | null {
        return null;
    }
}

describe("the driver of an arm", () => {
    it("selects the same four arms where none is named", () => {
        expect(parseArgs(["--sandbox", "off"]).arms).toEqual([
            "pi-on",
            "pi-off",
            "oc-on",
            "oc-off",
        ]);
    });

    const opts = parseArgs(["--pace-ms", "0", "--session-gap-ms", "0", "--sandbox", "off"]);

    /** An arm of the test and an invented world with a session for each list of prompts. */
    function planted(name: string, ...sessions: string[][]) {
        const root = mkdtempSync(join(tmpdir(), "ab-eval-keyed-"));
        const outDir = join(root, "results");
        mkdirSync(outDir);
        const world: World = {
            seed: 0,
            tier: "invented",
            files: {},
            facts: [],
            sessions: sessions.map((prompts, index) => ({
                index,
                title: `session ${index}`,
                turns: prompts.map((user, at): Turn => {
                    return { index: at, kind: "filler", user, steps: [], factIds: [] };
                }),
            })),
        };
        const arm = new PlantedArm(armSpec(name), {
            root,
            resultsDir: outDir,
            workdir: root,
            sandboxDir: "",
            enforceWindow: true,
            onCall: () => {},
            fixtureBin: "/nonexistent/fixture",
            upstream: async () => {
                throw new Error("a scripted turn forwards no call");
            },
        });
        return { root, outDir, world, arm };
    }

    it.each([
        "pi-keyed",
        "pi-off",
    ])("logs the turns of %s where it is a keyed arm alone", async (name) => {
        // The harness takes no `refused`, so the arm did not live it.
        const prompts = [["caf\u00e9", "refused", "beta"], ["gamma"], ["delta"]];
        const { root, outDir, world, arm } = planted(name, ...prompts);
        // An arm that keeps no log goes on without the two tools.
        if (name === "pi-off") arm.offers = ["bash"];
        // The log holds the first 16 KiB of an output: the result's first line, a line break and the rest in `x`.
        const cut = (head: string) => `${head}\n${"x".repeat(16_383 - Buffer.byteLength(head))}`;
        const lived = (id: string, session: number, index: number, user: string) => ({
            id,
            session,
            turn: index,
            user,
            // What the arm's own search and lookup returned is not logged again.
            tools: [
                {
                    name: "bash",
                    input: { command: "cat invented.txt" },
                    output: cut(`{"seen":"by ${user}"}`),
                },
            ],
            answer: `answer to ${user}`,
        });
        const rows = [
            lived("0:0", 0, 0, "caf\u00e9"),
            lived("0:2", 0, 2, "beta"),
            lived("1:0", 1, 0, "gamma"),
            lived("2:0", 2, 0, "delta"),
        ];
        const bytes = (count: number) =>
            Buffer.byteLength(
                rows.slice(0, count).reduce((all, row) => `${all}${JSON.stringify(row)}\n`, ""),
            );
        // A directory made without its mode would be closed as well under a mask that closes it.
        const mask = process.umask(0o022);
        try {
            await runArm(arm, world, opts, outDir);
            const keyed = name === "pi-keyed";
            expect(readJsonl<unknown>(join(root, "keyed/turns.jsonl"))).toEqual(keyed ? rows : []);
            expect(existsSync(join(root, "keyed"))).toBe(keyed);
            // The directory of the two logs is closed to group and other.
            if (keyed) expect(statSync(join(root, "keyed")).mode & 0o777).toBe(0o700);
            const sessions = readJsonl<{ disk: { keyedLog: number } }>(
                join(outDir, "sessions.jsonl"),
            );
            expect(sessions.map((session) => session.disk.keyedLog)).toEqual(
                keyed ? [bytes(2), bytes(3), bytes(4)] : [0, 0, 0],
            );
            // The results' own `calls.jsonl` is the gateway's, so the tool calls take another name.
            const copy = join(outDir, "keyed-calls.jsonl");
            expect(existsSync(copy) && readFileSync(copy, "utf8").startsWith("2\n3\n")).toBe(keyed);
            // Each session's close leaves the calls up to it, none of them behind the first.
            expect(arm.copies.slice(0, 3)).toEqual(keyed ? [null, "", "2\n"] : [null, null, null]);
            // The refused turn stands in the results with its error.
            expect(
                readJsonl<{ error: string | null }>(join(outDir, "turns.jsonl")).map(
                    (r) => r.error,
                ),
            ).toEqual([null, "the harness took no prompt", null, null, "timeout"]);
            // A word that stands in a JSON result alone is found, also in the turn that ran out of time.
            const found = keyed ? search(join(root, "keyed/turns.jsonl"), { query: "seen" }) : [];
            expect(found.map((hit) => hit.id)).toEqual(keyed ? ["2:0", "1:0", "0:2", "0:0"] : []);
        } finally {
            process.umask(mask);
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("fails an arm whose log is lost between two turns, and makes none anew", async () => {
        const { root, outDir, world, arm } = planted("pi-keyed", ["alpha", "lost", "beta"]);
        try {
            await expect(runArm(arm, world, opts, outDir)).rejects.toThrow("ENOENT");
            await arm.stop();
            expect(existsSync(join(root, "keyed/turns.jsonl"))).toBe(false);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("ends a keyed arm at a turn that was offered no tool of its log, and logs no row of it", async () => {
        const { root, outDir, world, arm } = planted("pi-keyed", ["alpha", "bare", "beta"]);
        try {
            await expect(runArm(arm, world, opts, outDir)).rejects.toThrow(
                "turn 0:1 offered no mcp__keyed__lookup, mcp__keyed__search",
            );
            const rows = readJsonl<{ id: string }>(join(root, "keyed/turns.jsonl"));
            expect(rows.map((row) => row.id)).toEqual(["0:0"]);
        } finally {
            await arm.stop();
            rmSync(root, { recursive: true, force: true });
        }
    });

    it.each([
        ["its log", "turns.jsonl", "atPrompt"],
        ["the directory of its log", "", "atPrompt"],
        ["its call log", "calls.jsonl", "atClose"],
        ["the directory of its call log", "", "atClose"],
        // Behind the copy of the call log the driver reads the log's size.
        ["its log as a session closes", "turns.jsonl", "atClose"],
    ] as const)("ends a keyed arm whose harness put a link in the place of %s, and leaves the link's target as it was", async (_place, file, when) => {
        const { root, outDir, world, arm } = planted("pi-keyed", ["alpha", "beta"]);
        // Files outside the arm's root, which a harness in its sandbox cannot write or read by itself.
        const outside = mkdtempSync(join(tmpdir(), "ab-eval-outside-"));
        const kept = ["turns.jsonl", "calls.jsonl"].map((name) => join(outside, name));
        for (const path of kept) writeFileSync(path, "kept outside the arm\n");
        const place = join(root, "keyed", file);
        arm[when] = () => {
            rmSync(place, { recursive: true });
            symlinkSync(join(outside, file), place);
        };
        try {
            // The driver's write, or its copy, names the place it refused.
            await expect(runArm(arm, world, opts, outDir)).rejects.toThrow(place);
            // The link stood when the driver came to it.
            expect(readlinkSync(place)).toBe(join(outside, file));
            expect(kept.map((path) => readFileSync(path, "utf8"))).toEqual([
                "kept outside the arm\n",
                "kept outside the arm\n",
            ]);
            // The results hold nothing of a file outside: no copy, or the copy of the arm's own empty call log.
            const copy = join(outDir, "keyed-calls.jsonl");
            expect(existsSync(copy) ? readFileSync(copy, "utf8") : "").toBe("");
            expect(existsSync(join(outDir, "sessions.jsonl"))).toBe(false);
        } finally {
            // The gateways alone: a second close would have the test's own harness write through its link.
            await arm.main.stop();
            await arm.closure.stop();
            rmSync(root, { recursive: true, force: true });
            rmSync(outside, { recursive: true, force: true });
        }
    });

    it("writes in the directory it opened, also where a link takes that directory's place behind the open", async () => {
        const { root, arm } = planted("pi-keyed", []);
        const outside = mkdtempSync(join(tmpdir(), "ab-eval-outside-"));
        writeFileSync(join(outside, "turns.jsonl"), "kept outside the arm\n");
        const row = { id: "0:0", session: 0, turn: 0, user: "alpha", tools: [], answer: "Noted." };
        type Opened = { keyedFile: (name: string, use: (path: string) => void) => void };
        try {
            await arm.start();
            // The harness moves the directory and puts a link to one outside in its place, between the driver's
            // open of the directory and its open of the file.
            (arm as unknown as Opened).keyedFile("turns.jsonl", (path) => {
                renameSync(join(root, "keyed"), join(root, "moved"));
                symlinkSync(outside, join(root, "keyed"));
                appendRow(path, row);
            });
            expect(readFileSync(join(outside, "turns.jsonl"), "utf8")).toBe(
                "kept outside the arm\n",
            );
            expect(readJsonl<unknown>(join(root, "moved/turns.jsonl"))).toEqual([row]);
        } finally {
            await arm.main.stop();
            await arm.closure.stop();
            rmSync(root, { recursive: true, force: true });
            rmSync(outside, { recursive: true, force: true });
        }
    });

    it("leaves the calls of a failed arm's last session in the results", async () => {
        const { root, outDir, world, arm } = planted("pi-keyed", ["alpha"], ["broken"]);
        try {
            await expect(runArm(arm, world, opts, outDir)).rejects.toThrow("the harness broke");
            await arm.stop();
            expect(readFileSync(join(outDir, "keyed-calls.jsonl"), "utf8")).toBe("2\n");
            expect(existsSync(join(outDir, "done.json"))).toBe(false);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });
});

describe("eval-ab", () => {
    let root = "";
    const fresh = () => {
        root = mkdtempSync(join(tmpdir(), "ab-eval-exit-"));
        return root;
    };
    const cleanup = () => rmSync(root, { recursive: true, force: true });

    it("refuses a repeated arm before claiming the run directory", () => {
        const result = run(fresh(), ["--arms", "pi-off,pi-off", "--sandbox", "off"]);
        try {
            expectRefusal(result);
            expect(result.stderr).toContain("pi-off");
            expect(existsSync(join(root, "run"))).toBe(false);
        } finally {
            cleanup();
        }
    });

    it("refuses a flag value outside its documented set", () => {
        for (const flag of [
            ["--enforce-window", "onn"],
            ["--sandbox", "onn"],
        ]) {
            const result = run(fresh(), ["--arms", "pi-off", ...flag]);
            try {
                expectRefusal(result);
                expect(result.stderr).toContain(flag[0] as string);
                expect(existsSync(join(root, "run"))).toBe(false);
            } finally {
                cleanup();
            }
        }
    });

    it("refuses a flag it does not know", () => {
        const result = run(fresh(), [
            "--arms",
            "pi-off",
            "--sandbox",
            "off",
            "--project-sze",
            "--typo",
        ]);
        try {
            expectRefusal(result);
            expect(result.stderr).toContain("unexpected arguments: --project-sze, --typo");
            expect(existsSync(join(root, "run"))).toBe(false);
        } finally {
            cleanup();
        }
    });

    it("refuses a repeated option and a stray argument", () => {
        for (const [args, message] of [
            [["--project-size", "small", "--project-size", "large"], "--project-size given twice"],
            [["--tier", "xs", "stray"], "unexpected arguments: stray"],
        ] as const) {
            const result = run(fresh(), ["--arms", "pi-off", "--sandbox", "off", ...args]);
            try {
                expectRefusal(result);
                expect(result.stderr).toContain(message);
                expect(existsSync(join(root, "run"))).toBe(false);
            } finally {
                cleanup();
            }
        }
    });

    it("refuses a numeric flag without a usable number", () => {
        for (const [flag, message] of [
            [["--seed", "typo"], "--seed must be a non-negative number"],
            [["--seed", "7.5"], "--seed must be an integer below 2^32"],
            [["--seed", "4294967296"], "--seed must be an integer below 2^32"],
            [["--pace-ms", "-5"], "--pace-ms must be a non-negative number"],
            [["--seed", "--tier"], "needs a value"],
        ] as const) {
            const result = run(fresh(), ["--arms", "pi-off", "--sandbox", "off", ...flag]);
            try {
                expectRefusal(result);
                expect(result.stderr).toContain(message);
                expect(existsSync(join(root, "run"))).toBe(false);
            } finally {
                cleanup();
            }
        }
    });

    it("resolves a relative fixture path against the invocation directory", () => {
        fresh();
        const result = run(root, ["--arms", "pi-on", "--sandbox", "off", "--fixture-bin", "./fx"], {
            cwd: root,
        });
        try {
            expectRefusal(result);
            expect(result.stderr).toContain(`${join(root, "fx")} is not an executable file`);
        } finally {
            cleanup();
        }
    });

    it("refuses a stall target the world does not contain", () => {
        const result = run(fresh(), [
            "--arms",
            "pi-on",
            "--sandbox",
            "off",
            "--stall-at",
            "1:9999",
        ]);
        try {
            expectRefusal(result);
            expect(result.stderr).toContain("1:9999");
            expect(existsSync(join(root, "run"))).toBe(false);
        } finally {
            cleanup();
        }
    });

    it("refuses a stall request when no selected arm runs a daemon", () => {
        const result = run(fresh(), ["--arms", "pi-off", "--sandbox", "off", "--stall-at", "0:1"]);
        try {
            expectRefusal(result);
            expect(result.stderr).toContain("--stall-at");
            expect(existsSync(join(root, "run"))).toBe(false);
        } finally {
            cleanup();
        }
    });

    it.skipIf(probeCapabilities().available)(
        "refuses an Eidnara arm when the shared-memory addon cannot load",
        () => {
            fresh();
            writeFileSync(join(root, "fx"), "#!/bin/sh\nexit 0\n", { mode: 0o755 });
            const result = run(root, [
                "--arms",
                "pi-on",
                "--sandbox",
                "off",
                "--fixture-bin",
                join(root, "fx"),
            ]);
            try {
                expectRefusal(result);
                expect(result.stderr).toContain("shm-native");
                expect(existsSync(join(root, "run"))).toBe(false);
            } finally {
                cleanup();
            }
        },
    );

    it("refuses a Pi arm when node is absent", () => {
        fresh();
        // A private, empty PATH: the refusal does not depend on what the host keeps in /usr/bin.
        const bin = join(root, "bin");
        mkdirSync(bin);
        const result = run(root, ["--arms", "pi-off", "--sandbox", "off"], { path: bin });
        try {
            expectRefusal(result);
            expect(result.stderr).toContain("node is not on PATH");
            expect(existsSync(join(root, "run"))).toBe(false);
        } finally {
            cleanup();
        }
    });

    it("refuses a Pi arm whose node on PATH is not the pinned binary", () => {
        fresh();
        // An executable `node` of other bytes beside an `npm`: only the hash check refuses it.
        const bin = join(root, "bin");
        mkdirSync(bin);
        for (const tool of ["node", "npm"]) {
            writeFileSync(join(bin, tool), "#!/bin/sh\nexit 0\n", { mode: 0o755 });
        }
        const result = run(root, ["--arms", "pi-off", "--sandbox", "off"], { path: bin });
        try {
            expectRefusal(result);
            expect(result.stderr).toContain(
                "node on PATH is not the Node runtime the Pi closure pins",
            );
            expect(existsSync(join(root, "run"))).toBe(false);
        } finally {
            cleanup();
        }
    });

    it.skipIf(!probeCapabilities().available || !nodeBin.ok)(
        "refuses an Eidnara arm unless both toolchains are on PATH",
        () => {
            fresh();
            writeFileSync(join(root, "fx"), "#!/bin/sh\nexit 0\n", { mode: 0o755 });
            // The pinned Node alone satisfies a Pi arm; an Eidnara arm needs OpenCode and npm too.
            const result = run(
                root,
                ["--arms", "pi-on", "--sandbox", "off", "--fixture-bin", join(root, "fx")],
                { path: `${nodeBin.ok ? nodeBin.root : ""}:/usr/bin:/bin` },
            );
            try {
                expectRefusal(result);
                expect(result.stderr).toContain("Eidnara arms need both toolchains");
                expect(existsSync(join(root, "run"))).toBe(false);
            } finally {
                cleanup();
            }
        },
    );

    it.skipIf(!nodeBin.ok)("refuses a Pi arm when npm is absent", () => {
        fresh();
        // A PATH of the pinned `node` alone, and no host directory: a host that keeps an npm in
        // /usr/bin would pass the script's npm check.
        const bin = join(root, "bin");
        mkdirSync(bin);
        symlinkSync(join(nodeBin.ok ? nodeBin.root : "", "node"), join(bin, "node"));
        const result = run(root, ["--arms", "pi-off", "--sandbox", "off"], { path: bin });
        try {
            expectRefusal(result);
            // Bun's line for the refusal, uncolored by `run`; a source line starts with a number.
            expect(result.stderr).toMatch(/^error: pi arms need npm on PATH to install/m);
            expect(existsSync(join(root, "run"))).toBe(false);
        } finally {
            cleanup();
        }
    });

    it.skipIf(!nodeBin.ok)("refuses an arm when git is absent", () => {
        fresh();
        const bin = join(root, "bin");
        mkdirSync(bin);
        writeFileSync(join(bin, "npm"), "#!/bin/sh\nexit 0\n", { mode: 0o755 });
        // The pinned `node` alone: its directory can hold a `git` as well.
        symlinkSync(join(nodeBin.ok ? nodeBin.root : "", "node"), join(bin, "node"));
        const result = run(root, ["--arms", "pi-off", "--sandbox", "off"], { path: bin });
        try {
            expectRefusal(result);
            expect(result.stderr).toMatch(/^error: the arms need git on PATH/m);
            expect(existsSync(join(root, "run"))).toBe(false);
        } finally {
            cleanup();
        }
    });

    it.skipIf(!nodeBin.ok).each([
        ["ends at status 1 and with one line where the provider refuses its one request", false],
        ["builds both bundles behind the provider's answer, and starts no arm without them", true],
    ])("as a process of its own %s", async (_name, answers) => {
        fresh();
        const bin = join(root, "bin");
        const started = join(root, "started");
        mkdirSync(bin);
        writeFileSync(started, "");
        // The package's script of the builds asks this `bun` for each, which makes none and says so of the second.
        const bun = `#!/bin/sh\necho "$*" >> ${shellQuote(started)}\ncase "$*" in *pi-dist*) exit 1;; esac\n`;
        writeFileSync(join(bin, "bun"), bun, { mode: 0o755 });
        for (const name of ["npm", "git"])
            writeFileSync(join(bin, name), "#!/bin/sh\nexit 1\n", { mode: 0o755 });
        // A provider on the loopback: the gateway speaks the interface that the provider's client calls.
        let asked = 0;
        const provider = new BedrockGateway({
            arm: "invented",
            role: "main",
            workdir: root,
            dumpDir: root,
            stripTemperature: false,
            onCall: () => {},
            upstream: (command, sent) => {
                asked++;
                return model(command, sent);
            },
        });
        await provider.start();
        // A refusal that the client would send again by itself, which a gateway would too.
        const throttling = createServer().on("stream", (stream) => {
            asked++;
            stream.respond({ ":status": 429, "x-amzn-errortype": "ThrottlingException" });
            stream.end('{"message":"invented throttling"}');
        });
        await new Promise<void>((done) => throttling.listen(0, "127.0.0.1", done));
        const throttled = `http://127.0.0.1:${(throttling.address() as AddressInfo).port}`;
        const out = join(root, "run");
        const args = ["--arms", "pi-off", "--sandbox", "off", "--out", out];
        const path = `${bin}:${nodeBin.ok ? nodeBin.root : ""}`;
        const child = Bun.spawn([process.execPath, SCRIPT, ...args], {
            env: childEnv(path, answers ? provider.h2Url : throttled),
            stdout: "pipe",
            stderr: "pipe",
            timeout: 60_000,
        });
        try {
            const said = await new Response(child.stderr).text();
            expect(await child.exited).toBe(1);
            expect(asked).toBe(1);
            expect(existsSync(out)).toBe(false);
            const built = readFileSync(started, "utf8");
            if (answers) {
                expect(built).toContain("opencode-plugin build");
                expect(built).toContain("pi-dist");
                expect(said).toContain("bundles were not built");
            } else {
                expect(built).toBe("");
                expect(said).toMatch(
                    /^eval:ab: Amazon Bedrock in .*: invented throttling\. No arm was started\.\n$/,
                );
            }
        } finally {
            await provider.stop();
            throttling.close();
            cleanup();
        }
    });

    it("refuses --sandbox on where the sandbox cannot start", () => {
        fresh();
        const bin = join(root, "bin");
        mkdirSync(bin);
        // A sudo that refuses namespace creation, as a restricted container's would, and writes down that it was asked.
        const asked = join(root, "asked");
        writeFileSync(
            join(bin, "sudo"),
            `#!/bin/sh\ncase "$*" in *unshare*) echo >> ${shellQuote(asked)}; echo "unshare: Operation not permitted" >&2; exit 1;; esac\nexit 0\n`,
            { mode: 0o755 },
        );
        // The launcher looks for `sudo` on a PATH of its own, where the host's own may well make the namespaces. So the
        // command's process takes this directory for that PATH, ahead of the command's own module.
        const preload = join(root, "launcher.ts");
        const sandbox = JSON.stringify(join(import.meta.dir, "../src/ab-eval/sandbox.ts"));
        writeFileSync(
            preload,
            `import { launcher } from ${sandbox}; launcher.path = ${JSON.stringify(bin)};`,
        );
        const result = run(root, ["--arms", "pi-off", "--sandbox", "on"], {
            path: `${bin}:/usr/bin:/bin`,
            preload,
        });
        try {
            expectRefusal(result);
            expect(result.stderr).toContain("--sandbox on");
            expect(existsSync(asked)).toBe(true);
            expect(existsSync(join(root, "run"))).toBe(false);
        } finally {
            cleanup();
        }
    });

    it.skipIf(!sandboxAvailable() || !nodeBin.ok)(
        "refuses a sandboxed run root inside a kept path before claiming it",
        () => {
            fresh();
            // The repository is kept visible in every sandbox, so a run root inside it is refused.
            const out = join(REPO_ROOT, "target", `ab-eval-test-${process.pid}`);
            const result = run(root, ["--arms", "pi-off", "--sandbox", "on"], {
                out,
                path: `${nodeBin.ok ? nodeBin.root : ""}:/usr/bin:/bin`,
            });
            try {
                expectRefusal(result);
                expect(result.stderr).toContain("inside");
                expect(existsSync(out)).toBe(false);
            } finally {
                rmSync(out, { recursive: true, force: true });
                cleanup();
            }
        },
    );

    it.skipIf(!sandboxAvailable() || !nodeBin.ok)(
        "refuses a sandboxed run root the launcher cannot name before claiming it",
        () => {
            fresh();
            // The sandbox script takes its paths unquoted, so a space in the run root is refused.
            const out = join(root, "with space", "run");
            const result = run(root, ["--arms", "pi-off", "--sandbox", "on"], {
                out,
                path: `${nodeBin.ok ? nodeBin.root : ""}:/usr/bin:/bin`,
            });
            try {
                expectRefusal(result);
                expect(result.stderr).toContain("sandbox path");
                expect(existsSync(out)).toBe(false);
            } finally {
                cleanup();
            }
        },
    );

    it.skipIf(!sandboxAvailable() || !nodeBin.ok)(
        "refuses a sandboxed run root whose given path the launcher cannot name",
        () => {
            fresh();
            // The given path has a space; its resolved form is plain, and the arms use the given one.
            mkdirSync(join(root, "plain"));
            symlinkSync(join(root, "plain"), join(root, "with space"));
            const out = join(root, "with space", "run");
            const result = run(root, ["--arms", "pi-off", "--sandbox", "on"], {
                out,
                path: `${nodeBin.ok ? nodeBin.root : ""}:/usr/bin:/bin`,
            });
            try {
                expectRefusal(result);
                expect(result.stderr).toContain("sandbox path");
                expect(existsSync(join(root, "plain", "run"))).toBe(false);
            } finally {
                cleanup();
            }
        },
    );

    it("refuses a missing host fixture before claiming the run directory", () => {
        const result = run(fresh(), [
            "--arms",
            "pi-on",
            "--sandbox",
            "off",
            "--fixture-bin",
            join(root, "no-such-fixture"),
        ]);
        try {
            expectRefusal(result);
            expect(result.stderr).toContain("direct_host_fixture");
            expect(existsSync(join(root, "run"))).toBe(false);
        } finally {
            cleanup();
        }
    });
});

describe("what the commands say of themselves", () => {
    const PACKAGE = join(import.meta.dir, "..");

    /** Runs a script of the package with a PATH whose programs only write down that they were started. */
    function packaged(root: string, script: string, args: string[]) {
        const bin = join(root, "bin");
        const started = join(root, "started");
        const temp = join(root, "tmp");
        for (const dir of [bin, temp]) mkdirSync(dir, { recursive: true });
        writeFileSync(started, "");
        const note = `#!/bin/sh\necho "\${0##*/}" >> ${shellQuote(started)}\nexit 1\n`;
        for (const name of ["sudo", "git", "npm", "node", "opencode", "cargo", "tsc", "rm"])
            writeFileSync(join(bin, name), note, { mode: 0o755 });
        if (!existsSync(join(bin, "bun"))) symlinkSync(process.execPath, join(bin, "bun"));
        // The launcher looks for `sudo` on a PATH of its own.
        const preload = join(root, "launcher.ts");
        const sandbox = JSON.stringify(join(PACKAGE, "src/ab-eval/sandbox.ts"));
        writeFileSync(
            preload,
            `import { launcher } from ${sandbox}; launcher.path = ${JSON.stringify(bin)};`,
        );
        const command = ["run", "--silent", "--cwd", PACKAGE, script, ...args];
        const { status, stdout } = spawnSync(process.execPath, command, {
            encoding: "utf8",
            env: {
                ...offline(),
                ...{ HOME: root, PATH: bin, TMPDIR: temp },
                BUN_OPTIONS: `--preload=${preload}`,
            },
            timeout: 60_000,
        });
        const made = readdirSync(temp).filter((name) => name.startsWith("ab-eval"));
        return { status, stdout, made, started: readFileSync(started, "utf8") };
    }

    it("answers --help and --plan of each package script, and starts nothing for them", () => {
        const root = mkdtempSync(join(tmpdir(), "ab-eval-says-"));
        try {
            // The help is the answer behind a run directory as well, and reads nothing of it.
            const asks: [script: string, ...args: string[]][] = [
                ["eval:ab", "--help"],
                ["eval:ab", "--plan"],
                ["eval:ab:report", "--help"],
                ["eval:ab:sweep", "--help"],
                ["eval:ab:report", "/nonexistent/run", "--help"],
                ["eval:ab:sweep", "/nonexistent/run", "--help"],
            ];
            for (const [script, ...args] of asks) {
                const { stdout, ...rest } = packaged(root, script, args);
                expect(rest).toEqual({ status: 0, made: [], started: "" });
                const says = args.includes("--plan") ? "arms: pi-on, pi-off" : script;
                expect(stdout).toContain(says);
            }
            // The same PATH does tell of a run's first program, which looks for a sandbox.
            const run = packaged(root, "eval:ab", ["--arms", "pi-off"]);
            expect(run.started).toStartWith("sudo\n");
            expect(run.status).not.toBe(0);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("names in the usage each flag that parseArgs takes, and no other one", async () => {
        const accepted: Record<string, string> = {
            tier: "s",
            seed: "9",
            arms: "oc-keyed",
            out: "/invented/run",
            "pace-ms": "1",
            "session-gap-ms": "1",
            "fixture-bin": "/invented/fixture",
            sandbox: "off",
            "stall-at": "0:1",
            "stall-ms": "1",
            "enforce-window": "off",
            "project-size": "large",
        };
        const heard = heardConsole();
        try {
            expect(await main(["--tier", "none", "--help"])).toBe(0);
        } finally {
            heard.restore();
        }
        const usage = heard.lines.join("\n");
        const named = [...usage.matchAll(/^ +--([a-z-]+) <(.*)>, default: (.*)$/gm)];
        expect(named.map(([, name]) => name).sort()).toEqual(Object.keys(accepted).sort());
        expect(usage).toContain("--plan");
        // Each one changes what is asked for, so none is taken and dropped.
        const asked = (...argv: string[]) => ({ ...parseArgs(argv), out: "" });
        for (const [name, value] of Object.entries(accepted))
            expect(asked(`--${name}`, value)).not.toEqual(asked());
        expect(asked()).toMatchObject({
            ...{ tier: "xs", seed: 7, paceMs: 1_500, sessionGapMs: 30_000, stallMs: 6_000 },
            ...{ sandbox: "auto", enforceWindow: true, projectSize: "small", linkLatest: true },
            fixtureBin: join(REPO_ROOT, "target/release/examples/direct_host_fixture"),
        });
        // A run in a directory of the user's own moves no link to the newest run.
        expect(asked("--out", "/invented/run").linkLatest).toBe(false);
        // The default that the usage prints is the one that holds. Two of them are said in words.
        for (const [, name = "", , fallback = ""] of named)
            if (name !== "out" && name !== "stall-at")
                expect(asked(`--${name}`, fallback)).toEqual(asked());
        // A flag that takes one word of a list names each word: the one given above, which is no default, is among them,
        // and each of them is taken.
        for (const [, name = "", values = ""] of named) {
            if (!["tier", "sandbox", "enforce-window", "project-size"].includes(name)) continue;
            expect(values.split("|")).toContain(accepted[name]);
            for (const value of values.split("|")) parseArgs([`--${name}`, value]);
        }
    });

    it.each([
        "--tier",
        "--arms",
    ])("plans nothing for a name that %s does not list, one of every object's among them", async (flag) => {
        const heard = heardConsole();
        try {
            await expect(main(["--plan", flag, "constructor"])).rejects.toThrow('"constructor"');
            expect(heard.lines).toEqual([]);
        } finally {
            heard.restore();
        }
    });

    it("plans a tier and seed by the world's own counts, and claims no directory", async () => {
        const root = mkdtempSync(join(tmpdir(), "ab-eval-plan-"));
        const out = join(root, "run");
        const heard = heardConsole();
        const never = () => {
            throw new Error("a plan starts nothing");
        };
        TIERS.invented = { name: "invented", sessions: 3, turnsPerSession: 31, factsPerSession: 2 };
        try {
            const args = ["--tier", "invented", "--seed", "11", "--arms", "oc-off,pi-on"];
            const given = { upstream: never, makeArm: never, build: never };
            expect(await main(["--plan", ...args, "--out", out], given)).toBe(0);
            let turns = 0;
            let probes = 0;
            const { sessions } = buildWorld(11, "invented");
            for (const session of sessions)
                for (const turn of session.turns) {
                    turns++;
                    if (turn.probe) probes++;
                }
            const [size, turnsLine, armsLine, ...needs] = heard.lines.join("\n").split("\n");
            const counts = `${size} ${turnsLine}`.match(/\d+/g);
            expect(armsLine).toEndWith("oc-off, pi-on");
            // What the run needs is what the usage says.
            expect(await main(["--help"])).toBe(0);
            expect(needs.length).toBeGreaterThan(1);
            expect(heard.lines.at(-1)).toContain(needs.join("\n"));
            expect(counts?.map(Number)).toEqual([11, sessions.length, turns, probes]);
            expect(probes).toBeGreaterThan(0);
            expect(existsSync(out)).toBe(false);
        } finally {
            delete TIERS.invented;
            heard.restore();
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("plans for the arms it is given what those arms need", async () => {
        /** The lines of what a run of `arms` needs, as its plan prints them. */
        const neededBy = async (...arms: string[]) => {
            const heard = heardConsole();
            try {
                expect(await main(["--plan", "--arms", arms.join()])).toBe(0);
            } finally {
                heard.restore();
            }
            const lines = heard.lines.join("\n").split("\n");
            return lines.slice(lines.indexOf("It needs:") + 1);
        };
        const every = await neededBy("pi-on", "pi-off", "oc-on", "oc-off");
        // What the other harness and Eidnara bring into a run: its program, the daemon's fixture and the addon.
        const brought = ["`opencode`", "direct_host_fixture", "shm-native"];
        const names = (lines: string[], word: string) => lines.some((line) => line.includes(word));
        const shared = every.filter((line) => !brought.some((word) => line.includes(word)));
        expect(every).toHaveLength(shared.length + brought.length);
        expect(every[0]).toBe("- `opencode` 1.19.6 and the pinned `node` on PATH");
        const pi = await neededBy("pi-off");
        expect(brought.filter((word) => names(pi, word))).toEqual([]);
        expect(pi).toEqual(["- the pinned `node` on PATH", ...shared]);
        const opencode = await neededBy("oc-off");
        expect(opencode).toEqual(["- `opencode` 1.19.6 on PATH", ...shared]);
        // An arm with Eidnara runs both harnesses' closures beside its daemon.
        expect(await neededBy("oc-on")).toEqual(every);
    });
});

/**
 * A harness of the test with a daemon of the test beside it where its means is Eidnara: each prompt has one capture call
 * read it, and memory holds the prompts whose capture was answered.
 */
class EndArm extends PlantedArm {
    /** The probes without an answer: the first breaks off in an error, and the second ends blank. */
    silent: readonly string[] = [];
    breaksAt: string | undefined;
    /** The daemon's answer to a read of memory, in the place of what is stored. */
    read: object | undefined;
    private readonly stored: string[] = [];
    async start(): Promise<void> {
        await this.main.start();
        await this.closure.start();
        if (this.spec.memory !== "eidnara") return;
        const row = (summary: string) => ({
            object: { domain_id: "memory" },
            decision: { payload: { summary } },
        });
        this.host = {
            primaryStatus: async () => ({}),
            contextRequest: async (_: unknown, { project_root }: Record<string, unknown>) =>
                this.read ?? {
                    rows: project_root === this.ctx.workdir ? this.stored.map(row) : [],
                },
            hostLog: () => "",
            stop: async () => {},
        } as unknown as Arm["host"];
    }
    async prompt(user: string): Promise<PromptResult> {
        if (user === this.breaksAt) {
            rmSync(join(this.ctx.root, "../../options.json"));
            throw new Error("the harness wrote: a sentence of the session");
        }
        if (this.silent.includes(user))
            return user === "probe 1"
                ? { answer: "41877", ms: 1, error: "invented" }
                : { answer: " \n", ms: 1 };
        const result = await super.prompt(user);
        if (!this.host) return result;
        const messages = [{ role: "user", content: [{ text: `capture ${user}` }] }];
        const capture = await fetch(`${this.closure.http1Url}/model/x/converse-stream`, {
            method: "POST",
            body: JSON.stringify({ messages }),
        });
        await capture.arrayBuffer();
        if (capture.ok) this.stored.push(user);
        return result;
    }
    hostPid(): number | undefined {
        return process.pid;
    }
}

describe("a run of eval-ab", () => {
    const fact: Fact = {
        id: "invented",
        kind: "decision",
        subject: "invented port",
        answer: "41877",
        statedSession: 0,
        statedTurn: 0,
    };
    const probes = ["probe 1", "probe 2"];
    const world: World = {
        seed: 0,
        tier: "invented",
        files: { "README.md": "# An invented project\n" },
        facts: [fact],
        sessions: [
            {
                index: 0,
                title: "session 0",
                turns: ["stated", ...probes].map((user, index): Turn => {
                    if (index === 0)
                        return { index, kind: "fact", user, steps: [], factIds: [fact.id] };
                    const probe = { factId: fact.id, scope: "in_session" as const };
                    return { index, kind: "probe", user, steps: [], factIds: [fact.id], probe };
                }),
            },
        ],
    };

    /** Lives the invented world in `arms` and says how the run ended, what it printed, and what it built and made. */
    async function ended(
        arms: string[],
        upstream: Upstream,
        given: {
            mute?: string;
            silent?: readonly string[];
            broken?: string;
            unmade?: string;
            read?: object;
        } = {},
    ) {
        const { mute, silent = probes, broken, read } = given;
        const root = mkdtempSync(join(tmpdir(), "ab-eval-end-"));
        const out = join(root, "run");
        const args = ["--arms", arms.join(), "--out", out, "--pace-ms", "0"];
        const { plan: _, ...asked } = parseArgs([...args, "--session-gap-ms", "0"]);
        const made: string[] = [];
        /** The models that the run itself asked, and those of them that it asked ahead of the first arm. */
        const askedByRun: unknown[] = [];
        const askedFirst: unknown[] = [];
        const own: Upstream = (command, sent) => {
            askedByRun.push(command.input.modelId);
            if (!made.some((step) => arms.includes(step))) askedFirst.push(command.input.modelId);
            return upstream(command, sent);
        };
        const heard = heardConsole();
        try {
            const status = await runArms({ ...asked, sandbox: false }, world, {
                upstream: own,
                build: () => void made.push("build"),
                makeArm: (spec, context) => {
                    made.push(spec.name);
                    if (spec.name === given.unmade) throw new Error("the arm was not made");
                    // The run hands its provider on to the arm. The arm's gateways forward past the count above, which
                    // is of the run's own requests.
                    expect(context.upstream).toBe(own);
                    const arm = new EndArm(spec, { ...context, upstream });
                    if (spec.name === mute) arm.silent = silent;
                    arm.read = read;
                    if (spec.name === broken) arm.breaksAt = "probe 2";
                    return arm;
                },
            });
            const rows = arms.map((arm) =>
                readJsonl<{ answer?: string }>(join(out, "results", arm, "turns.jsonl")),
            );
            const turns = rows.map((of) => of.length);
            const answers = rows.flat().map(({ answer }) => answer);
            const done = arms.filter((arm) => existsSync(join(out, "results", arm, "done.json")));
            const claimed = existsSync(out);
            const { lines } = heard;
            return { status, askedByRun, askedFirst, made, turns, answers, done, claimed, lines };
        } finally {
            heard.restore();
            rmSync(root, { recursive: true, force: true });
        }
    }

    const halted: Upstream = async () => ({
        stream: (async function* () {
            yield { messageStart: { role: "assistant" } };
        })(),
    });
    const refusing: Upstream = async () => {
        throw new Error("an invented\nrefusal.");
    };

    it.each([
        ["refuses in a sentence of two lines", refusing, "an invented refusal"],
        ["breaks its answer off", halted, `the model ${MODEL} does not answer`],
        ["rejects with nothing", () => Promise.reject(), "undefined"],
    ])("starts no arm where the provider %s, and says so in one line", async (_name, upstream, cause) => {
        // A region of the test's own: the line names the one that the environment gives.
        const region = process.env.AWS_REGION;
        process.env.AWS_REGION = "xx-invented-1";
        try {
            const run = await ended(["pi-off", "oc-on"], upstream);
            expect(run).toMatchObject({ status: 1, askedFirst: [MODEL], made: [], claimed: false });
            expect(run.lines).toEqual([
                `eval:ab: Amazon Bedrock in xx-invented-1 gave no answer for ${MODEL}: ${cause}. No arm was started.`,
            ]);
        } finally {
            if (region === undefined) delete process.env.AWS_REGION;
            else process.env.AWS_REGION = region;
        }
    });

    it("refuses an --out that an earlier run used, ahead of the request and of the builds", async () => {
        const root = mkdtempSync(join(tmpdir(), "ab-eval-used-"));
        const out = join(root, "run");
        mkdirSync(out);
        writeFileSync(join(out, "earlier.txt"), "");
        const { plan: _, ...asked } = parseArgs(["--arms", "pi-off", "--out", out]);
        const called: string[] = [];
        const heard = heardConsole();
        try {
            const run = runArms({ ...asked, sandbox: false }, world, {
                upstream: (command, sent) => {
                    called.push("request");
                    return model(command, sent);
                },
                build: () => void called.push("build"),
                makeArm: (spec) => {
                    called.push(spec.name);
                    throw new Error("no arm starts in a used directory");
                },
            });
            await expect(run).rejects.toThrow("already holds an earlier run");
            expect(called).toEqual([]);
            expect(readdirSync(out)).toEqual(["earlier.txt"]);
        } finally {
            heard.restore();
            rmSync(root, { recursive: true, force: true });
        }
    });

    const noneOf = (arm: string) => `${arm}: 2 of 2 probes got no answer`;
    const oneOf = "oc-off: 1 of 2 probes got no answer";
    const noMemory = "pi-on: Eidnara stored no memory";
    /** Answers every call but the captures, as a provider that refuses the product's own model does. */
    const noCapture: Upstream = async (command, sent) => {
        if (JSON.stringify(command.input).includes("capture "))
            throw Object.assign(new Error("refused"), { $metadata: { httpStatusCode: 400 } });
        return model(command, sent);
    };

    it.each([
        ["was whole", model, {}, 0, []],
        ["left probes without an answer", model, { mute: "pi-on" }, 1, [noneOf("pi-on")]],
        ["left a harness alone without one", model, { mute: "oc-off" }, 1, [noneOf("oc-off")]],
        ["left one probe of two", model, { mute: "oc-off", silent: ["probe 2"] }, 1, [oneOf]],
        ["stored no memory", noCapture, {}, 1, [noMemory]],
        ["did neither", noCapture, { mute: "pi-on" }, 1, [noneOf("pi-on"), noMemory]],
    ] as const)("ends by whether each arm was whole, where one %s", async (_name, upstream, given, status, last) => {
        const run = await ended(["pi-on", "oc-off"], upstream, given);
        const made = ["build", "pi-on", "oc-off"];
        expect(run).toMatchObject({ status, askedFirst: [MODEL], made, turns: [3, 3] });
        // One request of the run's own, from its first line to its last.
        expect(run.askedByRun).toEqual([MODEL]);
        // Each arm's results stay, also those of the arm that was not whole.
        expect(run.done).toEqual(["pi-on", "oc-off"]);
        // What a silent probe gave stands in its row as it came.
        expect(run.answers.includes(" \n")).toBe("mute" in given);
        const lines = run.lines.slice(run.lines.indexOf("oc-off: fulfilled") + 1);
        expect(lines).toEqual([...last]);
    });

    it("counts a work turn that got no answer among no probes, and ends whole", async () => {
        const run = await ended(["oc-off"], model, { mute: "oc-off", silent: ["stated"] });
        expect(run).toMatchObject({ status: 0, turns: [3], done: ["oc-off"] });
        expect(run.lines.at(-1)).toBe("oc-off: fulfilled");
    });

    it.each([
        ["memory", 0, "pi-on: fulfilled"],
        ["another", 1, "pi-on: rejected"],
    ])("reads a page that was cut by its rows of the domain %s, and ends at status %i", async (domain_id, status, last) => {
        const row = { object: { domain_id }, decision: { payload: { summary: "invented" } } };
        const run = await ended(["pi-on"], model, { read: { rows: [row], truncated: true } });
        expect(run).toMatchObject({ status, turns: [3], done: ["pi-on"] });
        expect(run.lines.at(-1)).toBe(last);
    });

    it("gives the reason of an arm that failed ahead of its start, and still names what the other arm lacks", async () => {
        const run = await ended(["pi-off", "oc-on"], noCapture, { unmade: "pi-off" });
        expect(run).toMatchObject({ status: 1, turns: [0, 3], done: ["oc-on"] });
        expect(run.lines).toContain("pi-off failed: Error: the arm was not made");
        const last = ["pi-off: rejected", "oc-on: fulfilled", "oc-on: Eidnara stored no memory"];
        expect(run.lines.slice(-3)).toEqual(last);
    });

    it("fails an arm whose memory was not read, and leaves its results whole", async () => {
        const read = { state: { kind: "unavailable", reason: "store_busy" } };
        const run = await ended(["pi-on"], model, { read });
        expect(run).toMatchObject({ status: 1, turns: [3], done: ["pi-on"] });
        expect(run.lines.at(-1)).toBe("pi-on: rejected");
        expect(run.lines.join("\n")).toMatch(/^pi-on failed: .*store_busy/m);
    });

    it("ends nonzero when an arm fails, names it last without the session's text, and keeps the other arm's results", async () => {
        const run = await ended(["pi-off", "oc-on"], model, { broken: "pi-off" });
        expect(run).toMatchObject({ status: 1, turns: [2, 3], done: ["oc-on"] });
        const cause = "pi-off failed: Error: the harness wrote: a sentence of the session";
        expect(run.lines).toContain(cause);
        // The options stand ahead of them, also where the arm took the file away.
        expect(run.lines.at(-3)).toContain('"tier": "xs"');
        expect(run.lines.slice(-2)).toEqual(["pi-off: rejected", "oc-on: fulfilled"]);
    });

    it.skipIf(!nodeBin.ok)(
        "goes on without isolation where sudo cannot make the namespaces, and says so first and in options.json",
        async () => {
            const root = mkdtempSync(join(tmpdir(), "ab-eval-open-"));
            const out = join(root, "run");
            const refused = join(root, "refused");
            const sudo = `#!/bin/sh\necho >> ${shellQuote(refused)}\nexit 1\n`;
            writeFileSync(join(root, "sudo"), sudo, { mode: 0o755 });
            const { path } = launcher;
            const heard = heardConsole();
            TIERS.invented = {
                name: "invented",
                sessions: 1,
                turnsPerSession: 12,
                factsPerSession: 1,
            };
            try {
                launcher.path = root;
                const args = ["--tier", "invented", "--arms", "pi-off", "--out", out];
                const status = await main([...args, "--pace-ms", "0", "--session-gap-ms", "0"], {
                    upstream: model,
                    build: () => {},
                    makeArm: (spec, context) => new EndArm(spec, context),
                });
                expect(status).toBe(0);
                expect(existsSync(refused)).toBe(true);
                expect(heard.lines[0]).toContain("unsandboxed");
                const options = JSON.parse(readFileSync(join(out, "options.json"), "utf8"));
                expect(options.sandbox).toBe(false);
            } finally {
                launcher.path = path;
                delete TIERS.invented;
                heard.restore();
                rmSync(root, { recursive: true, force: true });
            }
        },
    );
});

describe("eval-ab-report", () => {
    it("lists each arm's scripted turns under what the total prices, and gives them no price", () => {
        const root = mkdtempSync(join(tmpdir(), "ab-eval-report-"));
        try {
            const call = { role: "main", caller: "main", status: 200, ms: 1, inputTokens: 25_000 };
            const spent = { outputTokens: 0, cacheReadTokens: 0, cacheWriteTokens: 0 };
            const forwarded = { ...call, ...spent, estimatedInputTokens: 26_000 };
            const scripted = (estimatedInputTokens: number) => {
                const none = { inputTokens: 0, estimatedInputTokens };
                return { ...forwarded, ...none, caller: "main_scripted" };
            };
            const capture = { ...forwarded, caller: "memory_capture", inputTokens: 0 };
            const calls = {
                "oc-off": [forwarded],
                "pi-off": [scripted(1_000_000), forwarded, scripted(234_567), capture],
            };
            const arms = Object.keys(calls);
            const world = { sessions: [{ turns: [{}] }] };
            writeFileSync(join(root, "world.json"), JSON.stringify(world));
            writeFileSync(join(root, "options.json"), JSON.stringify({ arms }));
            for (const [name, made] of Object.entries(calls)) {
                const arm = join(root, "results", name);
                mkdirSync(arm, { recursive: true });
                writeFileSync(join(arm, "turns.jsonl"), '{"kind":"filler","ms":1}\n');
                const lines = made.map((of) => `${JSON.stringify(of)}\n`).join("");
                writeFileSync(join(arm, "calls.jsonl"), lines);
                writeFileSync(join(arm, "done.json"), "{}");
            }
            const { status, stdout } = spawnSync(process.execPath, [REPORT, root], {
                encoding: "utf8",
                timeout: 60_000,
            });
            expect(status).toBe(0);
            // 25,000 input tokens at 4 USD a million. The scripted calls add nothing to the total, and neither does the
            // capture, a forwarded call that was cut off ahead of its usage.
            const lines = stdout.split("\n");
            const total = lines.indexOf("| pi-off | TOTAL | | | | | | 0.10 | | | |");
            expect(total).toBeGreaterThan(0);
            const behind = lines.slice(total + 1).filter((line) => line !== "");
            expect(behind[0]).toStartWith("`TOTAL` prices");
            expect(behind[1]).toStartWith("## Scripted turns");
            expect(stdout).not.toContain("main_scripted");
            expect(behind.slice(4, 6)).toEqual(["| oc-off | 0 | 0 |", "| pi-off | 2 | 1234567 |"]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("counts the probes of an arm that all failed as misses, and ends at status 0", () => {
        const root = mkdtempSync(join(tmpdir(), "ab-eval-report-"));
        try {
            const probe = { kind: "probe", factId: "decision:1", factKind: "decision" };
            const at = { session: 0, scope: "in_session", ms: 5, error: "invented refusal" };
            const failed = [0, 1, 2].map((turn) => ({ ...probe, ...at, turn, grade: "failed" }));
            const arm = join(root, "results/pi-off");
            mkdirSync(arm, { recursive: true });
            const sessions = [{ turns: failed.map(() => ({})) }];
            writeFileSync(join(root, "world.json"), JSON.stringify({ sessions }));
            writeFileSync(join(root, "options.json"), JSON.stringify({ arms: ["pi-off"] }));
            const rows = failed.map((row) => `${JSON.stringify(row)}\n`).join("");
            writeFileSync(join(arm, "turns.jsonl"), rows);
            writeFileSync(join(arm, "done.json"), "{}");
            const result = spawnSync(process.execPath, [REPORT, root], {
                encoding: "utf8",
                timeout: 60_000,
            });
            expect(result.status).toBe(0);
            expect(result.stdout).toContain("| ALL | 0/3 (s0 a0 w0 f3) |");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("reports the harness closures' disk beside the other disk columns", () => {
        const root = mkdtempSync(join(tmpdir(), "ab-eval-report-"));
        try {
            const arm = join(root, "results/pi-on");
            mkdirSync(arm, { recursive: true });
            writeFileSync(
                join(root, "options.json"),
                JSON.stringify({ arms: ["pi-on"], model: "made/model-a" }),
            );
            writeFileSync(
                join(root, "world.json"),
                JSON.stringify({ sessions: [{ turns: [{}] }] }),
            );
            writeFileSync(
                join(arm, "turns.jsonl"),
                `${JSON.stringify({ arm: "pi-on", kind: "filler", ms: 1 })}\n`,
            );
            writeFileSync(
                join(arm, "sessions.jsonl"),
                `${JSON.stringify({ arm: "pi-on", session: 0, disk: { harness: 1e6, eidnara: 2e6, closures: 300e6 } })}\n`,
            );
            writeFileSync(
                join(arm, "calls.jsonl"),
                `${JSON.stringify({ role: "main", caller: "main", status: 200, ms: 1, inputTokens: 25_000, outputTokens: 2_000, cacheReadTokens: 100_000, cacheWriteTokens: 10_000 })}\n`,
            );
            writeFileSync(join(arm, "done.json"), "{}");
            const result = spawnSync(process.execPath, [REPORT, root], {
                encoding: "utf8",
                timeout: 60_000,
            });
            expect(result.status).toBe(0);
            expect(result.stdout).toContain("Model: made/model-a.");
            expect(result.stdout).toContain("every cache write at the five-minute rate");
            expect(result.stdout).toMatch(/\| pi-on \| main\/main \| 1 \|.*\| 10000 \| 0\.21 \|/);
            const resources = result.stdout.slice(result.stdout.indexOf("## Resources"));
            expect(resources).toContain("closures disk MB");
            expect(resources).toMatch(/\| pi-on \|.*\| 1 \| 2 \| 300 \|/);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("diagnoses pi-onraw misses beside pi-on misses", () => {
        const root = mkdtempSync(join(tmpdir(), "ab-eval-report-"));
        try {
            const arm = join(root, "results/pi-onraw");
            mkdirSync(arm, { recursive: true });
            writeFileSync(join(root, "options.json"), JSON.stringify({ arms: ["pi-onraw"] }));
            writeFileSync(
                join(root, "world.json"),
                JSON.stringify({ sessions: [{ turns: [{}] }] }),
            );
            writeFileSync(
                join(arm, "turns.jsonl"),
                `${JSON.stringify({ arm: "pi-onraw", session: 0, turn: 0, kind: "probe", factId: "decision:1", factKind: "decision", scope: "in_session", grade: "wrong", ms: 5, error: null })}\n`,
            );
            writeFileSync(join(arm, "done.json"), "{}");
            const result = spawnSync(process.execPath, [REPORT, root], {
                encoding: "utf8",
                timeout: 60_000,
            });
            expect(result.status).toBe(0);
            expect(result.stdout).toContain("- pi-onraw decision:1");
            expect(result.stdout).toContain("Model: unrecorded.");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("fails when a requested arm left no results", () => {
        const root = mkdtempSync(join(tmpdir(), "ab-eval-report-"));
        try {
            const arm = join(root, "results/pi-off");
            mkdirSync(arm, { recursive: true });
            writeFileSync(
                join(root, "options.json"),
                JSON.stringify({ arms: ["pi-off", "oc-off"] }),
            );
            writeFileSync(
                join(root, "world.json"),
                JSON.stringify({ sessions: [{ turns: [{}] }] }),
            );
            writeFileSync(
                join(arm, "turns.jsonl"),
                `${JSON.stringify({ arm: "pi-off", kind: "filler", ms: 1 })}\n`,
            );
            writeFileSync(join(arm, "done.json"), "{}");
            const result = spawnSync(process.execPath, [REPORT, root], {
                encoding: "utf8",
                timeout: 60_000,
            });
            expectRefusal(result);
            expect(result.stderr).toContain("oc-off");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("fails on an arm that recorded every turn but did not finish", () => {
        const root = mkdtempSync(join(tmpdir(), "ab-eval-report-"));
        try {
            const arm = join(root, "results/pi-off");
            mkdirSync(arm, { recursive: true });
            writeFileSync(
                join(root, "world.json"),
                JSON.stringify({ sessions: [{ turns: [{}] }] }),
            );
            writeFileSync(join(root, "options.json"), JSON.stringify({ arms: ["pi-off"] }));
            writeFileSync(
                join(arm, "turns.jsonl"),
                `${JSON.stringify({ arm: "pi-off", kind: "filler", ms: 1 })}\n`,
            );
            const result = spawnSync(process.execPath, [REPORT, root], {
                encoding: "utf8",
                timeout: 60_000,
            });
            expectRefusal(result);
            expect(result.stderr).toContain("pi-off");
            expect(result.stderr).toContain("did not finish");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("fails on an arm that recorded fewer turns than the world holds", () => {
        const root = mkdtempSync(join(tmpdir(), "ab-eval-report-"));
        try {
            const arm = join(root, "results/pi-off");
            mkdirSync(arm, { recursive: true });
            writeFileSync(
                join(root, "world.json"),
                JSON.stringify({ sessions: [{ turns: [{}, {}, {}] }, { turns: [{}] }] }),
            );
            writeFileSync(join(root, "options.json"), JSON.stringify({ arms: ["pi-off"] }));
            writeFileSync(
                join(arm, "turns.jsonl"),
                `${JSON.stringify({ arm: "pi-off", kind: "filler", ms: 1 })}\n`,
            );
            const result = spawnSync(process.execPath, [REPORT, root], {
                encoding: "utf8",
                timeout: 60_000,
            });
            expectRefusal(result);
            expect(result.stderr).toContain("pi-off");
            expect(result.stderr).toContain("1/4");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("fails on a malformed record instead of dropping it", () => {
        const root = mkdtempSync(join(tmpdir(), "ab-eval-report-"));
        try {
            const arm = join(root, "results/pi-off");
            mkdirSync(arm, { recursive: true });
            writeFileSync(join(root, "world.json"), JSON.stringify({ sessions: [] }));
            writeFileSync(join(root, "options.json"), JSON.stringify({ arms: ["pi-off"] }));
            writeFileSync(
                join(arm, "turns.jsonl"),
                `${JSON.stringify({ arm: "pi-off", kind: "filler", ms: 1 })}\n{"arm":"pi-off","kind":"pro\n`,
            );
            const result = spawnSync(process.execPath, [REPORT, root], {
                encoding: "utf8",
                timeout: 60_000,
            });
            expectRefusal(result);
            expect(result.stderr).toContain("turns.jsonl:2");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });
});
