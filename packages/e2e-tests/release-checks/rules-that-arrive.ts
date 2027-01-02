/**
 * How many of the rules in a set of a user's messages stand in the memory block of the project's next session, with the
 * packages of one build. A change that takes messages from capture is counted by two runs, one on each build.
 *
 *     EIDNARA_E2E_UPDATE_TO=INSTALL EIDNARA_E2E_MESSAGES=FILE bun release-checks/rules-that-arrive.ts [SITUATION...]
 *
 * INSTALL is the directory in which `npm install` of the build's tarballs ran. FILE has one JSON object a line: `id`,
 * `text`, and `rules`, the list of the message's lasting rules word for word. Without a SITUATION all of them run, and
 * `AT_ONCE` says how many cases run at a time (3).
 *
 * Each message with a rule goes through each situation on a data root of its own. Pi, its plugin and the daemon are real.
 * The provider is made: it names each labelled rule of a message that it is asked about, and no request leaves the machine.
 * What is read is the last `<project-memory>` block of the first request of a session that is opened behind all this.
 * Each message goes through each situation, whether its user was ever in it or not. So the count says what a situation
 * costs, and not how many of the messages fall in it.
 *
 * A rule stands in the block if its words stand there one behind the other. Each run of white space counts as one space,
 * since the block indents the later lines of a memory, and `&amp;`, `&lt;` and `&gt;` count as the signs they stand for.
 * The block shows a memory whole or leaves it out, for its budget: it cuts one at 64 KiB, and capture stores none above
 * 2 KiB. So a rule of which a part stands there did not arrive. The sentences that end each block count as well.
 *
 * It prints counts, and for a case that could not be read the message's id and the step that failed: no text, no rule and
 * no path. Such a case is counted by itself. It ends with 0 where each case was read. A run that is killed, and a case
 * for which it prints `LEFT BEHIND`, leave messages in the directories `pi-e2e-*` and `opencode-e2e-*` of the temporary
 * directory.
 */
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    renameSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import {
    ensurePiInstall,
    piClosureEntrypoint,
    pinnedNodeOnPath,
} from "../src/bedrock-peer/harness-runtime";
import { CREDENTIALS, isolateProviderEnv, MODEL, waitFor } from "../src/bedrock-peer/scenario";
import { BedrockPeer } from "../src/bedrock-peer/server";
import {
    Install,
    missingPackages,
    type PiUser,
    piUser,
    Store,
    type Terminal,
} from "../src/installed-update";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { memoryBlock, requestsFor } from "../src/standing-rules";

/** A start copies the payload before a session has a daemon. */
const START_MS = 240_000;
const READ_MS = 180_000;
const GREETING = "Good morning.";
const QUESTION = "What is left to do here?";
/** What Pi's plugin says of a configuration's directory that it cannot find. */
const MEMORY_IS_OFF = "Memory is off until";

export interface Message {
    readonly id: string;
    readonly text: string;
    readonly rules: readonly string[];
}

/** The one place that knows the form of the file. An error names the line alone. */
export function readMessages(file: string): Message[] {
    const isText = (value: unknown) => typeof value === "string" && value.trim() !== "";
    return readFileSync(file, "utf8")
        .split("\n")
        .flatMap((line, at) => {
            if (line.trim() === "") return [];
            let read: Partial<Message> | null = null;
            try {
                read = JSON.parse(line);
            } catch {}
            const { id, text, rules } = read ?? {};
            if (!isText(id) || !isText(text) || !Array.isArray(rules) || !rules.every(isText))
                throw new Error(`line ${at + 1} of the messages has no id, text and list of rules`);
            return [{ id, text, rules } as Message];
        });
}

const folded = (text: string): string => text.replace(/\s+/g, " ").trim();

export const stands = (block: string, rule: string): boolean =>
    folded(block.replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&amp;", "&")).includes(
        folded(rule),
    );

/** One user with one project, and what the user does there. `at` is the step under way. */
class Case {
    at = "the start";
    private isConfigured = false;
    /** The variables of each opening. */
    private env: Record<string, string> = {};
    private isLost = false;
    private readonly store: Store;
    private readonly sessions = new Set<string>();
    private readonly terminals: Terminal[] = [];

    constructor(
        private readonly peer: BedrockPeer,
        private readonly install: Install,
        readonly user: PiUser,
    ) {
        this.store = new Store(user.dataDir);
    }

    private get missing(): string {
        return join(dirname(dirname(dirname(this.user.settingsFile))), "missing");
    }

    /** The path of the configuration's directory goes up with `..` from a directory that is not there. */
    loseHome(): void {
        const home = basename(dirname(dirname(this.user.settingsFile)));
        this.env.XDG_CONFIG_HOME = `${this.missing}/../${home}`;
        this.isLost = true;
    }

    findHome(): void {
        mkdirSync(this.missing);
        this.isLost = false;
    }

    /** Writes the user's own file with a token in the place of a switch, and answers with what puts it back. */
    putToken(): () => void {
        const whole = readFileSync(this.user.settingsFile, "utf8");
        const token = whole.replace(/("auto_capture"\s*:\s*)true/, "$1{env:EIDNARA_COUNT_YES}");
        this.at = "a token in the user's file";
        if (token === whole) throw new Error(this.at);
        this.env.EIDNARA_COUNT_YES = "true";
        writeFileSync(this.user.settingsFile, token);
        return () => writeFileSync(this.user.settingsFile, whole);
    }

    private async open(session?: string, isFork = false): Promise<Terminal> {
        const terminal = await this.user.open(session, {
            isFork,
            keepsConfigs: this.isConfigured,
            extraEnv: this.env,
        });
        this.isConfigured = true;
        this.terminals.push(terminal);
        this.sessions.add(terminal.sessionId);
        return terminal;
    }

    private asked(): number {
        return this.peer.requests.filter(({ caller }) => caller === "memory_capture").length;
    }

    /** What the daemon has queued of a session. It makes the store's file ahead of the tables. */
    private queue(id: string): { queued: number; waiting: number } {
        try {
            return this.store.queue(id);
        } catch (error) {
            if (String(error).includes("no such table")) return { queued: 0, waiting: 0 };
            throw error;
        }
    }

    private isRead(): boolean {
        return [...this.sessions].every((id) => this.queue(id).waiting === 0);
    }

    /**
     * Opens a session, greets until the daemon has queued a message of this sitting, types `text` or greets again, and
     * quits once the queue of each session is read. A message that Pi queues at its end is not read, and fails the case.
     * Answers with the session's file. The extractor has to be asked in each sitting. Under a lost home the daemon knows
     * no model to ask, so the session quits with its queue unread.
     */
    async sitting(at: string, text?: string, session?: string, isFork?: boolean): Promise<string> {
        this.at = `${at}: the opening`;
        const asked = this.asked();
        const terminal = await this.open(session, isFork);
        const queued = () => this.queue(terminal.sessionId).queued;
        const before = queued();
        const isOff = () =>
            this.isLost &&
            (terminal.logged(MEMORY_IS_OFF) ||
                terminal.told.some((told) => told.includes(MEMORY_IS_OFF)));
        this.at = `${at}: a daemon that takes messages`;
        await waitFor(
            this.at,
            async () => {
                await terminal.prompt(GREETING);
                await Bun.sleep(1_000);
                return queued() > before || isOff() || undefined;
            },
            START_MS,
            () => "",
        );
        this.at = `${at}: the message`;
        // What was queued ahead of the daemon's first pass is read behind the next turn.
        await terminal.prompt(text ?? GREETING);
        if (this.isLost) {
            await terminal.quit();
            return terminal.session;
        }
        this.at = `${at}: the reading of the queue`;
        let quiet = 0;
        await waitFor(
            this.at,
            () => {
                quiet = this.isRead() ? quiet + 1 : 0;
                return quiet > 12 || undefined;
            },
            READ_MS,
            () => "",
        );
        this.at = `${at}: a question to the extractor`;
        if (this.asked() === asked) throw new Error(this.at);
        this.at = `${at}: the end`;
        await terminal.quit();
        this.at = `${at}: a message that was queued at the end`;
        if (!this.isRead()) throw new Error(this.at);
        return terminal.session;
    }

    /** Types `text` into a session, whether the daemon takes it or not, and answers with the session's file. */
    async typed(text: string, session: string): Promise<string> {
        this.at = "the message: the opening";
        const terminal = await this.open(session);
        this.at = "the message";
        await terminal.prompt(text);
        await terminal.quit();
        return terminal.session;
    }

    /**
     * Types `text` into a session while the extractor gives no answer, so that it waits to be read behind the session's
     * end. Answers with what lets the extractor go on.
     */
    async unread(text: string, session: string): Promise<() => void> {
        const held = Promise.withResolvers<void>();
        this.peer.holds = ({ caller }) => (caller === "memory_capture" ? held.promise : undefined);
        await this.typed(text, session);
        this.at = "the message that waits: it does not";
        if (this.isRead()) throw new Error(this.at);
        return held.resolve;
    }

    /**
     * Removes the session's file, as Pi's list of sessions does, and answers `/eidnara-forget` with a yes in a new one.
     * With a build that has no such command the removal is all.
     */
    async forget(session: string): Promise<void> {
        this.at = "the removal of the session";
        rmSync(session);
        const plugin = join(this.install.package("pi"), "dist");
        const holdsCommand = (name: string) =>
            name.endsWith(".js") && readFileSync(join(plugin, name)).includes("eidnara-forget");
        if (!readdirSync(plugin).some(holdsCommand)) return;
        this.at = "the command";
        const pi = this.user.atTerminal();
        try {
            await pi.until(MODEL);
            await pi.say("/eidnara-forget");
            await pi.until("Type yes to delete:");
            await pi.say("yes");
            await pi.until("Deleted: ");
        } finally {
            await pi.close();
        }
    }

    /** Types `text` into a session of which the daemon takes nothing, and answers with the session's file. */
    async refused(
        text: string,
        session: string,
        notice?: RegExp,
        isFork?: boolean,
    ): Promise<string> {
        this.at = "the message that is not taken: the opening";
        const terminal = await this.open(session, isFork);
        const { queued } = this.queue(terminal.sessionId);
        this.at = "the message that is not taken: the message";
        await terminal.prompt(text);
        await terminal.quit();
        this.at = "the message that is not taken: it was taken";
        if (this.queue(terminal.sessionId).queued > queued) throw new Error(this.at);
        this.at = "the message that is not taken: the notice of it";
        if (notice !== undefined && !terminal.told.some((told) => notice.test(told)))
            throw new Error(this.at);
        return terminal.session;
    }

    /** The same while the daemon is stopped and its package is not there to be started. */
    async away(text: string, session: string, isFork?: boolean): Promise<string> {
        this.at = "the stop of the daemon";
        await this.install.stopDaemon(this.user.dataDir);
        const payload = this.install.package("host-linux-x64-gnu");
        renameSync(payload, `${payload}.away`);
        try {
            return await this.refused(text, session, undefined, isFork);
        } finally {
            renameSync(`${payload}.away`, payload);
        }
    }

    /** The memory block of the first request of a new session. */
    async nextSession(): Promise<string> {
        this.at = "the next session: the opening";
        const terminal = await this.open();
        this.at = "the next session: its first request";
        const before = requestsFor(this.peer, QUESTION).length;
        await terminal.prompt(QUESTION);
        const first = requestsFor(this.peer, QUESTION)[before];
        if (!first) throw new Error(this.at);
        return memoryBlock(first);
    }

    async end(): Promise<void> {
        for (const terminal of this.terminals) await terminal.close().catch(() => undefined);
        // A daemon that did not stop keeps its root.
        await this.install.stopDaemon(this.user.dataDir);
        this.user.remove();
    }
}

export const SITUATIONS: Readonly<Record<string, (own: Case, text: string) => Promise<unknown>>> = {
    plain: (own, text) => own.sitting("the session", text),
    /** The configuration's directory cannot be reached while the message is typed, and can be behind it. */
    "lost-configuration-home": async (own, text) => {
        own.loseHome();
        const session = await own.sitting("the session", text);
        own.findHome();
        await own.sitting("the session behind the repair", undefined, session);
    },
    /** Every directory on the way is there, and no daemon can be reached while the message is typed. */
    "configuration-home-through-dots": async (own, text) => {
        own.loseHome();
        own.findHome();
        const session = await own.sitting("the session");
        await own.away(text, session);
        await own.sitting("the session behind it", undefined, session);
    },
    "token-in-a-switch": async (own, text) => {
        const session = await own.sitting("the session");
        const putBack = own.putToken();
        await own.typed(text, session);
        putBack();
        await own.sitting("the session behind the repair", undefined, session);
    },
    fork: async (own, text) => {
        const parent = await own.sitting("the parent", text);
        await own.sitting("the fork", undefined, parent, true);
    },
    /** The folder is moved and a link left in its place, so the session belongs to another folder than the one it is in. */
    "fork-refused-parent": async (own, text) => {
        const parent = await own.sitting("the parent");
        renameSync(own.user.workdir, `${own.user.workdir}-moved`);
        symlinkSync(`${own.user.workdir}-moved`, own.user.workdir);
        // The script runs on a build with a change and on one without, so the words stand in the notice of both.
        await own.refused(
            text,
            parent,
            /not (?:queued|kept) for new memory here\. Eidnara can still keep other records of the session for this folder/,
        );
        await own.sitting("the fork", undefined, parent, true);
    },
    "fork-lost-parent": async (own, text) => {
        const parent = await own.sitting("the parent");
        const fork = await own.away(text, parent, true);
        rmSync(parent);
        await own.sitting("the fork", undefined, fork);
    },
    "settings-changed": async (own, text) => {
        const session = await own.sitting("the session");
        await own.away(text, session);
        const settings = JSON.parse(readFileSync(own.user.settingsFile, "utf8"));
        writeFileSync(own.user.settingsFile, JSON.stringify({ ...settings, protected_tags: 2 }));
        await own.sitting("the session behind the change", undefined, session);
    },
    /** The message is read for memory. Then the user deletes the session in Pi, and what is stored of it. */
    "forgotten-session": async (own, text) => own.forget(await own.sitting("the session", text)),
    /** The same while the message still waits, which is read in the project's next session otherwise. */
    "forgotten-unread": async (own, text) => {
        const session = await own.sitting("the session");
        const goOn = await own.unread(text, session);
        await own.forget(session);
        goOn();
        await own.sitting("the session behind it");
    },
};

export interface Count {
    /** Messages with a rule whose case was not read. */
    notRead: number;
    rulesNotRead: number;
    rules: number;
    arrived: number;
}

export interface CountOptions {
    readonly release: string;
    readonly situations: readonly string[];
    readonly atOnce: number;
    /** What the extractor names of a message, where that is not each of its rules. */
    readonly named?: (message: Message) => readonly string[];
    readonly say?: (line: string) => void;
}

export async function count(
    messages: readonly Message[],
    { release, situations, atOnce, named = ({ rules }) => rules, say = console.log }: CountOptions,
): Promise<Map<string, Count>> {
    const pi = piClosureEntrypoint(ensurePiInstall());
    const counts = new Map(
        situations.map((name) => [name, { notRead: 0, rulesNotRead: 0, rules: 0, arrived: 0 }]),
    );
    const waiting = situations.flatMap((name) =>
        messages.filter(({ rules }) => rules.length > 0).map((message) => [name, message] as const),
    );
    const read = async (install: Install, name: string, message: Message): Promise<void> => {
        const own = counts.get(name) as Count;
        own.rules += message.rules.length;
        const peer = new BedrockPeer(CREDENTIALS);
        const walk = new Case(
            peer,
            install,
            piUser(install, peer, () => pi),
        );
        try {
            await peer.start();
            peer.captures = named(message).map((quote) => ({ category: "PROJECT_RULES", quote }));
            walk.at = "a label that is not in the message word for word";
            if (!message.rules.every((rule) => message.text.includes(rule))) throw new Error();
            await SITUATIONS[name]?.(walk, message.text);
            const block = await walk.nextSession();
            own.arrived += message.rules.filter((rule) => stands(block, rule)).length;
        } catch {
            own.notRead += 1;
            own.rulesNotRead += message.rules.length;
            say(`NOT READ: ${message.id}, ${name}, ${walk.at}`);
        } finally {
            await walk.end().catch(() => say(`LEFT BEHIND: ${message.id}, ${name}`));
            await peer.stop();
        }
    };
    const lane = async (): Promise<void> => {
        const install = new Install();
        try {
            install.replaceWith(release);
            for (let next = waiting.shift(); next; next = waiting.shift())
                await read(install, ...next);
        } finally {
            install.remove();
        }
    };
    const restore = isolateLogin();
    await Promise.all(Array.from({ length: atOnce }, lane)).finally(restore);
    return counts;
}

/** Leaves the children of this process nothing of the login's: no key, no Pi that it runs in, and a home of their own. */
function isolateLogin(): () => void {
    const restore = isolateProviderEnv();
    const home = mkdtempSync(join(tmpdir(), "eidnara-home-"));
    const saved = { ...process.env };
    for (const name of Object.keys(process.env)) if (/^PI_/.test(name)) delete process.env[name];
    process.env.HOME = home;
    return () => {
        Object.assign(process.env, saved);
        restore();
        rmSync(home, { recursive: true, force: true });
    };
}

async function main(): Promise<number> {
    const release = process.env.EIDNARA_E2E_UPDATE_TO ?? "";
    const file = process.env.EIDNARA_E2E_MESSAGES ?? "";
    const chosen = [...new Set(process.argv.slice(2))];
    const atOnce = Number(process.env.AT_ONCE ?? 3);
    const situations = chosen.length > 0 ? chosen : Object.keys(SITUATIONS);
    const node = pinnedNodeOnPath();
    const wrong = [
        ...(release === "" || missingPackages(release).length > 0
            ? ["EIDNARA_E2E_UPDATE_TO names no install"]
            : []),
        ...(!existsSync(file) ? ["EIDNARA_E2E_MESSAGES names no file"] : []),
        ...situations
            .filter((name) => !Object.hasOwn(SITUATIONS, name))
            .map((name) => `no ${name}`),
        ...(Number.isInteger(atOnce) && atOnce > 0 ? [] : ["AT_ONCE is no number of cases"]),
        ...(node.ok ? [] : [node.reason]),
        ...(detectPiPrereqs().ok ? [] : ["the Pi of this tree, its plugin or node is missing"]),
    ];
    if (wrong.length > 0) {
        console.error(`NOT READ: ${wrong.join("; ")}`);
        return 1;
    }
    let messages: Message[];
    try {
        messages = readMessages(file);
    } catch (error) {
        // The error of a file that cannot be opened holds its path.
        const { code, message } = error as NodeJS.ErrnoException;
        console.error(`NOT READ: ${code ?? message}`);
        return 1;
    }
    const counts = await count(messages, { release, situations, atOnce });
    const withRule = messages.filter(({ rules }) => rules.length > 0).length;
    console.table(
        Object.fromEntries(
            [...counts].map(([name, { notRead, rulesNotRead, rules, arrived }]) => [
                name,
                {
                    messages: messages.length,
                    "with a rule": withRule,
                    rules,
                    "in the next session": arrived,
                    "not there": rules - rulesNotRead - arrived,
                    "rules not read": rulesNotRead,
                    "messages not read": notRead,
                },
            ]),
        ),
    );
    return [...counts.values()].some(({ notRead }) => notRead > 0) || withRule === 0 ? 1 : 0;
}

if (import.meta.main) {
    // The text of an error can hold a message.
    const fail = () => {
        console.error("NOT READ: a step failed outside of each case");
        process.exit(1);
    };
    process.on("uncaughtException", fail).on("unhandledRejection", fail);
    process.exit(await main());
}
