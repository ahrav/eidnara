/**
 * An outside seat's test (h109, attack, faults): an OpenCode session at a daemon of another build of the default
 * branch, and across a daemon of another build that takes the first one's place while the session runs.
 *
 * The daemons are `eidnara-host` binaries the file starts and stops under the run's data root
 * (`src/rust-runner/built-host.ts`). OpenCode is the pinned `opencode serve` with this checkout's built plugin
 * bundle and the mock provider; its user tier names the data root's connection file.
 *
 *   EIDNARA_E2E_OTHER_HOST   an `eidnara-host` built from another commit of the default branch, for one:
 *                            git worktree add --detach "$TMPDIR/other" 42fe8162c
 *                            (cd "$TMPDIR/other" && CARGO_TARGET_DIR="$TMPDIR/other-target" \
 *                                cargo build --locked -p daemon --bin eidnara-host)
 *   EIDNARA_E2E_OWN_HOST     this checkout's `eidnara-host`; `target/debug/eidnara-host` where unset
 *
 * In every turn the user types one statement. A turn holds where the model's request carries the daemon's
 * transform (its history element) and the daemon queued the typed statement for capture once. `opencode serve`
 * shows no notice, so a turn that does not hold has no second way to hold here; the plugin's log lines of a
 * failed pass are printed with it.
 */
import { afterEach, describe, expect, it } from "bun:test";
import { RustTestHarness } from "../src/rust-harness";
import { BuiltHost, missingBuilds, OTHER_HOST, OWN_HOST } from "../src/rust-runner/built-host";
import { rustPrereqs } from "../src/rust-scenario-support";

const missing = rustPrereqs.ok ? missingBuilds() : rustPrereqs.skipReason;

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
}

const holds = (turn: Turn) => turn.transformed && turn.queued === 1;

describe.skipIf(missing !== undefined)("an OpenCode session at a daemon of another build", () => {
    let h: RustTestHarness<BuiltHost> | undefined;

    afterEach(async () => {
        await h?.dispose();
        h = undefined;
    });

    /**
     * Two turns at the daemon of `first` and, where `second` is given, two more once the daemon of `second` has
     * taken its place. Returns the turns and what the plugin's log says of a failed pass.
     */
    async function session(
        first: string,
        second: string | undefined,
    ): Promise<{ turns: Turn[]; failures: string[] }> {
        h = await RustTestHarness.createWithHost(
            {
                mockDefault: {
                    text: "Noted.",
                    usage: {
                        input_tokens: 100,
                        output_tokens: 10,
                        cache_creation_input_tokens: 100,
                    },
                },
                eidnaraConfig: {
                    memory: {
                        enabled: true,
                        auto_capture: true,
                        auto_search: { enabled: false },
                        git_commit_indexing: { enabled: false },
                    },
                },
            },
            async (env) => {
                const host = new BuiltHost(env.dataDir);
                host.start(first);
                return host;
            },
        );
        const harness = h;
        const sessionId = await harness.createSession();
        const turns: Turn[] = [];
        const turn = async (statement: string) => {
            await harness.sendPrompt(sessionId, statement, { timeoutMs: 120_000 });
            // The newest request that holds the statement is the turn's own; a title request holds it too, in
            // another form, and carries no transform either way.
            const own = harness
                .requests()
                .filter((request) => JSON.stringify(request.body).includes(statement))
                .map((request) => JSON.stringify(request.body));
            // Capture waits for the session's name and is written behind the pass.
            const deadline = Date.now() + 15_000;
            while (Date.now() < deadline && harness.host.queued(sessionId, statement) === 0)
                await Bun.sleep(100);
            turns.push({
                statement,
                transformed: own.some((body) => body.includes("<session-history>")),
                queued: harness.host.queued(sessionId, statement),
            });
        };
        await turn(STATEMENTS[0] as string);
        await turn(STATEMENTS[1] as string);
        if (second !== undefined) {
            harness.host.end();
            harness.host.start(second);
            await turn(STATEMENTS[2] as string);
            await turn(STATEMENTS[3] as string);
        }
        await Bun.sleep(2_000);
        const failures = harness
            .diagnosticLog()
            .split("\n")
            .filter((line) => line.includes(`[${sessionId}]`))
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
