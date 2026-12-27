/**
 * A session that stays open while Eidnara is updated under it. The user's session of the old release has a summary and
 * shows three rules. The old daemon is stopped, once while a summary is under way, npm's packages are replaced where they
 * stand, and another session starts the new daemon. The open one goes on for two turns with the plugin that it loaded,
 * and is then closed and opened by the new release.
 *
 * It wants two directories that npm has filled from the five tarballs of a release, as README's "Install" does it:
 * `EIDNARA_E2E_UPDATE_FROM` names that of the old release and `EIDNARA_E2E_UPDATE_TO` that of the new one. The old one
 * has to hand its daemon the user's network settings, which `eidnara-2026.12.27` was the first to do: without them its
 * daemon calls Bedrock itself.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import {
    ensurePiInstall,
    piClosureEntrypoint,
    pinnedNodeOnPath,
    pinnedOpencodeOnPath,
} from "../src/bedrock-peer/harness-runtime";
import { CREDENTIALS, isolateProviderEnv, waitFor } from "../src/bedrock-peer/scenario";
import { BedrockPeer } from "../src/bedrock-peer/server";
import { startTlsFront, type TlsFront } from "../src/bedrock-peer/tls-front";
import {
    Install,
    missingPackages,
    openCodeUser,
    piUser,
    Store,
    type Terminal,
    type User,
} from "../src/installed-update";
import {
    asRanges,
    faultsOf,
    foldedIn,
    numbered,
    numberedAnswer,
    numbersIn,
    numbersToFold,
    repeated,
} from "../src/numbered-talk";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import {
    type Rule,
    requestsFor,
    scriptedCaptures,
    shownAs,
    standingRules,
} from "../src/standing-rules";

const FROM = process.env.EIDNARA_E2E_UPDATE_FROM ?? "";
const TO = process.env.EIDNARA_E2E_UPDATE_TO ?? "";
const active = FROM !== "" && TO !== "";

const WALK_MS = 1_500_000;
/** A start copies the payload before a session has a daemon. */
const START_MS = 240_000;
const READ_MS = 180_000;

const rule = (typed: string): Rule => ({ typed, quote: typed, stated: typed });
const RULES = [
    rule("Name every temporary file with the prefix zq17."),
    rule("Write each commit message in the present tense."),
    rule("Keep every changelog entry under eighty characters."),
];
/** What the user types into the open session behind the update. */
const LATER = [
    rule("Put each new test beside the file that it tests."),
    rule("Sort the imports of every module by their path."),
];

type Harness = "Pi" | "OpenCode";
const BALLAST = "ballast words ".repeat(400);
/**
 * What the model says it was sent, nine tenths of the window: a summary begins from 85 percent on, and from 95 on a turn
 * waits for it. Pi's plugin takes the room for the answer off the window.
 */
const FULL: Record<Harness, number> = { Pi: 19_600, OpenCode: 27_000 };

/** One request of the session, and what is wrong with it. */
interface Sent {
    readonly at: string;
    readonly last: number;
    readonly faults: string[];
    readonly folded: number[];
    readonly rules: string[];
}

/** One run of the summarizer. The daemon ended ahead of the answer to a stopped one. */
interface Run {
    readonly numbers: number[];
    /** Those of them that a stored summary held as the run began. */
    readonly again: number[];
    isStopped: boolean;
}

interface Walk {
    readonly sent: Sent[];
    /** The numbers under the summaries of the last request ahead of the update. */
    readonly foldedByOld: number[];
    /** The last number under a summary that is stored as the new release opens the session, and those that a request shows later. */
    readonly foldedAtReopening: number;
    readonly foldedByNew: number[];
    readonly runs: Run[];
    /** The numbers under each stored summary, oldest first. */
    readonly summaries: number[][];
    /** The rules that a new session of the new release shows, by when it was opened. */
    readonly shown: {
        behindUpdate: string[];
        behindOpenTurns: string[];
        behindReopening: string[];
    };
    readonly told: string[];
    readonly statuses: number[];
    readonly refused: string[];
}

/** Ends what a walk began, the newest first, and goes on where one of them fails. */
class Ends {
    private readonly steps: (() => unknown)[] = [];
    add(step: () => unknown): void {
        this.steps.push(step);
    }
    async run(): Promise<void> {
        for (const step of this.steps.splice(0).reverse())
            try {
                await step();
            } catch (error) {
                console.error("[open-session-update] left behind:", error);
            }
    }
}

async function walk(harness: Harness, isAtWork: boolean, ends: Ends): Promise<Walk> {
    ends.add(isolateProviderEnv());
    const peer = new BedrockPeer(CREDENTIALS);
    await peer.start();
    ends.add(() => peer.stop());
    peer.captures = scriptedCaptures([...RULES, ...LATER]);

    const install = new Install();
    ends.add(() => install.remove());
    install.replaceWith(FROM);
    let front: TlsFront | undefined;
    let user: User;
    if (harness === "Pi") {
        const pinned = piClosureEntrypoint(ensurePiInstall());
        user = piUser(install, peer, () => pinned);
    } else {
        front = await startTlsFront(peer);
        ends.add(front.stop);
        user = openCodeUser(install, front);
    }
    ends.add(() => user.remove());
    ends.add(() => install.stopDaemon(user.dataDir));
    const store = new Store(user.dataDir);

    const open = async (session?: string): Promise<Terminal> => {
        const terminal = await user.open(session);
        ends.add(() => terminal.close());
        return terminal;
    };
    const report = (terminal: Terminal) => () =>
        `the peer was asked: ${peer.requests
            .slice(-30)
            .map(({ caller, status }) => `${caller} ${status}`)
            .join(", ")}\nrefused: ${front?.refused.join(", ")}\n${terminal.log()}`;
    /** Says good morning until the daemon has queued a message of the session. */
    const untilOn = async (terminal: Terminal): Promise<void> => {
        await waitFor(
            "a daemon",
            async () => {
                await terminal.prompt("Good morning.");
                await Bun.sleep(2_000);
                return store.queue(terminal.sessionId).queued > 0 ? true : undefined;
            },
            START_MS,
            report(terminal),
        );
    };
    /** Waits until nothing of the session's has been left to read for a while. */
    const untilRead = async (terminal: Terminal): Promise<void> => {
        let quiet = 0;
        await waitFor(
            "the reading of what was typed",
            () => {
                quiet = store.queue(terminal.sessionId).waiting === 0 ? quiet + 1 : 0;
                return quiet > 12 ? true : undefined;
            },
            READ_MS,
            report(terminal),
        );
    };
    /** The rules that the first request of a new session shows. */
    const rulesOfNewSession = async (): Promise<string[]> => {
        const terminal = await open();
        const question = "What is left to do here?";
        const before = requestsFor(peer, question).length;
        await terminal.prompt(question);
        const request = requestsFor(peer, question).slice(before).at(-1);
        await terminal.close();
        if (!request) throw new Error(`no request went out\n${report(terminal)()}`);
        return standingRules(request);
    };

    const early = await open();
    await untilOn(early);
    for (const { typed } of RULES) await early.prompt(typed);
    await untilRead(early);
    await early.close();
    await waitFor(
        "a new session of the old release that shows the three rules",
        async () => {
            const shown = await rulesOfNewSession();
            return RULES.every((stated) => shown.includes(shownAs(stated))) ? true : undefined;
        },
        READ_MS,
        report(early),
    );

    let terminal = await open();
    const { sessionId } = terminal;
    const summaries = () => store.summaries(sessionId).map(numbersIn);
    const sent: Sent[] = [];
    const runs: Run[] = [];
    peer.says = (caller, request) => {
        const numbers = numbersToFold(request.messages);
        // No other session has a numbered message.
        if (caller === "history_summarizer" && numbers.length > 0) {
            const stored = new Set(summaries().flat());
            runs.push({ numbers, again: numbers.filter((n) => stored.has(n)), isStopped: false });
        }
        return numberedAnswer(caller, request);
    };
    let last = 0;
    let at = "the old release";
    const ask = async (text: string): Promise<Sent> => {
        const own = last + 1;
        last += 2;
        await terminal.prompt(`${numbered(own)}\n\n${text}`);
        const requests = requestsFor(peer, numbered(own));
        if (requests.length === 0)
            throw new Error(`no request held message ${own}\n${report(terminal)()}`);
        for (const request of requests) {
            const messages = request.request?.messages ?? "";
            sent.push({
                at,
                last: own,
                faults: faultsOf(messages, own),
                folded: foldedIn(messages),
                rules: standingRules(request).filter((row) => row !== ""),
            });
        }
        return sent.at(-1) as Sent;
    };
    const fill = async (): Promise<void> => {
        peer.conversationInputTokens = 3_000;
        for (let turn = 1; turn <= 10; turn += 1) await ask(`Filler ${turn}: ${BALLAST}`);
        peer.conversationInputTokens = FULL[harness];
    };
    /** Goes on until a request shows a summary of a message behind `from`, and answers what the last request shows. */
    const fold = async (from: number): Promise<number[]> => {
        const stored = summaries().length;
        let folded: number[] = [];
        await fill();
        // A run that ended with its daemon is begun again behind a pause of a minute.
        for (let turn = 1; turn <= 24; turn += 1) {
            ({ folded } = await ask(`Go on: ${turn <= 8 ? BALLAST : "please."}`));
            if (folded.some((n) => n > from)) break;
            // The window stays full until then: at a low one a request keeps the summaries that it has.
            for (let second = 0; second < 5 && summaries().length === stored; second += 1)
                await Bun.sleep(1_000);
        }
        peer.conversationInputTokens = 3_000;
        return folded;
    };

    if ((await fold(0)).length === 0)
        throw new Error(`NOT READ: the old release folded nothing\n${report(terminal)()}`);
    // The turn that brings a summary can begin another run, which has its answer at once and ends here.
    await ask("Go on.");
    let { folded: foldedByOld } = await ask("Go on.");
    await Bun.sleep(10_000);
    let turn: Promise<unknown> = Promise.resolve();
    const release = Promise.withResolvers<void>();
    if (isAtWork) {
        const begun = Promise.withResolvers<void>();
        let isBegun = false;
        peer.holds = ({ caller }) => {
            const run = runs.at(-1);
            if (caller !== "history_summarizer" || !run) return undefined;
            run.isStopped = true;
            isBegun = true;
            begun.resolve();
            return release.promise;
        };
        ends.add(() => release.resolve());
        await fill();
        for (let tries = 1; tries <= 12 && !isBegun; tries += 1) {
            turn = ask(`Go on: ${BALLAST}`);
            await Promise.race([turn, begun.promise]);
            await Promise.race([begun.promise, Bun.sleep(3_000)]);
        }
        if (!isBegun) throw new Error(`NOT READ: no summary began\n${report(terminal)()}`);
        // A turn that does not wait for the summary ends by itself, and one that does ends with the daemon.
        await Promise.race([turn, Bun.sleep(20_000)]);
        foldedByOld = sent.at(-1)?.folded ?? foldedByOld;
    }
    const toldBefore = terminal.told.length;

    const stops = [await install.stopDaemon(user.dataDir)];
    peer.holds = undefined;
    release.resolve();
    await turn;
    install.replaceWith(TO);
    stops.push(await install.stopDaemon(user.dataDir));
    const beside = await open();
    await untilOn(beside);
    const behindUpdate = await rulesOfNewSession();

    at = "the open session behind the update";
    for (const { typed } of LATER) await ask(typed);
    // Time for a reading that should not come, and for a notice behind the turn.
    await Bun.sleep(10_000);
    const told = terminal.told.slice(toldBefore);
    const behindOpenTurns = await rulesOfNewSession();
    await terminal.close();

    at = "opened again by the new release";
    const foldedAtReopening = Math.max(...summaries().flat());
    terminal = await open(terminal.session);
    if (terminal.sessionId !== sessionId) throw new Error("another session was opened");
    await ask("Where were we?");
    await untilRead(terminal);
    const behindReopening = await rulesOfNewSession();
    at = "a summary of the new release";
    const foldedByNew = await fold(foldedAtReopening);
    await ask("Is that all?");

    const result: Walk = {
        sent,
        foldedByOld,
        foldedAtReopening,
        foldedByNew,
        runs,
        summaries: summaries(),
        shown: { behindUpdate, behindOpenTurns, behindReopening },
        told,
        statuses: peer.requests.map(({ status }) => status),
        refused: [...(front?.refused ?? [])],
    };
    console.log(
        `[open-session-update] ${harness}${isAtWork ? ", a summary at work" : ""}: ${JSON.stringify(
            {
                stops,
                told,
                foldedByOld: asRanges(foldedByOld),
                foldedAtReopening,
                foldedByNew: asRanges(foldedByNew),
                runs: runs.map(
                    ({ numbers, again, isStopped }) =>
                        `${asRanges(numbers)}${isStopped ? " stopped" : ""}${again.length > 0 ? `, again ${asRanges(again)}` : ""}`,
                ),
                summaries: result.summaries.map(asRanges),
                requests: sent
                    .filter(({ at }) => at !== "the old release")
                    .map(({ at, last, folded, rules }) => ({
                        at,
                        last,
                        folded: asRanges(folded),
                        rules: rules.length,
                    })),
                shown: result.shown,
                refused: result.refused,
            },
            null,
            2,
        )}`,
    );
    return result;
}

for (const harness of ["Pi", "OpenCode"] as const)
    for (const isAtWork of [false, true])
        describe.skipIf(!active)(
            `an open session of ${harness} over an update${isAtWork ? " that stops a summary" : ""}`,
            () => {
                const ends = new Ends();
                let seen: Walk;

                // What fails here was not read, and says nothing of the session.
                beforeAll(async () => {
                    expect([...missingPackages(FROM), ...missingPackages(TO)]).toEqual([]);
                    expect(detectPiPrereqs().skipReason ?? "present").toBe("present");
                    for (const pinned of [pinnedOpencodeOnPath(), pinnedNodeOnPath()])
                        expect(pinned.ok ? "pinned" : pinned.reason).toBe("pinned");
                    seen = await walk(harness, isAtWork, ends);
                }, WALK_MS);

                afterAll(() => ends.run(), START_MS);

                it("has each message in each request once, itself or in a summary", () => {
                    const faults = seen.sent.flatMap(({ at, last, faults }) =>
                        faults.map((fault) => `${at}, message ${last}: ${fault}`),
                    );
                    expect(faults).toEqual([]);
                });

                it("goes on from the old release's summaries, and has no message summarized twice", () => {
                    const reopened = seen.sent.find(({ at }) => at.startsWith("opened again"));
                    expect(reopened?.folded).toEqual(expect.arrayContaining(seen.foldedByOld));
                    expect(asRanges(repeated(seen.summaries.flat()))).toBe("");
                    // A run can store less than it was given, and the next one begins behind what is stored.
                    expect(seen.runs.map(({ again }) => asRanges(again)).filter(Boolean)).toEqual(
                        [],
                    );
                    expect(seen.runs.filter(({ isStopped }) => isStopped)).toHaveLength(
                        isAtWork ? 1 : 0,
                    );
                });

                it("is folded on by the new release, behind the last summary of the old one", () => {
                    const { foldedAtReopening, foldedByNew } = seen;
                    expect(Math.max(0, ...foldedByNew)).toBeGreaterThan(foldedAtReopening);
                    const upTo = Array.from({ length: foldedAtReopening }, (_, at) => at + 1);
                    expect(foldedByNew).toEqual(expect.arrayContaining(upTo));
                });

                it("leaves the three rules to every session of the new release", () => {
                    const rules = RULES.map(shownAs);
                    const { behindUpdate, behindOpenTurns, behindReopening } = seen.shown;
                    for (const shown of [behindUpdate, behindOpenTurns, behindReopening])
                        expect(shown).toEqual(expect.arrayContaining(rules));
                    const reopened = seen.sent.find(({ at }) => at.startsWith("opened again"));
                    expect(reopened?.rules).toEqual(expect.arrayContaining(rules));
                });

                it("keeps nothing of what is typed into it behind the update until it is opened again", () => {
                    const later = LATER.map(shownAs);
                    const { behindOpenTurns, behindReopening } = seen.shown;
                    expect(later.filter((stated) => behindOpenTurns.includes(stated))).toEqual([]);
                    // Both harnesses hold what was typed, and a session that opens is read for the last 48 hours.
                    expect(behindReopening).toEqual(expect.arrayContaining(later));
                });

                it("asks no provider but the peer, and each call is one that Bedrock takes", () => {
                    expect(seen.statuses.filter((status) => status !== 200)).toEqual([]);
                    expect(
                        seen.refused.filter((host) =>
                            /amazonaws|anthropic|openai|google/.test(host),
                        ),
                    ).toEqual([]);
                });
            },
        );

describe.skipIf(active)("an open session over an update: skip visibility", () => {
    it("prints why it skips", () => {
        console.log(
            "[open-session-update] SKIPPED: EIDNARA_E2E_UPDATE_FROM and EIDNARA_E2E_UPDATE_TO name no two installs",
        );
    });
});
