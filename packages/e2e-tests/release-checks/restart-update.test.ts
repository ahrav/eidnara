/**
 * The update that README gives as one command: every harness closed, the new packages installed, and then
 * `eidnara daemon restart` with the environment that the harness has, in place of the two stops.
 *
 * - Pi and OpenCode, each in a home of its own, with the daemon of the earlier release left running: one daemon runs
 *   behind the command, it is the new build's, and the next session is folded.
 * - The same with no daemon left.
 * - The daemon holds a harness release that the new build does not name: the command says `harness_unavailable`, the old
 *   daemon runs on, and behind `eidnara daemon stop` the next session is folded.
 * - OpenCode with its own compaction on and `history_summarizer.disable: true` in the file from before: behind the update
 *   Eidnara asks no model, and the user is told so once.
 *
 * `EIDNARA_E2E_UPDATE_FROM` names the install of the earlier release and `EIDNARA_E2E_UPDATE_TO` that of the newer one.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync, readlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import {
    ensurePiInstall,
    piClosureEntrypoint,
    pinnedNodeOnPath,
    pinnedOpencodeOnPath,
} from "../src/bedrock-peer/harness-runtime";
import { CREDENTIALS, isolateProviderEnv, waitFor } from "../src/bedrock-peer/scenario";
import { BedrockPeer } from "../src/bedrock-peer/server";
import { startTlsFront } from "../src/bedrock-peer/tls-front";
import {
    EIDNARA_CONFIG,
    Ends,
    Install,
    missingPackages,
    openCodeUser,
    piUser,
    Store,
    type Terminal,
    type User,
} from "../src/installed-update";
import { foldedIn, numbered, numberedAnswer } from "../src/numbered-talk";
import { requestsFor } from "../src/standing-rules";

const FROM = process.env.EIDNARA_E2E_UPDATE_FROM ?? "";
const TO = process.env.EIDNARA_E2E_UPDATE_TO ?? "";
const active = FROM !== "" && TO !== "";

const WALK_MS = 1_200_000;
/** A start copies the payload before a session has a daemon. */
const START_MS = 240_000;
const BALLAST = "ballast words ".repeat(400);
type Harness = "Pi" | "OpenCode";
/** What the model says it was sent: enough of the window for a summary. */
const FULL: Record<Harness, number> = { Pi: 19_600, OpenCode: 27_000 };

interface Process {
    readonly pid: number;
    readonly exe: string;
    readonly env: Record<string, string>;
}

/** The processes whose environment names this data directory. */
function processesOf(dataDir: string): Process[] {
    const found: Process[] = [];
    for (const name of readdirSync("/proc")) {
        if (!/^\d+$/.test(name)) continue;
        try {
            const env = Object.fromEntries(
                readFileSync(`/proc/${name}/environ`, "utf8")
                    .split("\0")
                    .filter((entry) => entry.includes("="))
                    .map((entry) => [
                        entry.slice(0, entry.indexOf("=")),
                        entry.slice(entry.indexOf("=") + 1),
                    ]),
            );
            if (env.XDG_DATA_HOME !== dataDir) continue;
            found.push({ pid: Number(name), exe: readlinkSync(`/proc/${name}/exe`), env });
        } catch {
            // The process has ended since, or it is another user's.
        }
    }
    return found;
}

const isHost = ({ exe }: Process): boolean => exe.includes("eidnara-host");

interface Answer {
    readonly exit: number | null;
    readonly state: string;
    readonly reason: string;
    readonly effects: unknown;
}

interface Home {
    readonly peer: BedrockPeer;
    readonly install: Install;
    readonly user: User;
    readonly store: Store;
    open(session?: string): Promise<Terminal>;
    untilOn(terminal: Terminal): Promise<void>;
    /** Goes on with `terminal` until a request shows a summary, and answers how many messages it shows in one. */
    fold(terminal: Terminal): Promise<number>;
    /** `eidnara daemon ACTION --json` of the packages that are there now, with the environment that the harness had. */
    daemon(action: string): Answer;
    hosts(): number[];
}

async function homeOf(
    harness: Harness,
    ends: Ends,
    config: () => Record<string, unknown> = () => EIDNARA_CONFIG,
    openCode: Record<string, unknown> = {},
): Promise<Home> {
    ends.add(isolateProviderEnv());
    const peer = new BedrockPeer(CREDENTIALS);
    await peer.start();
    ends.add(() => peer.stop());
    peer.says = numberedAnswer;
    const install = new Install();
    ends.add(() => install.remove());
    install.replaceWith(FROM);
    let user: User;
    if (harness === "Pi") {
        const pinned = piClosureEntrypoint(ensurePiInstall());
        user = piUser(install, peer, () => pinned);
    } else {
        const front = await startTlsFront(peer);
        ends.add(front.stop);
        user = openCodeUser(install, front, config, openCode);
    }
    ends.add(() => user.remove());
    ends.add(() => install.stopDaemon(user.dataDir));
    const store = new Store(user.dataDir);
    let shell: Record<string, string> | undefined;
    const report = (terminal: Terminal) => () =>
        `the peer was asked: ${peer.requests
            .slice(-30)
            .map(({ caller, status }) => `${caller} ${status}`)
            .join(", ")}\n${terminal.log()}`;
    return {
        peer,
        install,
        user,
        store,
        async open(session) {
            const terminal = await user.open(session);
            ends.add(() => terminal.close());
            shell = processesOf(user.dataDir).find((one) => !isHost(one))?.env;
            return terminal;
        },
        async untilOn(terminal) {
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
        },
        async fold(terminal) {
            let last = 0;
            const ask = async (text: string): Promise<number> => {
                const own = last + 1;
                last += 2;
                await terminal.prompt(`${numbered(own)}\n\n${text}`);
                const request = requestsFor(peer, numbered(own)).at(-1);
                if (!request)
                    throw new Error(`no request held message ${own}\n${report(terminal)()}`);
                return foldedIn(request.request?.messages ?? "").length;
            };
            peer.conversationInputTokens = 3_000;
            for (let turn = 1; turn <= 10; turn += 1) await ask(`Filler ${turn}: ${BALLAST}`);
            peer.conversationInputTokens = FULL[harness];
            let shown = 0;
            for (let turn = 1; turn <= 24 && shown === 0; turn += 1) {
                shown = await ask(`Go on: ${turn <= 8 ? BALLAST : "please."}`);
                for (
                    let second = 0;
                    second < 5 && store.summaries(terminal.sessionId).length === 0;
                    second += 1
                )
                    await Bun.sleep(1_000);
            }
            peer.conversationInputTokens = 3_000;
            if (shown === 0) console.log(`[restart] nothing folded\n${report(terminal)()}`);
            return shown;
        },
        daemon(action) {
            if (!shell) throw new Error("no harness of this home was seen");
            const ran = spawnSync(
                "node",
                [join(install.package("cli"), "dist/index.js"), "daemon", action, "--json"],
                { encoding: "utf8", timeout: 180_000, env: shell },
            );
            console.log(
                `[restart] daemon ${action}: exit ${ran.status} ${ran.stdout.trim()} ${ran.stderr.trim().slice(0, 600)}`,
            );
            const said = JSON.parse(ran.stdout) as Omit<Answer, "exit">;
            return {
                exit: ran.status,
                state: said.state,
                reason: said.reason,
                effects: said.effects,
            };
        },
        hosts: () =>
            processesOf(user.dataDir)
                .filter(isHost)
                .map(({ pid }) => pid),
    };
}

describe.skipIf(!active)("an update with eidnara daemon restart in place of the two stops", () => {
    let ends = new Ends();

    beforeAll(() => {
        expect([...missingPackages(FROM), ...missingPackages(TO)]).toEqual([]);
        for (const pinned of [pinnedOpencodeOnPath(), pinnedNodeOnPath()])
            expect(pinned.ok ? "pinned" : pinned.reason).toBe("pinned");
    });

    afterAll(() => ends.run(), START_MS);

    const begin = async (
        harness: Harness,
        config?: () => Record<string, unknown>,
        openCode?: Record<string, unknown>,
    ): Promise<Home> => {
        await ends.run();
        ends = new Ends();
        return homeOf(harness, ends, config, openCode);
    };

    for (const harness of ["Pi", "OpenCode"] as const) {
        it(
            `${harness}, with the old daemon left running`,
            async () => {
                const home = await begin(harness);
                const early = await home.open();
                await home.untilOn(early);
                await early.close();
                const old = home.hosts();
                expect(old).toHaveLength(1);
                home.install.replaceWith(TO);
                expect(home.daemon("status").state).not.toBe("stopped");
                const said = home.daemon("restart");
                expect(said).toMatchObject({
                    exit: 0,
                    state: "running",
                    effects: { stop_committed: true, start_committed: true },
                });
                expect(home.hosts()).toHaveLength(1);
                expect(home.hosts()).not.toEqual(old);
                const ours = home.hosts();
                expect(home.daemon("status")).toMatchObject({ exit: 0, state: "running" });
                const later = await home.open();
                await home.untilOn(later);
                expect(await home.fold(later)).toBeGreaterThan(0);
                expect(later.told).toEqual([]);
                expect(home.hosts(), "no harness started another daemon").toEqual(ours);
            },
            WALK_MS,
        );

        it(
            `${harness}, with no daemon left`,
            async () => {
                const home = await begin(harness);
                const early = await home.open();
                await home.untilOn(early);
                await early.close();
                await home.install.stopDaemon(home.user.dataDir);
                expect(home.hosts()).toEqual([]);
                home.install.replaceWith(TO);
                expect(home.daemon("restart")).toMatchObject({ exit: 0, state: "running" });
                const ours = home.hosts();
                expect(ours).toHaveLength(1);
                const later = await home.open();
                await home.untilOn(later);
                expect(await home.fold(later)).toBeGreaterThan(0);
                expect(home.hosts(), "no harness started another daemon").toEqual(ours);
            },
            WALK_MS,
        );

        it(
            `${harness}, with a harness release that the new build does not name`,
            async () => {
                const home = await begin(harness);
                const early = await home.open();
                await home.untilOn(early);
                await early.close();
                const old = home.hosts();
                expect(old).toHaveLength(1);
                const key = harness === "Pi" ? "pi" : "opencode";
                const file = join(
                    managedSubtreePath(home.user.dataDir),
                    "harness-closures",
                    "active-selection.json",
                );
                const held = JSON.parse(readFileSync(file, "utf8")) as Record<string, unknown>;
                expect(typeof held[key]).toBe("string");
                writeFileSync(file, JSON.stringify({ ...held, [key]: "ab".repeat(32) }));
                home.install.replaceWith(TO);
                expect(home.daemon("restart")).toMatchObject({
                    state: "running",
                    reason: "harness_unavailable",
                    effects: { stop_committed: false, start_committed: false },
                });
                expect(home.hosts(), "the old daemon runs on").toEqual(old);
                await home.install.stopDaemon(home.user.dataDir);
                expect(home.hosts()).toEqual([]);
                const later = await home.open();
                await home.untilOn(later);
                expect(await home.fold(later)).toBeGreaterThan(0);
            },
            WALK_MS,
        );
    }

    for (const way of ["restart", "the two stops"] as const)
        it(
            `OpenCode with its own compaction and disable: true in the file, by ${way}`,
            async () => {
                const { history_summarizer: named, ...rest } = EIDNARA_CONFIG;
                const home = await begin(
                    "OpenCode",
                    () => ({ ...rest, history_summarizer: { ...named, disable: true } }),
                    { compaction: { auto: true } },
                );
                const early = await home.open();
                const { session, sessionId } = early;
                await early.prompt("Good morning.");
                await Bun.sleep(10_000);
                await early.close();
                console.log(
                    `[restart] disable: the earlier release told ${JSON.stringify(early.told)}, daemons ${home.hosts().length}, queued ${home.store.queue(sessionId).queued}`,
                );
                if (way === "the two stops") await home.install.stopDaemon(home.user.dataDir);
                home.install.replaceWith(TO);
                if (way === "restart") home.daemon("restart");
                else await home.install.stopDaemon(home.user.dataDir);
                const from = home.peer.requests.length;
                const typed = "Keep the name of the customer zq31 out of every report.";
                const first = await home.open(session);
                await home.untilOn(first);
                await first.prompt(typed);
                await Bun.sleep(20_000);
                await first.close();
                const second = await home.open();
                await home.untilOn(second);
                await second.prompt("What is left to do here?");
                await Bun.sleep(20_000);
                const asked = home.peer.requests
                    .slice(from)
                    .map(({ caller }) => String(caller))
                    .filter((caller) => caller !== "conversation");
                const told = [...first.told, ...second.told];
                console.log(`[restart] disable: told ${JSON.stringify(told)}, asked ${asked}`);
                expect(asked, "nobody but the conversation asks a model").toEqual([]);
                expect(home.store.waiting(sessionId).some((text) => text.includes(typed))).toBe(
                    true,
                );
                expect(
                    told.filter((text) => text.includes("history_summarizer.disable")),
                    "the notice comes once",
                ).toHaveLength(1);
            },
            WALK_MS,
        );
});

describe.skipIf(active)("an update by restart: skip visibility", () => {
    it("prints why it skips", () => {
        console.log(
            "[restart] SKIPPED: EIDNARA_E2E_UPDATE_FROM and EIDNARA_E2E_UPDATE_TO name no two installs",
        );
    });
});
