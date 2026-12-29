/**
 * What the stores still have of a session that its user deletes in Pi's own list, and what `/eidnara-forget` leaves of it,
 * with the packages of one release.
 *
 *     bun release-checks/deleted-in-pi.ts INSTALL
 *
 * INSTALL is a directory in which `npm install` of the tarballs of a release ran. Pi, the plugin and the daemon are real.
 * The model is a peer of this process, and no request leaves the machine.
 *
 * Two sessions of one project are talked until each has a summary and a memory. The user deletes the first one as Pi has
 * it: `/resume`, the words of the session, Ctrl+D, Enter. Then the walk counts, in every SQLite file that Eidnara has,
 * the rows that name each session, those that hold words typed in it, and the memories made of the rule that was typed
 * there. The command is asked twice, with `no` and with `yes`, and the same is counted behind each, in a new session
 * behind that, and once more with the daemon stopped.
 *
 * It ends with 0 where nothing goes ahead of the `yes`; where behind it the deleted session has no summary, no row of the
 * memory store names it, and its words stand in the memories alone and in what other sessions were shown of these; where
 * the rule of each session has as many memories at each count as at the first, and one at least, and the new session is
 * shown both rules; and where the session that stays is named by the same rows from the first count to the last.
 */
import { Database } from "bun:sqlite";
import { closeSync, existsSync, openSync, readdirSync, readSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import {
    ensurePiInstall,
    piClosureEntrypoint,
    pinnedNodeOnPath,
} from "../src/bedrock-peer/harness-runtime";
import { CREDENTIALS, isolateProviderEnv, MODEL, waitFor } from "../src/bedrock-peer/scenario";
import { BedrockPeer } from "../src/bedrock-peer/server";
import { Ends, Install, missingPackages, piUser, Store } from "../src/installed-update";

/** A start copies the payload before a session has a daemon. */
const START_MS = 240_000;
const TURN_MS = 60_000;
/** How long the daemon has for a summary, and for the memory of what was typed. */
const CALLS_MS = 60_000;
const SETTLE_MS = 3_000;
const LITTLE = 3_000;
const FULL = 27_000;
const BALLAST = "ballast words ".repeat(400);
const CTRL_D = "\x04";
const ENTER = "\r";
const ESCAPE = "\x1b";
const COMMAND = "eidnara-forget";

interface Talked {
    readonly name: string;
    /** Stands in each prompt of the session and in nothing else. */
    readonly mark: string;
    readonly id: string;
    readonly file: string;
}

const install = resolve(process.argv[2] ?? "");
const node = pinnedNodeOnPath();
const missing = process.argv[2] ? missingPackages(install) : ["the argument"];
if (missing.length > 0 || !node.ok) {
    const reason = node.ok ? "" : node.reason;
    console.error(`NOT READ: missing ${missing.join(", ") || "nothing"}; ${reason}`);
    process.exit(1);
}

/** The SQLite files under `root`, by their first bytes. */
function databases(root: string): string[] {
    const magic = "SQLite format 3\0";
    return readdirSync(root, { recursive: true, withFileTypes: true })
        .filter((entry) => entry.isFile())
        .map((entry) => join(entry.parentPath, entry.name))
        .filter((path) => {
            const head = Buffer.alloc(magic.length);
            // The daemon runs, and a file of its can go between the list and the look.
            if (!existsSync(path)) return false;
            const file = openSync(path, "r");
            try {
                readSync(file, head, 0, head.length, 0);
            } finally {
                closeSync(file);
            }
            return head.toString("latin1") === magic;
        })
        .sort();
}

/** In each table of each file under `root`, how many rows hold `text` in a column, where there are any. */
function rowsWith(root: string, text: string): Map<string, number> {
    const found = new Map<string, number>();
    for (const path of databases(root)) {
        const db = new Database(path, { readonly: true });
        try {
            db.run("PRAGMA busy_timeout = 5000");
            const tables = db
                .query<{ name: string }, []>(
                    "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
                )
                .all();
            for (const { name } of tables) {
                const table = `"${name.replaceAll('"', '""')}"`;
                let count = 0;
                try {
                    const columns = db
                        .query<{ name: string }, []>(`PRAGMA table_info(${table})`)
                        .all()
                        .map((column) => `"${column.name.replaceAll('"', '""')}"`);
                    // A text and the bytes of one are both looked through.
                    const holds = columns.map((column) => `instr(CAST(${column} AS BLOB), ?1) > 0`);
                    const sql = `SELECT count(*) AS count FROM ${table} WHERE ${holds.join(" OR ")}`;
                    count =
                        db.query<{ count: number }, [Uint8Array]>(sql).get(Buffer.from(text))
                            ?.count ?? 0;
                } catch (error) {
                    // A table of an index that this SQLite does not know. Its text stands in the tables beside it.
                    found.set(`${relative(root, path)} ${name}: ${error}`, 0);
                }
                if (count > 0) found.set(`${relative(root, path)} ${name}`, count);
            }
        } finally {
            db.close();
        }
    }
    return found;
}

const ruleOf = (mark: string): string => `Name each module of the build ${mark}-rule.`;
/** How many memories hold `text`, by the rows of the one table that has their statements. */
const memoriesOf = (rows: Map<string, number>): number =>
    [...rows].reduce((sum, [table, count]) => sum + (/ decisions$/.test(table) ? count : 0), 0);
const shown = (rows: Map<string, number>): string =>
    [...rows].map(([table, count]) => `${table} ${count}`).join(", ") || "none";
const total = (rows: Map<string, number>): number =>
    [...rows.values()].reduce((sum, count) => sum + count, 0);

const restore = isolateProviderEnv();
const ends = new Ends();
let failed = false;
try {
    const peer = new BedrockPeer(CREDENTIALS);
    peer.conversationInputTokens = LITTLE;
    await peer.start();
    ends.add(() => peer.stop());
    const packages = new Install();
    ends.add(() => packages.remove());
    packages.replaceWith(install);
    const pinned = piClosureEntrypoint(ensurePiInstall());
    const user = piUser(packages, peer, () => pinned);
    ends.add(() => user.remove());
    ends.add(() => packages.stopDaemon(user.dataDir));
    const store = new Store(user.dataDir);

    const talk = async (name: string, mark: string): Promise<Talked> => {
        const rule = ruleOf(mark);
        peer.captures = [{ category: "PROJECT_RULES", quote: rule }];
        peer.conversationInputTokens = LITTLE;
        const terminal = await user.open();
        ends.add(() => terminal.close());
        await waitFor(
            "a daemon that takes messages",
            async () => {
                await terminal.prompt(`Good morning, ${mark}.`);
                return store.queue(terminal.sessionId).queued > 0 || undefined;
            },
            START_MS,
            terminal.log,
        );
        await terminal.prompt(rule);
        for (let turn = 1; turn <= 6; turn += 1)
            await terminal.prompt(`Filler ${turn} of ${mark}: ${BALLAST}`);
        peer.conversationInputTokens = FULL;
        for (let turn = 1; turn <= 3; turn += 1) {
            await terminal.prompt(`Go on ${turn} with ${mark}: ${BALLAST}`);
            await Bun.sleep(CALLS_MS / 6);
        }
        await waitFor(
            "a summary, and nothing that waits to be read for memory",
            () =>
                (store.summaries(terminal.sessionId).length > 0 &&
                    store.queue(terminal.sessionId).waiting === 0) ||
                undefined,
            CALLS_MS,
            terminal.log,
        );
        await terminal.quit();
        return { name, mark, id: terminal.sessionId, file: terminal.session };
    };
    const sessions = [
        await talk("the session that is deleted", "qzgone"),
        await talk("the session that stays", "qzstays"),
    ] as const;
    const look = ({ id, mark }: Talked) => ({
        summaries: store.summaries(id).length,
        named: rowsWith(user.dataDir, id),
        typed: rowsWith(user.dataDir, mark),
        memories: memoriesOf(rowsWith(user.dataDir, ruleOf(mark))),
    });
    const [firstOfGone, firstOfStays] = [look(sessions[0]), look(sessions[1])];
    const judge = (what: string, holds: boolean): void => {
        if (holds) return;
        failed = true;
        console.log(`  AGAINST THE LIST: ${what}`);
    };
    const isSame = (one: ReturnType<typeof look>, other: ReturnType<typeof look>): boolean =>
        one.summaries === other.summaries && shown(one.named) === shown(other.named);
    const count = (when: string, isDeleted = false): void => {
        console.log(`\n${when}`);
        const looks = sessions.map((session) => {
            const found = look(session);
            const { summaries, named, typed, memories } = found;
            const { name, file } = session;
            console.log(
                `  ${name}: Pi's file ${existsSync(file) ? "is there" : "is GONE"}, ${summaries} summaries, ${memories} memories of its rule` +
                    `\n    rows that name it: ${total(named)} (${shown(named)})` +
                    `\n    rows with what was typed there: ${total(typed)} (${shown(typed)})`,
            );
            return found;
        });
        const [gone, stays] = looks as [ReturnType<typeof look>, ReturnType<typeof look>];
        judge("the session that stays has other rows", isSame(stays, firstOfStays));
        for (const [now, first] of [
            [gone, firstOfGone],
            [stays, firstOfStays],
        ] as const)
            judge(
                `${now.memories} memories of a rule, and ${first.memories} at first`,
                now.memories > 0 && now.memories === first.memories,
            );
        if (!isDeleted) {
            judge("the session has other rows ahead of a yes", isSame(gone, firstOfGone));
            return;
        }
        judge("the deleted session has a summary", gone.summaries === 0);
        const isOfStore = (table: string) => table.includes("store.db ");
        judge("the memory store names it", ![...gone.named.keys()].some(isOfStore));
        const isOfMemory = (table: string) => / (?:decisions|cache_state)$/.test(table);
        judge("its words stand elsewhere", [...gone.typed.keys()].every(isOfMemory));
    };
    console.log(`Pi of ${install}`);
    count("with both sessions ended");

    peer.conversationInputTokens = LITTLE;
    peer.captures = [];
    const pi = user.atTerminal();
    ends.add(() => pi.close());
    const until = (what: string, text: string, from = 0): Promise<unknown> =>
        waitFor(
            what,
            () => pi.text().slice(from).includes(text) || undefined,
            TURN_MS,
            () => pi.text().slice(-3_000),
        );
    await until("Pi's prompt", MODEL);
    const [gone] = sessions;
    let from = pi.text().length;
    await pi.say("/resume");
    await until("Pi's list of sessions", "Resume Session", from);
    // The list is read from the files, and its search looks through what was said in each.
    await Bun.sleep(SETTLE_MS);
    pi.press(`"${gone.mark}-rule"`);
    await Bun.sleep(SETTLE_MS);
    from = pi.text().length;
    pi.press(CTRL_D);
    await until("Pi's question", "Delete session?", from);
    pi.press(ENTER);
    await waitFor(
        "the end of the file",
        () => !existsSync(gone.file) || undefined,
        TURN_MS,
        () => pi.text().slice(-3_000),
    );
    await Bun.sleep(SETTLE_MS);
    pi.press(ESCAPE);
    await Bun.sleep(SETTLE_MS);
    const turn = async (text: string): Promise<void> => {
        const answers = peer.callers().filter((caller) => caller === "conversation").length;
        await pi.say(text);
        await waitFor(
            "an answer",
            () =>
                peer.callers().filter((caller) => caller === "conversation").length > answers ||
                undefined,
            TURN_MS,
            () => pi.text().slice(-3_000),
        );
        await Bun.sleep(SETTLE_MS);
    };
    await turn("Good evening.");
    count("behind the deletion in Pi's list, and one turn in another session");

    for (const [word, told] of [
        ["no", "Nothing was deleted."],
        ["yes", "Deleted: "],
    ] as const) {
        from = pi.text().length;
        await pi.say(`/${COMMAND}`);
        await until("the question of the command", "Type yes to delete:", from);
        const asked = pi.text().slice(from).replace(/─+/g, "─").replace(/\s+/g, " ").trim();
        from = pi.text().length;
        await pi.say(word);
        await until("the answer of the command", told, from);
        await Bun.sleep(SETTLE_MS);
        count(`behind /${COMMAND} and "${word}"`, word === "yes");
        if (word === "yes") console.log(`  it had asked: ${asked.slice(-1_500)}`);
    }
    from = pi.text().length;
    await pi.say(`/${COMMAND}`);
    await until(
        "the answer where none is gone",
        "no session of this project whose file is gone",
        from,
    );

    // Pi says so once the new session stands.
    from = pi.text().length;
    await pi.say("/new");
    await until("a new session", "New session started", from);
    await turn("Good night.");
    const last = peer.requests.filter(({ caller }) => caller === "conversation").at(-1)?.request;
    const sent = `${last?.system}\n${last?.messages}`;
    for (const { name, mark } of sessions)
        judge(`the next session is not shown the rule of ${name}`, sent.includes(ruleOf(mark)));
    count("behind a turn in a new session, which was shown the memories", true);
    await pi.quit();
    await packages.stopDaemon(user.dataDir);
    count("with the daemon stopped", true);
} catch (error) {
    failed = true;
    console.log(`NOT READ: ${error}`);
} finally {
    await ends.run();
    restore();
}
process.exit(failed ? 1 : 0);
