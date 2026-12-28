/**
 * A whole session in a Pi that this check does not choose, up to a stored summary. The user has installed that Pi in some
 * way of their own, as with Pi's own installer, and its files are where that way lays them. The daemon makes its summaries
 * with a copy of a Pi whose release and files the lock names, so it is the check of whether somebody who follows Pi's
 * README gets any.
 *
 * - The given Pi, where the lock names its release: the daemon copies that very one, and the session is folded.
 * - A Pi of a release that no lock names, behind one short session with a pinned one: the session is folded by the copy
 *   from before.
 * - The control, that Pi alone: no summary is made in as many turns, and the plugin's log says why.
 *
 * Where the lock names the given release, the other two take its files with another version in its `package.json`, so
 * they stand for the next release of Pi.
 *
 * Each call to a model, of Pi and of the daemon's copy, goes to a peer on loopback that answers as Bedrock does. What is
 * stored is read from the daemon's file, as in the check of an open session over an update.
 *
 * `EIDNARA_E2E_UPDATE_TO` names the install of the release: the directory in which `npm install` of its tarballs ran.
 * `EIDNARA_E2E_PI_CLI` is any file of the given Pi's package, as the target of its `pi`. `EIDNARA_E2E_PI_ONCE` is one of
 * the pinned Pi's; without it the check installs one with npm. Both run under the pinned Node.js on PATH.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import {
    ensurePiInstall,
    piClosureEntrypoint,
    pinnedNodeOnPath,
} from "../src/bedrock-peer/harness-runtime";
import { CREDENTIALS, isolateProviderEnv, served, waitFor } from "../src/bedrock-peer/scenario";
import { BedrockPeer } from "../src/bedrock-peer/server";
import { asAnotherRelease, type GivenPi, lockedPiDigest, piAt } from "../src/given-pi";
import { Install, missingPackages, piUser, Store, type Terminal } from "../src/installed-update";
import { foldedIn, numbered, numberedAnswer } from "../src/numbered-talk";
import { requestsFor } from "../src/standing-rules";

const RELEASE = process.env.EIDNARA_E2E_UPDATE_TO ?? "";
const GIVEN = process.env.EIDNARA_E2E_PI_CLI ?? "";
const ONCE = process.env.EIDNARA_E2E_PI_ONCE ?? "";
const active = RELEASE !== "" && GIVEN !== "";

const CASE_MS = 1_200_000;
/** A first start copies the payload and the files of Pi before the session has a daemon. */
const START_MS = 300_000;
const BALLAST = "ballast words ".repeat(400);
/** What the model says it was sent: more than 85 percent of the window that Pi's plugin counts with. */
const FULL = 19_600;
/** The turns with a full window. A session that folds needs one or two of them. */
const FULL_TURNS = 12;

/** What a session came to. */
interface Talked {
    /** The text of each summary of the session that the daemon stored. */
    readonly summaries: string[];
    /** The numbers of the messages that the last request showed in a summary. */
    readonly shown: number[];
    readonly fullTurns: number;
    /** The digest of the Pi that the daemon makes its calls with, where it has one. */
    readonly runner: string | undefined;
    /** Whether the plugin has logged that it has no files of a pinned Pi for the daemon, as the release is another one. */
    readonly isWithheld: boolean;
    readonly log: string;
}

interface User {
    readonly peer: BedrockPeer;
    /** Opens `pi` and sends messages until the daemon has one of them. */
    once(pi: GivenPi): Promise<void>;
    /** A session of `pi` until a request shows a summary, or until the turns with a full window are over. */
    talk(pi: GivenPi): Promise<Talked>;
    stopDaemon(): Promise<void>;
}

const OTHER_RELEASE = "pi offers no files of the pinned release: the installed release is not ";

function runnerOf(dataDir: string): string | undefined {
    const copies = join(managedSubtreePath(dataDir), "harness-closures");
    const selected = join(copies, "active-selection.json");
    if (!existsSync(selected)) return undefined;
    return (JSON.parse(readFileSync(selected, "utf8")) as { pi?: string }).pi;
}

/** One user in an empty home, whose packages are those of the release. */
async function withUser(body: (user: User) => Promise<void>): Promise<void> {
    const restoreEnv = isolateProviderEnv();
    const peer = new BedrockPeer(CREDENTIALS);
    peer.says = numberedAnswer;
    const install = new Install();
    let pi: GivenPi | undefined;
    const home = piUser(install, peer, () => pi?.cli ?? "");
    const store = new Store(home.dataDir);
    const stopDaemon = async (): Promise<void> => {
        await install.stopDaemon(home.dataDir);
    };

    const inSession = async <T>(
        of: GivenPi,
        talk: (terminal: Terminal) => Promise<T>,
    ): Promise<T> => {
        pi = of;
        const terminal = await home.open();
        try {
            await waitFor(
                "a daemon",
                async () => {
                    await terminal.prompt("Good morning.");
                    await Bun.sleep(2_000);
                    return store.queue(terminal.sessionId).queued > 0 || undefined;
                },
                START_MS,
                terminal.log,
            );
            return await talk(terminal);
        } finally {
            console.log(
                `[pi-install] Pi ${of.version} told the user: ${JSON.stringify(terminal.told)}`,
            );
            await terminal.close();
        }
    };

    let failed: unknown;
    try {
        await peer.start();
        install.replaceWith(RELEASE);
        await body({
            peer,
            once: (of) => inSession(of, async () => undefined),
            talk: (of) =>
                inSession(of, async (terminal) => {
                    let last = 0;
                    const ask = async (text: string): Promise<number[]> => {
                        const own = last + 1;
                        last += 2;
                        await terminal.prompt(`${numbered(own)}\n\n${text}`);
                        const request = requestsFor(peer, numbered(own)).at(-1);
                        if (!request)
                            throw new Error(`no request held message ${own}\n${terminal.log()}`);
                        return foldedIn(request.request?.messages ?? "");
                    };
                    const summaries = () => store.summaries(terminal.sessionId);
                    peer.conversationInputTokens = 3_000;
                    for (let turn = 1; turn <= 10; turn += 1)
                        await ask(`Filler ${turn}: ${BALLAST}`);
                    peer.conversationInputTokens = FULL;
                    let shown: number[] = [];
                    let fullTurns = 0;
                    while (shown.length === 0 && fullTurns < FULL_TURNS) {
                        fullTurns += 1;
                        shown = await ask(`Go on: ${fullTurns <= 4 ? BALLAST : "please."}`);
                        for (let second = 0; second < 5 && summaries().length === 0; second += 1)
                            await Bun.sleep(1_000);
                    }
                    peer.conversationInputTokens = 10;
                    return {
                        summaries: summaries(),
                        shown,
                        fullTurns,
                        runner: runnerOf(home.dataDir),
                        isWithheld: terminal.logged(OTHER_RELEASE),
                        log: terminal.log(),
                    };
                }),
            stopDaemon,
        });
    } catch (error) {
        failed = error;
    }
    // A daemon that does not confirm its stop can still write there, so its directories stay and the case is red.
    const left = await stopDaemon().then(home.remove, (error: unknown) => error);
    install.remove();
    await peer.stop();
    restoreEnv();
    if (failed !== undefined && left !== undefined)
        console.error("[pi-install] left behind:", left);
    if (failed !== undefined || left !== undefined) throw failed ?? left;
}

/** The session has a summary, the model was shown it, and the daemon made it with the Pi of `version`. */
function expectFolded(talked: Talked, user: User, version: string): void {
    const { summaries, shown, fullTurns, runner, log } = talked;
    console.log(
        `[pi-install] folded by the daemon's Pi ${version} in ${fullTurns} full turns: ${summaries.length} summaries, ${shown.length} messages shown in them`,
    );
    expect(summaries.length, log).toBeGreaterThan(0);
    expect(shown.length, log).toBeGreaterThan(0);
    expect(served(user.peer, "history_summarizer"), log).toBeGreaterThan(0);
    expect(runner, log).toBe(lockedPiDigest(version));
}

const given = active ? piAt(GIVEN) : { own: "", cli: "", version: "none" };
const isNamed = lockedPiDigest(given.version) !== undefined;

describe.skipIf(!active)(`a session with a summary in the given Pi ${given.version}`, () => {
    let once: GivenPi;
    let unnamed: GivenPi;
    let scratch: string | undefined;

    beforeAll(() => {
        expect(missingPackages(RELEASE)).toEqual([]);
        const node = pinnedNodeOnPath();
        expect(node.ok ? "pinned" : node.reason).toBe("pinned");
        once = piAt(ONCE || piClosureEntrypoint(ensurePiInstall()));
        if (lockedPiDigest(once.version) === undefined)
            throw new Error(`NOT READ: the lock does not name Pi ${once.version}`);
        scratch = mkdtempSync(join(tmpdir(), "eidnara-pi-install-"));
        unnamed = isNamed ? asAnotherRelease(given, scratch) : given;
        console.log(
            `[pi-install] given: Pi ${given.version} at ${given.cli}, ${isNamed ? "named" : "NOT named"} by the lock; once: Pi ${once.version}; as no lock names it: Pi ${unnamed.version} at ${unnamed.cli}`,
        );
    }, CASE_MS);

    afterAll(() => {
        if (scratch !== undefined) rmSync(scratch, { recursive: true, force: true });
    });

    it.skipIf(!isNamed)(
        "is folded by the daemon's copy of that very Pi",
        () =>
            withUser(async (user) => {
                const talked = await user.talk(given);
                expectFolded(talked, user, given.version);
                expect(talked.isWithheld, talked.log).toBe(false);
            }),
        CASE_MS,
    );

    it(
        "is folded in a Pi that no lock names, by the copy from one session with a pinned Pi",
        () =>
            withUser(async (user) => {
                await user.once(once);
                // The session behind it starts a daemon of its own, which has the copy and no files of a pinned Pi.
                await user.stopDaemon();
                const talked = await user.talk(unnamed);
                expect(talked.isWithheld, talked.log).toBe(true);
                expectFolded(talked, user, once.version);
            }),
        CASE_MS,
    );

    it(
        "has no summary in a Pi that no lock names and nothing before it, and the log says why",
        () =>
            withUser(async (user) => {
                const { log, ...talked } = await user.talk(unnamed);
                expect(talked, log).toEqual({
                    summaries: [],
                    shown: [],
                    fullTurns: FULL_TURNS,
                    runner: undefined,
                    isWithheld: true,
                });
                expect(served(user.peer, "history_summarizer"), log).toBe(0);
            }),
        CASE_MS,
    );
});

describe.skipIf(active)("a session with a summary in a given Pi: skip visibility", () => {
    it("prints why it skips", () => {
        console.log("SKIPPED: EIDNARA_E2E_UPDATE_TO and EIDNARA_E2E_PI_CLI are not both set");
    });
});
