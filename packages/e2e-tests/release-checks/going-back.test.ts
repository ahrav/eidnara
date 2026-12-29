/**
 * The step that the page of a release gives to a user who goes back to an earlier one with `history_summarizer.disable: true`
 * in their file. The newer release asks no model while the key stands, and what the user types waits. The earlier one does
 * not read the key. The page says to take each summarizer model out of the file ahead of going back, and to drop what
 * waits with `/eidnara-memory-mark drop-waiting all`.
 *
 * One peer answers each call to Bedrock, of the conversation and of the daemon, so a red shows which text went out. The
 * walk is taken three times in OpenCode:
 *
 * - control: the file as it stands. What waited goes to the model in the first session of the earlier release.
 * - control: the models out, and nothing dropped. It goes out once the user names a model again.
 * - the page's step. It does not go out, also where the same session is opened again, and what is typed later does.
 *
 * `EIDNARA_E2E_UPDATE_TO` names the install of the newer release and `EIDNARA_E2E_UPDATE_FROM` that of the earlier one,
 * which has to be one that does not read the key: `eidnara-2026.12.27` or `eidnara-2026.12.27.2`.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { pinnedNodeOnPath, pinnedOpencodeOnPath } from "../src/bedrock-peer/harness-runtime";
import { CREDENTIALS, isolateProviderEnv, waitFor } from "../src/bedrock-peer/scenario";
import { BedrockPeer } from "../src/bedrock-peer/server";
import { startTlsFront } from "../src/bedrock-peer/tls-front";
import {
    EIDNARA_CONFIG,
    Ends,
    Install,
    missingPackages,
    type OpenCodeTerminal,
    openCodeUser,
    Store,
} from "../src/installed-update";

const EARLIER = process.env.EIDNARA_E2E_UPDATE_FROM ?? "";
const NEWER = process.env.EIDNARA_E2E_UPDATE_TO ?? "";
const active = EARLIER !== "" && NEWER !== "";

const WALK_MS = 1_200_000;
/** A start copies the payload before a session has a daemon. */
const START_MS = 240_000;
const READ_MS = 180_000;
/** How long nothing has to go out before it counts as kept back. A turn that asks does so within a few seconds. */
const QUIET_MS = 20_000;

/** Typed while the key stands. */
const WAITED = "Keep the name of the customer zq31 out of every report.";
/** Typed in the earlier release, once a model is named there. */
const LATER = "Write each commit message in the present tense.";

type Step = "left" | "models out" | "models out and dropped";

interface Walk {
    /** Who asked the model beside the conversation while the key stood. */
    readonly askedUnderTheKey: string[];
    /** The answer to the command that drops, where the step has it. */
    readonly dropped: string;
    /** Whether what had waited went out in the earlier release, with the file as the step left it. */
    readonly wentOutBehindTheReturn: boolean;
    /** The same once a model was named there again. */
    readonly wentOutOnceNamed: boolean;
    /** Whether the earlier release read what was typed later. Without that its silence says nothing. */
    readonly readsWhatIsTyped: boolean;
}

async function walk(step: Step, ends: Ends): Promise<Walk> {
    ends.add(isolateProviderEnv());
    const peer = new BedrockPeer(CREDENTIALS);
    await peer.start();
    ends.add(() => peer.stop());
    const front = await startTlsFront(peer);
    ends.add(front.stop);
    const install = new Install();
    ends.add(() => install.remove());
    install.replaceWith(NEWER);

    const { history_summarizer: named, ...rest } = EIDNARA_CONFIG;
    let summarizer: Record<string, unknown> = { ...named, disable: true };
    const user = openCodeUser(install, front, () => ({ ...rest, history_summarizer: summarizer }));
    ends.add(() => user.remove());
    ends.add(() => install.stopDaemon(user.dataDir));
    const store = new Store(user.dataDir);

    const open = async (session?: string): Promise<OpenCodeTerminal> => {
        const terminal = await user.open(session);
        ends.add(() => terminal.close());
        return terminal;
    };
    const besideTheConversation = () =>
        peer.requests.filter(({ caller }) => caller !== undefined && caller !== "conversation");
    const wentOut = (text: string): boolean =>
        besideTheConversation().some(({ request }) => request?.messages.includes(text));
    const report = (terminal: OpenCodeTerminal) => () =>
        `the peer was asked: ${peer.requests.map(({ caller, status }) => `${caller} ${status}`).join(", ")}\nrefused: ${front.refused.join(", ")}\n${terminal.log()}`;
    /** Says good morning until the daemon has queued a message of the session. */
    const untilOn = (terminal: OpenCodeTerminal): Promise<unknown> =>
        waitFor(
            "a daemon",
            async () => {
                await terminal.prompt("Good morning.");
                await Bun.sleep(2_000);
                return store.queue(terminal.sessionId).queued > 0 ? true : undefined;
            },
            START_MS,
            report(terminal),
        );

    // The newer release, with the key.
    let terminal = await open();
    const { session, sessionId } = terminal;
    await untilOn(terminal);
    await terminal.prompt(WAITED);
    await waitFor(
        "what was typed to wait",
        () => store.waiting(sessionId).some((text) => text.includes(WAITED)) || undefined,
        READ_MS,
        report(terminal),
    );
    await Bun.sleep(QUIET_MS);
    const askedUnderTheKey = besideTheConversation().map(({ caller }) => String(caller));

    // The step, ahead of going back.
    let dropped = "";
    if (step !== "left") {
        await terminal.close();
        summarizer = { disable: true };
        terminal = await open(session);
        await untilOn(terminal);
    }
    if (step === "models out and dropped") {
        const asked = await terminal.command("eidnara-memory-mark", "drop-waiting all");
        const again = /\/eidnara-memory-mark (drop-waiting all .*--yes)/.exec(asked)?.[1];
        if (again === undefined) throw new Error(`the command did not ask: ${asked}`);
        dropped = await terminal.command("eidnara-memory-mark", again);
    }
    await terminal.close();

    const stops = [await install.stopDaemon(user.dataDir)];
    install.replaceWith(EARLIER);
    stops.push(await install.stopDaemon(user.dataDir));

    // The earlier release, with the file as the step left it.
    terminal = await open();
    await untilOn(terminal);
    if (step === "left")
        await waitFor(
            "what had waited to go to the model",
            () => wentOut(WAITED) || undefined,
            READ_MS,
            report(terminal),
        );
    else await Bun.sleep(QUIET_MS);
    const wentOutBehindTheReturn = wentOut(WAITED);
    await terminal.close();

    // A model is named there again, and the session in which it was typed goes on.
    summarizer = { ...named };
    terminal = await open(session);
    if (terminal.sessionId !== sessionId) throw new Error("another session was opened");
    await terminal.prompt(LATER);
    await waitFor(
        "what is typed later to be read",
        async () => {
            if (wentOut(LATER)) return true;
            await terminal.prompt("Go on.");
            await Bun.sleep(2_000);
            return undefined;
        },
        READ_MS,
        report(terminal),
    );
    await Bun.sleep(QUIET_MS);
    await terminal.close();

    const seen: Walk = {
        askedUnderTheKey,
        dropped,
        wentOutBehindTheReturn,
        wentOutOnceNamed: wentOut(WAITED),
        readsWhatIsTyped: wentOut(LATER),
    };
    console.log(`[going-back] ${step}: ${JSON.stringify({ stops, ...seen }, null, 2)}`);
    return seen;
}

describe.skipIf(!active)("going back with history_summarizer.disable: true in the file", () => {
    let ends = new Ends();

    beforeAll(() => {
        expect([...missingPackages(EARLIER), ...missingPackages(NEWER)]).toEqual([]);
        for (const pinned of [pinnedOpencodeOnPath(), pinnedNodeOnPath()])
            expect(pinned.ok ? "pinned" : pinned.reason).toBe("pinned");
    });

    afterAll(() => ends.run(), START_MS);

    const walked = async (step: Step): Promise<Walk> => {
        await ends.run();
        ends = new Ends();
        const seen = await walk(step, ends);
        expect(seen.askedUnderTheKey, "the newer release asks nobody under the key").toEqual([]);
        expect(seen.readsWhatIsTyped, "the earlier release reads what is typed").toBe(true);
        return seen;
    };

    it(
        "control: with the file as it stands, what waited goes to the model",
        async () => {
            expect((await walked("left")).wentOutBehindTheReturn).toBe(true);
        },
        WALK_MS,
    );

    it(
        "control: with the models out and nothing dropped, it goes out once a model is named again",
        async () => {
            const seen = await walked("models out");
            expect(seen.wentOutBehindTheReturn).toBe(false);
            expect(seen.wentOutOnceNamed).toBe(true);
        },
        WALK_MS,
    );

    it(
        "with the models out and what waits dropped, it goes to nobody",
        async () => {
            const seen = await walked("models out and dropped");
            expect(seen.dropped).toContain("Eidnara Memory: Dropped");
            expect(seen.wentOutBehindTheReturn).toBe(false);
            expect(seen.wentOutOnceNamed).toBe(false);
        },
        WALK_MS,
    );
});

describe.skipIf(active)("going back to an earlier release: skip visibility", () => {
    it("prints why it skips", () => {
        console.log(
            "[going-back] SKIPPED: EIDNARA_E2E_UPDATE_FROM and EIDNARA_E2E_UPDATE_TO name no two installs",
        );
    });
});
