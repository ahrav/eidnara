import { afterAll, beforeAll, describe, expect, it, spyOn } from "bun:test";
import {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { shellQuote } from "@eidnara/opencode/shared/shell-quote";
import { requireTrustedAncestors } from "../src/atomic-publish";
import { type Places, POINTS, type Point, type Shown } from "../src/retention-report";
import type { SessionOptions } from "../src/retention-sessions";
import { requireNothingAbove } from "../src/rust-runner/data-root";
import { runSessions } from "./run-retention-scan";

/** What a session's data root adds to `TMPDIR`: `/rs-` and 6, `/opencode-e2e-` and 12, `/data`. */
const ADDED = 41;

/**
 * Why `dir` is none for the cases below, which want what a run would take, short enough for a data root of 82 bytes, and
 * start their stand-ins for the run's programs there.
 */
function unfit(dir: string): string | undefined {
    let own: string | undefined;
    try {
        const real = realpathSync(dir);
        requireTrustedAncestors(real, false);
        requireNothingAbove(real);
        if (`${real}/`.startsWith("/tmp/")) return `${real} lies below /tmp`;
        if (real.length > 30) return `${real} has more than 30 bytes`;
        own = mkdtempSync(join(real, "r-"));
        const standIn = join(own, "stand-in");
        writeFileSync(standIn, "#!/bin/sh\nexit 0\n", { mode: 0o700 });
        return Bun.spawnSync([standIn]).exitCode === 0 ? undefined : `${real} starts no program`;
    } catch (error) {
        return (error as Error).message;
    } finally {
        if (own) rmSync(own, { recursive: true, force: true });
    }
}

/**
 * The directories that a machine gives a run for what it leaves behind, a hosted runner's among them. A person's home is
 * none: the cases make directories that others can write, and a run that is killed leaves them.
 */
const ROOMS = [tmpdir(), process.env.RUNNER_TEMP, process.env.XDG_RUNTIME_DIR].filter(
    (dir, at, all): dir is string => Boolean(dir) && all.indexOf(dir) === at,
);
/** Why each of them is none, or `undefined` for one that is not below `/tmp`, closed to other users, short, and starts a program. */
const FAULTS = ROOMS.map(unfit);
const FOUND = ROOMS[FAULTS.indexOf(undefined)];
const OUTSIDE = FOUND === undefined ? "" : realpathSync(FOUND);
const CAUSE = FAULTS.join("; ");

describe.skipIf(OUTSIDE !== "")("the retention scan's refusals: skip visibility", () => {
    it("prints why it skips, and fails where the run is a gate's own", () => {
        console.log(`[run-retention-scan] SKIPPED: no directory for the cases: ${CAUSE}`);
        expect(process.env.CI ? CAUSE : "").toBe("");
    });
});

describe.skipIf(OUTSIDE === "")("the retention scan's refusals", () => {
    /**
     * Runs the script with programs on its path that only leave a mark. `room` names its `TMPDIR`, below a directory of the
     * test's own.
     */
    function start(room?: (own: string) => string, parent = tmpdir(), mode = 0o700) {
        const own = realpathSync(mkdtempSync(join(parent, "r-")));
        try {
            const mark = join(own, "started");
            for (const name of ["cargo", "node", "npm", "opencode"]) {
                writeFileSync(
                    join(own, name),
                    `#!/bin/sh\necho ${name} >> ${shellQuote(mark)}\nexit 1\n`,
                );
                chmodSync(join(own, name), 0o700);
            }
            // Bun's own `chmod` leaves the sticky bit out.
            expect(Bun.spawnSync(["chmod", mode.toString(8), own]).exitCode).toBe(0);
            const { TMPDIR: _, ...env } = process.env;
            const dir = room?.(own);
            if (dir) mkdirSync(dir, { recursive: true, mode: 0o700 });
            const script = Bun.spawnSync(
                [process.execPath, join(import.meta.dir, "run-retention-scan.ts")],
                { env: { ...env, PATH: own, ...(dir && { TMPDIR: dir }) } },
            );
            return {
                status: script.exitCode,
                said: script.stderr.toString(),
                isStarted: existsSync(mark),
                left: dir ? readdirSync(dir).filter((name) => name.startsWith("rs-")) : [],
            };
        } finally {
            rmSync(own, { recursive: true, force: true });
        }
    }
    const ofLength = (bytes: number) => (own: string) => `${own}/`.padEnd(bytes, "d");
    let target = "";
    beforeAll(() => {
        target = mkdtempSync("/tmp/retention-scan-");
    });
    afterAll(() => rmSync(target, { recursive: true, force: true }));
    const throughALink = (own: string) => {
        symlinkSync(target, join(own, "link"));
        return join(own, "link");
    };
    const below = (name: string) => (own: string) => {
        writeFileSync(join(own, name), "");
        return join(own, "room");
    };

    it.each<[string, Parameters<typeof start>, string]>([
        ["without TMPDIR", [], "TMPDIR must name a directory of the run's own"],
        ["with TMPDIR below /tmp", [(own) => own, "/tmp"], "does not lie below /tmp"],
        ["with a link to a directory there", [throughALink, OUTSIDE], "does not lie below /tmp"],
        [
            "with a data root of 83 bytes",
            [ofLength(83 - ADDED), OUTSIDE],
            "has 83 bytes, over the 82",
        ],
        ...[0o770, 0o1777].map((mode): [string, Parameters<typeof start>, string] => [
            `below a directory of others, mode ${mode.toString(8)}`,
            [(own) => join(own, "room"), OUTSIDE, mode],
            "is writable by others",
        ]),
        ["below AGENTS.md", [below("AGENTS.md"), OUTSIDE], "TMPDIR lies below"],
        ["below opencode.json", [below("opencode.json"), OUTSIDE], "TMPDIR lies below"],
    ])("end it %s before it starts a program", (_name, args, reason) => {
        const { said, ...rest } = start(...args);
        expect(said).toContain(reason);
        expect(rest).toEqual({ status: 1, isStarted: false, left: [] });
    });

    it("let it go on to its first program with a data root of 82 bytes", () => {
        const { said: _, ...rest } = start(ofLength(82 - ADDED), OUTSIDE);
        expect(rest).toEqual({ status: 1, isStarted: true, left: [] });
    });
});

describe("the retention scan's sessions", () => {
    const STORE = "data/eidnara/context/store.db";
    const KERNEL = "data/eidnara/context/kernel";
    /** Where a text that is kept stands behind a stop, as the report asks it of a later answer and of an unlisted tool. */
    const KEPT = [
        `${KERNEL}/artifacts/objects/<object>: bytes: value`,
        `${KERNEL}/artifacts/objects/<object>: name: hex digest`,
        `${KERNEL}/kernel.sqlite: cell evidence_meta.artifact_digest: hex digest`,
        `${STORE}: cell tags.source_bytes: value`,
        ...["content", "p1", "p2"].map(
            (column) => `${STORE}: cell history_segments.${column}: value`,
        ),
    ];
    const places = (product: string[]): Places => ({
        product: { places: product, further: [] },
        harness: ["a session: bytes: value"],
    });
    const at = (point: Point) => {
        const kept = places(point === "behind one turn" ? [] : KEPT);
        const none = places([]);
        const not = { answered: none, added: none, summarized: none };
        return { ...not, repeated: kept, later: kept, logged: kept };
    };
    /** A session with the tool listed that shows no fault. */
    const SOUND: Shown = {
        harness: "Pi",
        isListed: true,
        found: Object.fromEntries(POINTS.map((point) => [point, at(point)])) as Shown["found"],
        isSummarized: false,
        answers: { queued: 1, never: 1 },
        isFirstAnswerQueued: false,
        isNewestAnswerQueued: false,
        hasDigestOf: { result: false, answer: false },
        searched: {
            first: {
                inMemories: [],
                inSummaries: [],
                isMiss: true,
                saysWithheld: true,
                refused: 0,
            },
            every: {
                inMemories: ["listens"],
                inSummaries: ["cobalt", "kettle", "pier"],
                isMiss: false,
                saysWithheld: false,
                refused: 0,
            },
        },
        passedOver: 1,
        isHistoryMarked: true,
    };

    it("run in both harnesses, listed and not, and end the run with 1 where a session shows a fault", async () => {
        const printed = spyOn(console, "log").mockImplementation(() => {});
        try {
            const ran: unknown[] = [];
            const gives = (shown: Shown) => async (options: SessionOptions) => {
                ran.push([options.harness, options.isListed, options.payloadManifest]);
                return shown;
            };
            const each = (manifest?: string) => [
                ["Pi", false, manifest],
                ["Pi", true, manifest],
                ["OpenCode", false, manifest],
                ["OpenCode", true, manifest],
            ];
            expect(await runSessions({ fixtureBin: "/fixture" }, undefined, gives(SOUND))).toBe(0);
            expect(printed.mock.calls.at(-1)).toEqual(["4 sessions, 0 faults"]);
            expect(ran.splice(0)).toEqual(each());
            const faulty = gives({ ...SOUND, isHistoryMarked: false });
            expect(await runSessions({ fixtureBin: "/fixture" }, "/a/manifest.json", faulty)).toBe(
                1,
            );
            expect(printed.mock.calls.at(-1)).toEqual(["8 sessions, 8 faults"]);
            expect(ran).toEqual([...each(), ...each("/a/manifest.json")]);
        } finally {
            printed.mockRestore();
        }
    });
});
