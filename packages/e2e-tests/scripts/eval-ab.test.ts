import { describe, expect, it, setDefaultTimeout } from "bun:test";
import { spawnSync } from "node:child_process";
import {
    appendFileSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    readlinkSync,
    renameSync,
    rmSync,
    statSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { probeCapabilities } from "@eidnara/shm-native";
import { Arm, armSpec, type PromptResult } from "../src/ab-eval/arms";
import { appendRow, search } from "../src/ab-eval/keyed-log";
import { readJsonl } from "../src/ab-eval/results";
import { sandboxAvailable } from "../src/ab-eval/sandbox";
import type { Turn, World } from "../src/ab-eval/world";
import { pinnedNodeOnPath } from "../src/bedrock-peer/harness-runtime";
import { parseArgs, runArm } from "./eval-ab";

// A test here can wait for its spawned script up to the spawn's own 60 s timeout; under host load
// the spawning tests took up to 7.3 s against 0.8 to 4.7 s, past bun's 5 s default. The file's
// limit sits above the spawn timeout, so the spawn's own timeout ends a stuck script first.
setDefaultTimeout(90_000);

const REPO_ROOT = join(import.meta.dir, "../../..");

const SCRIPT = join(import.meta.dir, "eval-ab.ts");
const REPORT = join(import.meta.dir, "eval-ab-report.ts");

/** The script ran to its own exit and refused: a child that a signal or the spawn timeout ended is no refusal. */
function expectRefusal(result: { signal: NodeJS.Signals | null; status: number | null }) {
    expect(result.signal).toBeNull();
    expect(result.status).not.toBe(0);
}

function run(
    root: string,
    args: string[],
    extra: { path?: string; cwd?: string; out?: string } = {},
) {
    return spawnSync(process.execPath, [SCRIPT, ...args, "--out", extra.out ?? join(root, "run")], {
        encoding: "utf8",
        // Without `opencode` on PATH an OpenCode arm fails as its first session opens.
        env: { ...process.env, FORCE_COLOR: "0", PATH: extra.path ?? "/usr/bin:/bin" },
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

    it.each(["--help", "--plan"])("takes no %s", (flag) => {
        expect(() => parseArgs([flag])).toThrow(`unexpected arguments: ${flag}`);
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

    // Arm-level behavior needs the pinned Node runtime on PATH, which the Pi arm launches.
    const nodeBin = pinnedNodeOnPath();
    it.skipIf(!nodeBin.ok)("exits nonzero when an arm fails, naming the cause", () => {
        fresh();
        // A PATH with `sh` and the pinned `node`, and no `git`, fails the work directory setup.
        const bin = join(root, "bin");
        mkdirSync(bin);
        symlinkSync("/bin/sh", join(bin, "sh"));
        const result = run(root, ["--arms", "pi-off", "--sandbox", "off"], {
            path: `${bin}:${nodeBin.ok ? nodeBin.root : ""}`,
        });
        try {
            expectRefusal(result);
            expect(result.stdout).toMatch(/pi-off: rejected .*git/);
        } finally {
            cleanup();
        }
    });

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

    it("refuses --sandbox on where the sandbox cannot start", () => {
        fresh();
        const bin = join(root, "bin");
        mkdirSync(bin);
        // A sudo that refuses namespace creation, as a restricted container's would.
        writeFileSync(
            join(bin, "sudo"),
            '#!/bin/sh\ncase "$*" in *unshare*) echo "unshare: Operation not permitted" >&2; exit 1;; esac\nexit 0\n',
            { mode: 0o755 },
        );
        const result = run(root, ["--arms", "pi-off", "--sandbox", "on"], {
            path: `${bin}:/usr/bin:/bin`,
        });
        try {
            expectRefusal(result);
            expect(result.stderr).toContain("--sandbox on");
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

describe("eval-ab-report", () => {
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
