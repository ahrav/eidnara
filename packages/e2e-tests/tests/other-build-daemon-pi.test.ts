/**
 * An outside seat's test (h109, attack, faults): a Pi session at a daemon of another build of the default branch,
 * and across a daemon of another build that takes the first one's place while the session runs.
 *
 * The daemons are `eidnara-host` binaries the file starts and stops under a data root of its own
 * (`src/rust-runner/built-host.ts`). Pi is the pinned Pi RPC process with this checkout's built extension and the
 * mock provider; its user tier names the data root's connection file.
 *
 *   EIDNARA_E2E_OTHER_HOST   an `eidnara-host` built from another commit of the default branch, for one:
 *                            git worktree add --detach "$TMPDIR/other" 42fe8162c
 *                            (cd "$TMPDIR/other" && CARGO_TARGET_DIR="$TMPDIR/other-target" \
 *                                cargo build --locked -p daemon --bin eidnara-host)
 *   EIDNARA_E2E_OWN_HOST     this checkout's `eidnara-host`; `target/debug/eidnara-host` where unset
 *
 * In every turn the user types one statement. A turn holds where the model's request carries the daemon's
 * transform (its first message is the history element, the message that carries the project memory) and the
 * daemon queued the typed statement for capture once, or where Pi showed the user a notice in that turn.
 *
 * What fails on 0f252fe30 with the other build at 42fe8162c: once the older daemon has taken the place of this
 * build's, every pass of the session ends in `unknown frozen-set shape`, the model is sent Pi's own messages, and
 * the user is shown nothing. This build's daemon stores the frozen unit `m0-inventory` in a session's state
 * (`M0_INVENTORY_KEY` in `crates/daemon/src/transform.rs`), which the older build's `valid_m0m1_shape` does not
 * name.
 */
import { afterEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { PiTestHarness } from "../src/pi-harness";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { BuiltHost, missingBuilds, OTHER_HOST, OWN_HOST } from "../src/rust-runner/built-host";

const piPrereqs = detectPiPrereqs();
/** Why Pi cannot run here; the builds are asked for only where it can. */
const piMissing = piPrereqs.ok
    ? undefined
    : (piPrereqs.skipReason ?? "Pi's prerequisites are unmet");
const missing = piMissing ?? missingBuilds();
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";

const STATEMENTS = [
    "Always run the linter before a commit.",
    "Never push to the release branch on a Friday.",
    "Use tabs for indentation in every Makefile.",
    "Keep the changelog in the order of the releases.",
];

interface Turn {
    statement: string;
    /** Whether the model's request carried the daemon's transform: its history element. */
    transformed: boolean;
    /** How often the daemon's capture queue holds the statement as the user's. */
    queued: number;
    /** How many notices Pi showed the user in the turn. */
    notices: number;
}

const holds = (turn: Turn) => (turn.transformed && turn.queued === 1) || turn.notices > 0;

describe.skipIf(missing !== undefined)("a Pi session at a daemon of another build", () => {
    let host: BuiltHost | undefined;
    let h: PiTestHarness | undefined;
    let env: PiIsolatedEnv | undefined;
    let root: string | undefined;

    afterEach(async () => {
        await h?.dispose();
        h = undefined;
        await host?.stop();
        host = undefined;
        if (env) rmSync(env.baseDir, { recursive: true, force: true });
        env = undefined;
        if (root) rmSync(root, { recursive: true, force: true });
        root = undefined;
    });

    /**
     * Two turns at the daemon of `first` and, where `second` is given, two more once the daemon of `second` has
     * taken its place. Returns the turns and what the extension's log says of a failed pass.
     */
    async function session(
        first: string,
        second: string | undefined,
    ): Promise<{ turns: Turn[]; failures: string[] }> {
        root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-other-build-")));
        const dataDir = join(root, "data");
        mkdirSync(dataDir, { mode: 0o700 });
        host = new BuiltHost(dataDir);
        host.start(first);
        env = createPiIsolatedEnv();
        h = await PiTestHarness.create({
            env,
            eidnaraConfig: {
                host: { connection_file: host.connectionFile },
                memory: {
                    enabled: true,
                    auto_capture: true,
                    auto_search: { enabled: false },
                    git_commit_indexing: { enabled: false },
                },
            },
            mockDefault: {
                text: "Noted.",
                usage: { input_tokens: 100, output_tokens: 10, cache_creation_input_tokens: 100 },
            },
        });
        const sessionId = (await h.getState()).sessionId;
        if (typeof sessionId !== "string") throw new Error("Pi reported no session id");
        const turns: Turn[] = [];
        const turn = async (statement: string) => {
            if (!h || !host) throw new Error("no session");
            const result = await h.sendPrompt(statement, { timeoutMs: 120_000 });
            expect(result.assistantText).toBe("Noted.");
            // The queue is written behind the pass; a statement no daemon queued is read as 0 at the wait's end.
            const deadline = Date.now() + 5_000;
            while (Date.now() < deadline && host.queued(sessionId, statement) === 0)
                await Bun.sleep(100);
            turns.push({
                statement,
                transformed: JSON.stringify(h.mock.requests().at(-1)?.body ?? {}).includes(
                    "<session-history>",
                ),
                queued: host.queued(sessionId, statement),
                notices: result.events.filter(
                    (event) => event.type === "extension_ui_request" && event.method === "notify",
                ).length,
            });
        };
        await turn(STATEMENTS[0] as string);
        await turn(STATEMENTS[1] as string);
        if (second !== undefined) {
            host.end();
            host.start(second);
            await turn(STATEMENTS[2] as string);
            await turn(STATEMENTS[3] as string);
        }
        // The extension's log is written behind the turn; its lines of a failed pass say why a turn was not
        // transformed.
        await Bun.sleep(2_000);
        let log = "";
        try {
            log = readFileSync(join(env.baseDir, "eidnara.log"), "utf8");
        } catch {}
        const failures = log
            .split("\n")
            .filter((line) => line.includes("rust transform failed"))
            .map((line) => line.slice(line.indexOf("rust transform failed"), 220));
        return { turns, failures };
    }

    it("the control: at this build's daemon, and across a second start of it, every turn holds", async () => {
        const { turns } = await session(OWN_HOST, OWN_HOST);
        expect(turns.map((turn) => [turn.transformed, turn.queued])).toEqual(
            turns.map(() => [true, 1]),
        );
    }, 600_000);

    it("at a daemon of another build every turn holds", async () => {
        const { turns, failures } = await session(OTHER_HOST as string, undefined);
        expect({ failed: turns.filter((turn) => !holds(turn)), failures }).toEqual({
            failed: [],
            failures: [],
        });
    }, 600_000);

    it("across this build's daemon taking the place of another build's every turn holds", async () => {
        const { turns, failures } = await session(OTHER_HOST as string, OWN_HOST);
        expect({ failed: turns.filter((turn) => !holds(turn)), failures }).toEqual({
            failed: [],
            failures: [],
        });
    }, 600_000);

    it("across another build's daemon taking the place of this build's every turn holds", async () => {
        const { turns, failures } = await session(OWN_HOST, OTHER_HOST as string);
        expect({ failed: turns.filter((turn) => !holds(turn)), failures }).toEqual({
            failed: [],
            failures: [],
        });
    }, 600_000);
});

// A run that names no other build skips, whatever `EIDNARA_E2E_REQUIRE_PI` says: the variable speaks for Pi alone.
describe.skipIf(piMissing === undefined || !PI_REQUIRED)(
    "the other-build prerequisites of Pi",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
            expect(piMissing ?? "present").toBe("present");
        });
    },
);
