/**
 * The step that the page of a release gives to a user with a gateway who comes from `contract-release-1` or
 * `eidnara-2026.12.27`. Those two queued what was typed behind the gateway, and what still waits goes to the provider's own
 * address as soon as a session without the gateway opens in the project. The page says to set
 * `history_summarizer.disable: true` ahead of the first start behind the update, to type
 * `/eidnara-memory-mark drop-waiting all`, and to take the key out again once nothing waits.
 *
 * Two peers stand for the two addresses: the gateway, which OpenCode calls while its configuration names a `baseURL` for
 * Bedrock, and the provider's own, which it calls otherwise. A red so shows which text went where. The gateway answers the
 * conversation and never comes to its end with an extraction, so what was typed there waits. The walk is taken twice:
 *
 * - control: the key and the update alone. What waited goes to the provider's own address.
 * - the page's step. It goes nowhere, and what is typed later does.
 *
 * `EIDNARA_E2E_UPDATE_FROM` names the install of the earlier release, `eidnara-2026.12.27` or `contract-release-1`, and
 * `EIDNARA_E2E_UPDATE_TO` that of the newer one.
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

/** Typed behind the gateway in the earlier release. */
const WAITED = "Keep the name of the customer zq31 out of every report.";
/** Typed in the newer release, without the gateway. */
const LATER = "Write each commit message in the present tense.";

interface Walk {
    /** Whether the conversation of the earlier release went to the gateway, and nothing of it to the provider. */
    readonly gatewayHeld: boolean;
    /** Whether the text still waited in the store as the earlier release was closed. */
    readonly waitedAtTheUpdate: boolean;
    /** The answers to the two lines of the command, where the walk has the step. */
    readonly asked: string;
    readonly dropped: string;
    /** What the same line answers behind the drop, and the status, by which a user can tell that the key may go out. */
    readonly askedAgain: string;
    readonly status: string;
    /** Whether the text waits once the key is about to go out again. */
    readonly waitsBehindTheStep: boolean;
    /** Who asked a model for more than the conversation while the key stood, at either address. */
    readonly askedUnderTheKey: string[];
    /** Whether the text reached the provider's own address, in any request at all. */
    readonly wentToTheProvider: boolean;
    /** Whether what was typed later was read for memory there. Without that the silence says nothing. */
    readonly readsWhatIsTyped: boolean;
}

async function walk(isDropped: boolean, ends: Ends): Promise<Walk> {
    ends.add(isolateProviderEnv());
    const [gateway, provider] = [new BedrockPeer(CREDENTIALS), new BedrockPeer(CREDENTIALS)];
    for (const peer of [gateway, provider]) {
        await peer.start();
        ends.add(() => peer.stop());
    }
    gateway.holds = ({ caller }) =>
        caller === "memory_capture" ? new Promise<void>(() => undefined) : undefined;
    const front = await startTlsFront(provider);
    ends.add(front.stop);
    const install = new Install();
    ends.add(() => install.remove());
    install.replaceWith(EARLIER);

    // OpenCode puts the inline configuration over its files for every directory, as the user's own file would be.
    const behindTheGateway = {
        ...front.env,
        OPENCODE_CONFIG_CONTENT: JSON.stringify({
            provider: { "amazon-bedrock": { options: { baseURL: gateway.http1Url } } },
        }),
    };
    const way = { ...front, env: behindTheGateway as Readonly<Record<string, string>> };
    const { history_summarizer: named, ...rest } = EIDNARA_CONFIG;
    let summarizer: Record<string, unknown> = { ...named };
    const user = openCodeUser(install, way, () => ({ ...rest, history_summarizer: summarizer }));
    ends.add(() => user.remove());
    ends.add(() => install.stopDaemon(user.dataDir));
    const store = new Store(user.dataDir);

    const open = async (): Promise<OpenCodeTerminal> => {
        const terminal = await user.open();
        ends.add(() => terminal.close());
        return terminal;
    };
    const holding = (peer: BedrockPeer, text: string) =>
        peer.requests.filter(({ request }) =>
            `${request?.system}\n${request?.messages}`.includes(text),
        );
    const besideTheConversation = (peer: BedrockPeer) =>
        peer.requests.filter(({ caller }) => caller !== undefined && caller !== "conversation");
    const asked = (peer: BedrockPeer) =>
        peer.requests.map(({ caller, status }) => `${caller} ${status}`).join(", ");
    const report = (terminal: OpenCodeTerminal) => () =>
        `the gateway was asked: ${asked(gateway)}\nthe provider was asked: ${asked(provider)}\nrefused: ${front.refused.join(", ")}\n${terminal.log()}`;
    /** Says good morning until the daemon has queued a message of the session. */
    const untilOn = (terminal: OpenCodeTerminal): Promise<unknown> =>
        waitFor(
            "a daemon that takes the messages",
            async () => {
                await terminal.prompt("Good morning.");
                await Bun.sleep(2_000);
                return store.queue(terminal.sessionId).queued > 0 ? true : undefined;
            },
            START_MS,
            report(terminal),
        );

    // The earlier release, behind the gateway.
    let terminal = await open();
    const { sessionId } = terminal;
    const waits = () => store.waiting(sessionId).some((text) => text.includes(WAITED));
    await untilOn(terminal);
    await terminal.prompt(WAITED);
    await waitFor("what was typed to wait", () => waits() || undefined, READ_MS, report(terminal));
    await Bun.sleep(QUIET_MS);
    await terminal.close();
    const stops = [await install.stopDaemon(user.dataDir)];
    const waitedAtTheUpdate = waits();
    const gatewayHeld = holding(gateway, WAITED).length > 0 && provider.requests.length === 0;

    // The update, with the key in the file ahead of the first start.
    install.replaceWith(NEWER);
    stops.push(await install.stopDaemon(user.dataDir));
    summarizer = { ...named, disable: true };
    const before = besideTheConversation(gateway).length;
    terminal = await open();
    // Nothing that is typed behind a gateway is queued now, so the daemon shows itself by the answer to a question.
    const question = await waitFor(
        "a daemon that counts what waits",
        async () => {
            await terminal.prompt("Good morning.");
            const answer = await terminal.command("eidnara-memory-mark", "drop-waiting all");
            return /--yes|Nothing Waits/.test(answer) ? answer : undefined;
        },
        START_MS,
        report(terminal),
    );
    let [dropped, askedAgain] = ["", ""];
    if (isDropped) {
        const line = /\/eidnara-memory-mark (drop-waiting all .*--yes)/.exec(question)?.[1];
        if (line === undefined) throw new Error(`the command did not ask: ${question}`);
        dropped = await terminal.command("eidnara-memory-mark", line);
        askedAgain = await terminal.command("eidnara-memory-mark", "drop-waiting all");
    }
    const status = await terminal.command("eidnara-status", "");
    await Bun.sleep(QUIET_MS);
    await terminal.close();
    const askedUnderTheKey = [
        ...besideTheConversation(gateway).slice(before),
        ...provider.requests,
    ].map(({ caller }) => String(caller));
    const waitsBehindTheStep = waits();

    // The key out, and a session without the gateway in the same project.
    summarizer = { ...named };
    way.env = front.env;
    terminal = await open();
    await untilOn(terminal);
    await terminal.prompt(LATER);
    const isRead = () =>
        besideTheConversation(provider).some(({ request }) => request?.messages.includes(LATER));
    await waitFor(
        "what is typed later to be read",
        async () => {
            if (isRead()) return true;
            await terminal.prompt("Go on.");
            await Bun.sleep(2_000);
            return undefined;
        },
        READ_MS,
        report(terminal),
    );
    // A message whose model gave no answer rests, so the control gives it the same time, and asks at each turn.
    const wentToTheProvider = () => holding(provider, WAITED).length > 0;
    const until = Date.now() + (isDropped ? QUIET_MS : READ_MS);
    while (Date.now() < until && !wentToTheProvider()) {
        await terminal.prompt("Go on.");
        await Bun.sleep(5_000);
    }
    const diagnosis = report(terminal)();
    await terminal.close();

    const seen: Walk = {
        gatewayHeld,
        waitedAtTheUpdate,
        asked: question,
        dropped,
        askedAgain,
        status,
        waitsBehindTheStep,
        askedUnderTheKey,
        wentToTheProvider: wentToTheProvider(),
        readsWhatIsTyped: isRead(),
    };
    console.log(
        `[leaving-a-gateway] ${isDropped ? "the page's step" : "control"}: ${JSON.stringify({ stops, ...seen }, null, 2)}\n${diagnosis.split("\n").slice(0, 3).join("\n")}`,
    );
    return seen;
}

describe.skipIf(!active)(
    "an update of a user with a gateway, who opens a session without it",
    () => {
        let ends = new Ends();

        beforeAll(() => {
            expect([...missingPackages(EARLIER), ...missingPackages(NEWER)]).toEqual([]);
            for (const pinned of [pinnedOpencodeOnPath(), pinnedNodeOnPath()])
                expect(pinned.ok ? "pinned" : pinned.reason).toBe("pinned");
        });

        afterAll(() => ends.run(), START_MS);

        /** What has to hold in both walks, or neither says anything of the step. */
        const walked = async (isDropped: boolean): Promise<Walk> => {
            await ends.run();
            ends = new Ends();
            const seen = await walk(isDropped, ends);
            expect(seen.gatewayHeld, "the earlier release called the gateway alone").toBe(true);
            expect(seen.waitedAtTheUpdate, "the text waited as the update came").toBe(true);
            expect(seen.askedUnderTheKey, "nobody is asked under the key").toEqual([]);
            expect(seen.readsWhatIsTyped, "a session without the gateway is read").toBe(true);
            return seen;
        };

        it(
            "control: with nothing dropped, what waited goes to the provider's own address",
            async () => {
                const seen = await walked(false);
                expect(seen.status).toContain(", the oldest since ");
                expect(seen.waitsBehindTheStep).toBe(true);
                expect(seen.wentToTheProvider).toBe(true);
            },
            WALK_MS,
        );

        it(
            "with what waits dropped ahead of it, it goes to nobody",
            async () => {
                const seen = await walked(true);
                expect(seen.dropped).toContain("Eidnara Memory: Dropped");
                expect(seen.askedAgain).toContain("Eidnara Memory: Nothing Waits");
                // The status does not say that nothing waits. It says no more that something does.
                expect(seen.status).not.toContain(", the oldest since ");
                expect(seen.waitsBehindTheStep).toBe(false);
                expect(seen.wentToTheProvider).toBe(false);
            },
            WALK_MS,
        );
    },
);

describe.skipIf(active)("an update of a user with a gateway: skip visibility", () => {
    it("prints why it skips", () => {
        console.log(
            "[leaving-a-gateway] SKIPPED: EIDNARA_E2E_UPDATE_FROM and EIDNARA_E2E_UPDATE_TO name no two installs",
        );
    });
});
