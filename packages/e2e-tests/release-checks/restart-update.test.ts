/**
 * The update that README gives as one command: every harness closed, the new packages installed, and then
 * `eidnara daemon restart` in place of the two stops, with the variables that README names and no other of the harness's.
 *
 * - Pi and OpenCode, each in a home of its own, with the daemon of the earlier release left running: one daemon runs
 *   behind the command, it is the new build's, it holds the harness release of the old one, and the next session is
 *   folded, told and given the user's rule as one of the newer release with no update ahead of it.
 * - The same with no daemon left. It holds no harness then, and the session brings its own.
 * - The daemon's selection names a harness release that the new build cannot use: the command says
 *   `harness_unavailable`, the old daemon runs on, and behind `eidnara daemon stop` the next session is folded. The
 *   digest is made up, so no copy of it lies there either: of the two reasons to refuse one, the walk does not tell which.
 * - OpenCode with its own compaction on and `history_summarizer.disable: true` in the file from before: behind the update
 *   what is typed waits, no model reads it for memory, and the log of each start names the key. The toast needs a terminal.
 *   `no-model.test.ts` covers summaries under the key.
 *
 * `EIDNARA_E2E_UPDATE_FROM` names the install of the earlier release and `EIDNARA_E2E_UPDATE_TO` that of the newer one.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync, readlinkSync, realpathSync, writeFileSync } from "node:fs";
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
import { PAYLOAD_PACKAGE } from "../src/payload-package";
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

const WALK_MS = 1_200_000;
/** A start copies the payload before a session has a daemon. */
const START_MS = 240_000;
const BALLAST = "ballast words ".repeat(400);
type Harness = "Pi" | "OpenCode";
const TYPED = "Name every temporary file with the prefix zq17.";
const RULE: Rule = { typed: TYPED, quote: TYPED, stated: TYPED };
/** What the model says it was sent: enough of the window for a summary. */
const FULL: Record<Harness, number> = { Pi: 19_600, OpenCode: 27_000 };

function environmentsOf(dataDir: string): Record<string, string>[] {
    const found: Record<string, string>[] = [];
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
            found.push(env);
        } catch {
            // The process has ended since, or it is another user's.
        }
    }
    return found;
}

function hostsOf(dataDir: string): { pid: number; exe: string }[] {
    const root = `${realpathSync(dataDir)}/`;
    return readdirSync("/proc").flatMap((name) => {
        if (!/^\d+$/.test(name)) return [];
        try {
            const exe = readlinkSync(`/proc/${name}/exe`);
            return exe.startsWith(root) && exe.includes("eidnara-host")
                ? [{ pid: Number(name), exe }]
                : [];
        } catch {
            return [];
        }
    });
}

/** What README has the user give the command, and where its programs lie. */
const NAMED =
    /^(?:PATH|HOME|XDG_DATA_HOME|XDG_CONFIG_HOME|[A-Z0-9_]+_API_KEY|AWS_[A-Z0-9_]+|(?:https?|all|no)_proxy|NODE_EXTRA_CA_CERTS|SSL_CERT_(?:FILE|DIR))$/;
const named = (env: Record<string, string>): Record<string, string> =>
    Object.fromEntries(
        Object.entries(env).filter(([name]) => NAMED.test(name) || NAMED.test(name.toLowerCase())),
    );

const manifestOf = (release: string): string =>
    readFileSync(
        join(release, "node_modules/@eidnara", PAYLOAD_PACKAGE, "payload-manifest.json"),
        "utf8",
    );

interface Answer {
    readonly exit: number | null;
    readonly state: string;
    readonly reason: string;
    readonly effects: unknown;
}

interface Fold {
    /** How many messages the first request with a summary shows in one. */
    readonly shown: number;
    /** Whether the rule stands in the request, for each one of the fold: in the small window, the full one and the small one again. */
    readonly rule: { ahead: boolean[]; full: boolean[]; behind: boolean[] };
}

interface Home {
    readonly peer: BedrockPeer;
    readonly install: Install;
    readonly user: User;
    readonly store: Store;
    open(session?: string): Promise<Terminal>;
    untilOn(terminal: Terminal): Promise<void>;
    /** Types the rule in `terminal` and waits until nothing of the session is left to read. */
    learn(terminal: Terminal): Promise<void>;
    /** Goes on with `terminal` until a request shows a summary, and for three requests of a small window behind it. */
    fold(terminal: Terminal): Promise<Fold>;
    /** `eidnara daemon ACTION --json` of the packages that are there now, with those variables of the harness that README names. */
    daemon(action: string): Answer;
    hosts(): number[];
    /** The file that each daemon runs. Its directory has the name of the build's payload. */
    programs(): string[];
    /** The digest of the harness release that the daemon's selection names. */
    held(): unknown;
    selectionFile: string;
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
    peer.captures = scriptedCaptures([RULE]);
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
    const selectionFile = join(
        managedSubtreePath(user.dataDir),
        "harness-closures",
        "active-selection.json",
    );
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
            shell = environmentsOf(user.dataDir)[0];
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
        async learn(terminal) {
            await terminal.prompt(TYPED);
            let quiet = 0;
            await waitFor(
                "the reading of the rule",
                () => {
                    quiet = store.queue(terminal.sessionId).waiting === 0 ? quiet + 1 : 0;
                    return quiet > 12 ? true : undefined;
                },
                START_MS,
                report(terminal),
            );
        },
        async fold(terminal) {
            let last = 0;
            const rule: Fold["rule"] = { ahead: [], full: [], behind: [] };
            const ask = async (text: string, part: keyof Fold["rule"]): Promise<number> => {
                const own = last + 1;
                last += 2;
                await terminal.prompt(`${numbered(own)}\n\n${text}`);
                const request = requestsFor(peer, numbered(own)).at(-1);
                if (!request)
                    throw new Error(`no request held message ${own}\n${report(terminal)()}`);
                rule[part].push(standingRules(request).includes(shownAs(RULE)));
                return foldedIn(request.request?.messages ?? "").length;
            };
            peer.conversationInputTokens = 3_000;
            for (let turn = 1; turn <= 10; turn += 1)
                await ask(`Filler ${turn}: ${BALLAST}`, "ahead");
            peer.conversationInputTokens = FULL[harness];
            let shown = 0;
            for (let turn = 1; turn <= 24 && shown === 0; turn += 1) {
                shown = await ask(`Go on: ${turn <= 8 ? BALLAST : "please."}`, "full");
                for (
                    let second = 0;
                    second < 5 && store.summaries(terminal.sessionId).length === 0;
                    second += 1
                )
                    await Bun.sleep(1_000);
            }
            peer.conversationInputTokens = 3_000;
            if (shown === 0) console.log(`[restart] nothing folded\n${report(terminal)()}`);
            for (let turn = 1; turn <= 3; turn += 1) await ask("And now?", "behind");
            return { shown, rule };
        },
        daemon(action) {
            if (!shell) throw new Error("no harness of this home was seen");
            const ran = spawnSync(
                "node",
                [join(install.package("cli"), "dist/index.js"), "daemon", action, "--json"],
                { encoding: "utf8", timeout: 180_000, env: named(shell) },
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
        hosts: () => hostsOf(user.dataDir).map(({ pid }) => pid),
        programs: () => hostsOf(user.dataDir).map(({ exe }) => exe),
        held: () =>
            JSON.parse(readFileSync(selectionFile, "utf8"))[harness === "Pi" ? "pi" : "opencode"],
        selectionFile,
    };
}

describe.skipIf(!active)("an update with eidnara daemon restart in place of the two stops", () => {
    let ends = new Ends();

    beforeAll(() => {
        expect([...missingPackages(FROM), ...missingPackages(TO)]).toEqual([]);
        // With one release in both variables the six cases without the notice would be green, and nothing would have been updated.
        expect(manifestOf(TO), "two releases").not.toBe(manifestOf(FROM));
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

    /** What a new session is told in a fold, and whether the last request of it holds the rule. */
    type Seen = { told: string[]; isBack: boolean | undefined };
    /** By harness, that of the newer release with no update ahead of it: the full window brings a notice of its own. */
    const alone: Partial<Record<Harness, Seen>> = {};
    const seen = async (home: Home, name: string): Promise<Seen> => {
        const later = await home.open();
        await home.untilOn(later);
        const { shown, rule } = await home.fold(later);
        console.log(`[restart] ${name}: ${JSON.stringify({ shown, rule, told: later.told })}`);
        expect(shown).toBeGreaterThan(0);
        // OpenCode shows a refused start in a terminal alone, and each plugin logs it.
        expect(later.logged("Eidnara is off in this process"), "no start was refused").toBe(false);
        return { told: [...later.told], isBack: rule.behind.at(-1) };
    };
    const looks: [string, "from" | "to" | "stops", Harness][] = [
        ["Pi, the newer release alone and no update", "to", "Pi"],
        ["OpenCode, the newer release alone and no update", "to", "OpenCode"],
    ];
    for (const [name, way, harness] of looks)
        it(
            name,
            async () => {
                const home = await begin(harness);
                if (way === "to") home.install.replaceWith(TO);
                const early = await home.open();
                await home.untilOn(early);
                await home.learn(early);
                await early.close();
                if (way === "stops") {
                    await home.install.stopDaemon(home.user.dataDir);
                    home.install.replaceWith(TO);
                    await home.install.stopDaemon(home.user.dataDir);
                }
                const found = await seen(home, name);
                if (way === "to") alone[harness] = found;
            },
            WALK_MS,
        );
    for (const harness of ["Pi", "OpenCode"] as const) {
        it(
            `${harness}, with the old daemon left running`,
            async () => {
                const home = await begin(harness);
                const early = await home.open();
                await home.untilOn(early);
                await home.learn(early);
                await early.close();
                const old = home.hosts();
                expect(old).toHaveLength(1);
                const [program] = home.programs();
                const held = home.held();
                expect(typeof held).toBe("string");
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
                expect(home.programs(), "the new build's program").not.toEqual([program]);
                // Ahead of the next session, which would bring a daemon that holds none its own.
                expect(home.held(), "the harness release is kept").toBe(held);
                expect(home.daemon("status")).toMatchObject({
                    exit: 0,
                    state: "running",
                    reason: "healthy",
                });
                expect(await seen(home, `${harness}, behind the update`)).toEqual(
                    alone[harness] as Seen,
                );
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
                await home.learn(early);
                await early.close();
                await home.install.stopDaemon(home.user.dataDir);
                expect(home.hosts()).toEqual([]);
                home.install.replaceWith(TO);
                expect(home.daemon("restart")).toMatchObject({ exit: 0, state: "running" });
                const ours = home.hosts();
                expect(ours).toHaveLength(1);
                expect(await seen(home, `${harness}, behind the update`)).toEqual(
                    alone[harness] as Seen,
                );
                expect(home.hosts(), "no harness started another daemon").toEqual(ours);
            },
            WALK_MS,
        );

        it(
            `${harness}, with a harness release that the new build cannot use`,
            async () => {
                const home = await begin(harness);
                const early = await home.open();
                await home.untilOn(early);
                await home.learn(early);
                await early.close();
                const old = home.hosts();
                expect(old).toHaveLength(1);
                const key = harness === "Pi" ? "pi" : "opencode";
                const file = home.selectionFile;
                const held = JSON.parse(readFileSync(file, "utf8")) as Record<string, unknown>;
                expect(typeof held[key]).toBe("string");
                writeFileSync(file, JSON.stringify({ ...held, [key]: "ab".repeat(32) }));
                home.install.replaceWith(TO);
                expect(home.daemon("restart")).toMatchObject({
                    exit: 1,
                    state: "running",
                    reason: "harness_unavailable",
                    effects: { stop_committed: false, start_committed: false },
                });
                expect(home.hosts(), "the old daemon runs on").toEqual(old);
                await home.install.stopDaemon(home.user.dataDir);
                expect(home.hosts()).toEqual([]);
                expect(await seen(home, `${harness}, behind the update`)).toEqual(
                    alone[harness] as Seen,
                );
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
                if (way === "restart")
                    expect(home.daemon("restart")).toMatchObject({ exit: 0, state: "running" });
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
                expect(asked, "nothing typed is read for memory").toEqual([]);
                expect(home.store.waiting(sessionId).some((text) => text.includes(typed))).toBe(
                    true,
                );
                const says = "take `history_summarizer.disable` out of your eidnara.jsonc";
                expect([first.logged(says), second.logged(says)], "each start logs it").toEqual([
                    true,
                    true,
                ]);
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
