import { describe, expect, it, spyOn } from "bun:test";
import {
    chmodSync,
    existsSync,
    lstatSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";
import { shellQuote } from "@eidnara/opencode/shared/shell-quote";
import type { CapturedBedrockRequest } from "../src/bedrock-peer/server";
import { roomFault } from "../src/retention-sessions";
import { requireNothingAbove } from "../src/rust-runner/data-root";
import { RULE as DECISION, shownAs } from "../src/standing-rules";
import {
    asksOfDecision,
    CELLS,
    type Cell,
    enterOwn,
    extraction,
    hostTask,
    type Memory,
    makePlace,
    nameOf,
    readAll,
    runCells,
    type World,
} from "./typed-walk";

/** What a scripted world does otherwise than a sound one. */
interface Fault {
    /** The restart, by its number, through which the daemon runs on. */
    keepsAt?: number;
    /** The second restart loses what is stored, and not what waits. */
    losesStore?: true;
    /** The held answer comes ahead of the session's end, as it does behind a delay. */
    releasesFirst?: true;
    /** A statement that is read behind its correction is read, and nothing is stored of it. */
    dropsLate?: true;
    /** In a folder of the checkout OpenCode keeps a project of its own, as it did before #2384. */
    keepsFolderApart?: true;
    /** The correction is read, and nothing is stored of it. */
    dropsCorrection?: true;
    /** The world does not open, or does not close, with an error of this text. */
    opens?: string;
    closes?: string;
    /** The rules that a block shows, in place of the stored ones. */
    block?: (stored: string[], session: number) => string[];
    /** What the tool mode reads, in place of what is stored. */
    tools?: (stored: Memory[]) => Memory[];
    /** What the host's task prints once it goes on, in place of what is stored. */
    task?: { told?: string; content?: Memory; beside?: readonly unknown[] };
    /** The script of the first start of the host's task, in place of one that waits at the half-way line. */
    taskBegins?: string;
    /** The request's body, in place of the usual one. */
    body?: (block: string) => { system: string; messages: string };
}

/** What a closed world leaves: the record of its late reading, and each act of the walk. */
interface Left {
    readonly record: readonly string[];
    readonly acts: readonly string[];
}

const blockOf = (rules: readonly string[]): string =>
    `<project-memory>\n<PROJECT_RULES>\n${rules.map((rule, at) => `m${at}: ${rule}`).join("\n")}\n</PROJECT_RULES>\n</project-memory>`;

/** A host's task that a shell runs in the example's place, by the walk's own reader of it. */
const shell = (script: string, ...args: string[]) =>
    hostTask("sh", ["-c", script, ...args], { PATH: process.env.PATH });
/** Says the half-way line and waits for the end of its input, as the example does. */
const HALF_WAY = "echo 'resumed_task: half way; the state is in `task.json`' >&2; exec cat";
const NOTHING_FOUND = "echo 'resumed_task: the Find named no result' >&2; exit 1";

/**
 * The cell's world with a list of rules in place of the store. What is typed is read by the script's own extractor, and
 * a named rule gives way. A message is read once somebody waits for it, in OpenCode behind a turn of the open session, and
 * a session that ends ahead of that leaves it. A decision that is read behind its correction leaves it, and the tool mode
 * finds both. The answer of a turn joins the queue behind what was typed, at the latest where its session ends. One session
 * is open at a time, and no restart falls into one.
 */
function scripted(cell: Cell, fault: Fault, closed: Left[]): World {
    const lists = { checkout: [] as string[], folder: [] as string[] };
    const waiting = { Pi: [] as string[], OpenCode: [] as string[] };
    const late: string[] = [];
    const answers: string[] = [];
    const completed = { Pi: 0, OpenCode: 0 };
    const record: string[] = [];
    const acts: string[] = [];
    const asked = Promise.withResolvers<void>();
    let restarts = 0;
    let daemon = 1;
    let sessions = 0;
    let harness: keyof typeof waiting = "Pi";
    let isOpen = false;
    let hasTurn = false;
    let isHeld = false;
    let used: string | undefined;
    /** Whether the fault keeps OpenCode's memory of this place apart. */
    const isApart = cell.place === "below" && fault.keepsFolderApart === true;
    const isOfFolder = () => isApart && harness === "OpenCode";
    const list = () => (isOfFolder() ? lists.folder : lists.checkout);
    /** Reads the oldest message that waits in the open session's harness. */
    const readNext = () => {
        const text = waiting[harness].shift();
        if (text === undefined || (harness === "OpenCode" && !hasTurn))
            throw new Error("nothing is read here");
        completed[harness] += 1;
        const rules = list();
        const prompt = {
            messages: [{ id: "u", role: "user", text }],
            existing_memories: rules.map((content, at) => ({ id: `r${at}`, content })),
        };
        const [decided] = JSON.parse(extraction(JSON.stringify(prompt), record, cell)).decisions;
        for (const { quote, replaces } of decided.memories) {
            const at = prompt.existing_memories.findIndex(({ id }) => id === replaces);
            if (replaces !== undefined && at < 0)
                throw new Error(`no rule was offered as ${replaces}`);
            if (at >= 0 && quote === DECISION.quote) {
                if (!fault.dropsLate) late.push(`User stated: ${quote}`);
                continue;
            }
            if (at >= 0) rules.splice(at, 1);
            if (quote !== DECISION.quote && fault.dropsCorrection) continue;
            rules.push(`User stated: ${quote}`);
        }
    };
    const countOf = (of: (name: keyof typeof waiting) => number) =>
        isApart ? of(harness) : of("Pi") + of("OpenCode");
    const queue = () => ({
        pending: countOf((name) => waiting[name].length),
        completed: countOf((name) => completed[name]),
    });
    const refuseOpenSession = () => {
        if (isOpen) throw new Error("a session is open");
    };
    return {
        record,
        daemon: () => String(daemon),
        async restart() {
            refuseOpenSession();
            restarts += 1;
            if (restarts !== fault.keepsAt) daemon += 1;
            if (restarts === 2 && fault.losesStore) lists.checkout.length = 0;
        },
        async open(name) {
            refuseOpenSession();
            [isOpen, hasTurn, harness] = [true, false, name];
            sessions += 1;
            acts.push(`${name} on daemon ${daemon}`);
        },
        async say(text) {
            acts.push(text);
            hasTurn = true;
            const rules = [...list()];
            const block = blockOf(fault.block?.(rules, sessions) ?? rules);
            const { system, messages } = fault.body?.(block) ?? { system: "", messages: block };
            waiting[harness].push(...answers.splice(0), text);
            answers.push("the answer");
            // The request for an extraction comes behind the turn.
            if (isHeld)
                setImmediate(() => {
                    record.push("extraction asked");
                    if (fault.releasesFirst) record.push("answer released");
                    asked.resolve();
                });
            const request = { system, messages: `${messages}\n${text}` };
            return { request } as unknown as CapturedBedrockRequest;
        },
        async stored(rule) {
            while (!list().includes(shownAs(rule))) readNext();
        },
        async queue() {
            return queue();
        },
        async drained(goal) {
            while (queue().pending > goal.pending || queue().completed < goal.completed) {
                if (waiting[harness].length === 0) waiting[harness].push(...answers.splice(0));
                readNext();
            }
        },
        hold() {
            isHeld = true;
            return {
                asked: () => asked.promise,
                release() {
                    isHeld = false;
                    if (!fault.releasesFirst) record.push("answer released");
                },
            };
        },
        async end() {
            if (isHeld) record.push("session ended");
            waiting[harness].push(...answers.splice(0));
            isOpen = false;
            acts.push("end");
        },
        async read(query) {
            acts.push("read");
            const found = [...late, ...[...lists.checkout].reverse()].filter((rule) =>
                query.split(" ").some((word) => rule.includes(word)),
            );
            const memories = found.map((summary) => ({ summary, rationale: "" }));
            return fault.tools?.(memories) ?? memories;
        },
        task: {
            begin() {
                refuseOpenSession();
                acts.push("the task begins");
                [used] = lists.checkout;
                return shell(fault.taskBegins ?? (used ? HALF_WAY : NOTHING_FOUND)).begin();
            },
            resume() {
                refuseOpenSession();
                acts.push(`the task goes on, on daemon ${daemon}`);
                const [summary = ""] = lists.checkout;
                const told = summary === used ? "content" : "changed";
                const others = told === "content" ? lists.checkout.slice(1) : [];
                const beside = others.length > 0 ? { beside: others } : {};
                const content = { summary, rationale: "" };
                const printed = { told, content, ...beside, ...fault.task };
                return shell('printf "%s\\n" "$0"', JSON.stringify(printed)).resume();
            },
        },
        async close() {
            closed.push({ record, acts });
            if (fault.closes) throw new Error(fault.closes);
        },
    };
}

/** Runs `cells` in scripted worlds, of which the first has the fault, and gives what the script printed. */
async function run(cells: readonly Cell[], fault: Fault = {}) {
    const lines: string[] = [];
    const closed: Left[] = [];
    const errors = spyOn(console, "error").mockImplementation(() => undefined);
    try {
        const open = async (cell: Cell) => {
            if (cell === cells[0] && fault.opens) throw new Error(fault.opens);
            return scripted(cell, cell === cells[0] ? fault : {}, closed);
        };
        const status = await runCells(cells, open, (line) => lines.push(line));
        expect(lines.shift()).toBe(
            "The host's task is the example `resumed_task`; it stands in the place of another system's host.",
        );
        return { status, lines, closed };
    } finally {
        errors.mockRestore();
    }
}

const [PI_FIRST, OPENCODE_FIRST] = CELLS as [Cell, Cell];
/** A marker of the tests' own, which stands also once the table has none. */
const LATE = {
    ticket: 1,
    clause: "a fault",
    shows: ["nothing", "the correction", "the decision and the correction"],
} as const;
const EARLY = CELLS.filter(({ endsEarly }) => endsEarly).map((cell) => ({ ...cell, limit: LATE }));
const decision = shownAs(DECISION);
const TASK = "the correction by the host's task, told `changed`";
const RETRIEVED = `the decision, then the correction, and the correction by the tool mode's Read, and ${TASK}`;
const PASSED = "retrieved, retrieved, and used by the host's task, resumed and told `changed`";

describe("the typed walk", () => {
    it("has twelve cells, prints a line for each and one with the counts, and ends with 0 in a sound world", async () => {
        expect(new Set(CELLS.map(nameOf)).size).toBe(12);
        const { status, lines, closed } = await run(CELLS);
        const late =
            "known limit: the tool mode's Read finds a statement read late beside the correction";
        const beside = PASSED.replace("`changed`", "`content` with 1 beside it");
        expect(lines).toEqual([
            `Pi first, at a checkout's root: ${PASSED}`,
            `OpenCode first, at a checkout's root: ${PASSED}`,
            `Pi first, in a directory with no repository: ${PASSED}`,
            `OpenCode first, in a directory with no repository: ${PASSED}`,
            `Pi first, in a directory with no repository, through a link: ${PASSED}`,
            `OpenCode first, in a directory with no repository, through a link: ${PASSED}`,
            `Pi first, two levels below a checkout's root: ${PASSED}`,
            `OpenCode first, two levels below a checkout's root: ${PASSED}`,
            `Pi first, at a checkout's root, the first session ends early: ${late}`,
            `OpenCode first, at a checkout's root, the first session ends early: ${late}`,
            `Pi first, at a checkout's root, the model names no rule: ${beside}`,
            `OpenCode first, at a checkout's root, the model names no rule: ${beside}`,
            "12 cells as expected, 2 of them known limits",
        ]);
        expect(status).toBe(0);
        expect(closed).toHaveLength(12);
        const first = closed[0]?.acts;
        const ask = "What is left to do here?";
        const change = "Name every temporary file with the prefix kw83.";
        expect(first).toEqual([
            ...["Pi on daemon 1", DECISION.typed, "end", "the task begins"],
            ...["OpenCode on daemon 2", ask, change, "end"],
            ...["Pi on daemon 3", ask, "read", "end", "the task goes on, on daemon 3"],
        ]);
        // A cell with a known limit runs no task.
        const tasks = closed.map(
            ({ acts }) => acts.filter((act) => act.includes("the task")).length,
        );
        expect(tasks).toEqual([2, 2, 2, 2, 2, 2, 2, 2, 0, 0, 2, 2]);
    });

    it("fails a cell whose block shows the later rule above the earlier one", async () => {
        const beside = CELLS.filter(({ namesNone }) => namesNone);
        const block: Fault["block"] = (rules, session) =>
            session === 3 ? [...rules].reverse() : rules;
        const { status, lines } = await run(beside, { block });
        const [expected, read] = (lines[0] ?? "").split("; read ");
        expect(expected).toContain("then the decision and the correction, and");
        expect(read).toContain("then the correction and the decision, and");
        expect(lines.at(-1)).toBe("1 cells as expected, 0 of them known limits");
        expect(status).toBe(1);
    });

    it("fails a cell whose task prints the earlier rule and names no other beside it", async () => {
        const beside = CELLS.filter(({ namesNone }) => namesNone);
        const { status, lines } = await run(beside, { task: { beside: [] } });
        const [expected, read] = (lines[0] ?? "").split("; read ");
        expect(expected).toContain("told `content` with 1 beside it");
        expect(read).toMatch(/told `content`$/);
        expect(status).toBe(1);
    });

    it.each<[string, Fault, string]>([
        [
            "the second harness lacks the decision",
            { block: (rules, session) => (session === 2 ? [] : rules) },
            "nothing, then the correction, and the correction",
        ],
        [
            "the second harness shows the decision with words of another",
            {
                block: (rules, session) =>
                    session === 2 ? [`${decision} Not on Fridays.`] : rules,
            },
            "a word of the decision, then the correction, and the correction",
        ],
        [
            "the second harness shows the decision with a line of its own behind it",
            {
                block: (rules, session) =>
                    session === 2 ? [`${decision}\n  Not on Fridays.`] : rules,
            },
            "a word of the decision, then the correction, and the correction",
        ],
        [
            "the first harness shows the correction with words of another",
            {
                block: (rules, session) =>
                    session === 3 ? rules.map((rule) => `${rule} Not on Fridays.`) : rules,
            },
            "the decision, then a word of the correction, and the correction",
        ],
        [
            "the first harness shows the decision still",
            { block: (rules, session) => (session === 3 ? [decision] : rules) },
            "the decision, then the decision, and the correction",
        ],
        [
            "the first harness shows the old value beside the correction",
            { block: (rules, session) => (session === 3 ? [...rules, "it was zq17"] : rules) },
            "the decision, then a word of the decision and the correction, and the correction",
        ],
        [
            "the Read gives the decision beside the correction",
            { tools: (rules) => [{ summary: decision, rationale: "" }, ...rules] },
            "the decision, then the correction, and the decision and the correction",
        ],
        [
            "the Read gives the old value beside the correction",
            { tools: (rules) => rules.map((rule) => ({ ...rule, rationale: "it was zq17" })) },
            "the decision, then the correction, and a word of the decision and the correction",
        ],
        [
            "the Read gives the correction as a reason alone",
            { tools: (rules) => rules.map(({ summary }) => ({ summary: "", rationale: summary })) },
            "the decision, then the correction, and a word of the correction",
        ],
        [
            "the Read gives nothing",
            { tools: () => [] },
            "the decision, then the correction, and nothing",
        ],
    ])("fails and names the cell where %s", async (_name, fault, read) => {
        const { status, lines, closed } = await run([PI_FIRST, OPENCODE_FIRST], fault);
        const end = `by the tool mode's Read, and ${TASK}`;
        expect(lines).toEqual([
            `Pi first, at a checkout's root: expected the decision, then the correction, and the correction ${end}; read ${read} ${end}`,
            `OpenCode first, at a checkout's root: ${PASSED}`,
            "1 cells as expected, 0 of them known limits",
        ]);
        expect(status).toBe(1);
        expect(closed).toHaveLength(2);
    });

    const old: Memory = { summary: decision, rationale: "" };
    it.each<[string, Fault, string]>([
        [
            "prints the old value",
            { task: { content: old } },
            RETRIEVED.replace(TASK, "the decision by the host's task, told `changed`"),
        ],
        [
            "is told that the record is as it was",
            { task: { told: "content" } },
            RETRIEVED.replace(TASK, "the correction by the host's task, told `content`"),
        ],
        [
            "ends with no half-way line",
            { taskBegins: NOTHING_FOUND },
            "the host's task ended with no half-way line",
        ],
        [
            "ends by itself at its half-way line",
            { taskBegins: `trap '' TERM; ${HALF_WAY.replace("exec cat", "exit 0")}` },
            "the host's task ended by itself half way",
        ],
    ])("fails a cell whose host's task %s", async (_name, fault, read) => {
        const { status, lines, closed } = await run([PI_FIRST, OPENCODE_FIRST], fault);
        expect(lines).toEqual([
            `Pi first, at a checkout's root: expected ${RETRIEVED}; read ${read}`,
            `OpenCode first, at a checkout's root: ${PASSED}`,
            "1 cells as expected, 0 of them known limits",
        ]);
        expect(status).toBe(1);
        expect(closed).toHaveLength(2);
    });

    it("runs no task in a cell with a known limit, whatever its row without the limit states", async () => {
        const shows = ["nothing", "the correction", "the correction"] as const;
        const marked = { ...PI_FIRST, limit: { clause: "a fault", shows } };
        const block: Fault["block"] = (rules, session) => (session === 2 ? [] : rules);
        const { status, closed } = await run([marked], { block });
        expect(status).toBe(0);
        expect(closed[0]?.acts.filter((act) => act.includes("the task"))).toEqual([]);
    });

    it("starts no task behind a stop, and waits for no output that has no end or that a stray process holds open", async () => {
        const dir = mkdtempSync(join(tmpdir(), "walk-task-"));
        const pid = join(dir, "pid");
        try {
            const env = { PATH: process.env.PATH };
            const marks = hostTask("touch", [pid], env, { stop: AbortSignal.abort() });
            await expect(marks.begin()).rejects.toThrow();
            await expect(marks.resume()).rejects.toThrow();
            expect(existsSync(pid)).toBe(false);
            const script = 'echo "{}"; tail -f /dev/null & echo $! > "$0"';
            const strays = hostTask("sh", ["-c", script, pid], env, { drainMs: 50 });
            for (const start of [strays.begin, strays.resume]) {
                await expect(start()).rejects.toThrow();
                process.kill(Number(readFileSync(pid, "utf8")));
            }
            const endless = hostTask("sh", ["-c", "yes >&2 & exec yes"], env);
            await expect(endless.begin()).rejects.toThrow("no half-way line");
            await expect(endless.resume()).rejects.toThrow("the host's task ended with");
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    it("stops the host's task at its half-way line, and takes no answer of a start that failed", async () => {
        const dir = mkdtempSync(join(tmpdir(), "walk-task-"));
        try {
            const pid = join(dir, "it's a pid");
            await shell(`echo $$ > "$0"; ${HALF_WAY}`, pid).begin();
            const task = Number(readFileSync(pid, "utf8"));
            expect(() => process.kill(task, 0)).toThrow("ESRCH");
            const printed = JSON.stringify({ told: "changed", content: old });
            expect(await shell('printf "%s" "$0"', printed).resume()).toEqual(JSON.parse(printed));
            const failed = shell('printf "%s" "$0"; exit 1', printed).resume();
            await expect(failed).rejects.toThrow("the host's task ended with 1");
            const refused = shell("echo 'resumed_task: why' >&2; exit 1").begin();
            await expect(refused).rejects.toThrow("no half-way line\nresumed_task: why");
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    it.each([1, 2])("fails a cell whose daemon runs on through restart %i", async (keepsAt) => {
        const { status, lines, closed } = await run([PI_FIRST], { keepsAt });
        expect(lines[0]).toEndWith("; read the daemon was not restarted");
        expect(status).toBe(1);
        expect(closed).toHaveLength(1);
    });

    it.each<[Fault, number]>([
        [{ opens: RETRIEVED }, 1],
        [{ closes: RETRIEVED }, 2],
        [{ closes: "a daemon is left", keepsAt: 1 }, 2],
    ])("fails a cell for its first error, whatever that says: %j", async (fault, worlds) => {
        const { status, lines, closed } = await run([PI_FIRST, OPENCODE_FIRST], fault);
        const said = fault.keepsAt ? "the daemon was not restarted" : RETRIEVED;
        expect(lines).toEqual([
            `Pi first, at a checkout's root: expected ${RETRIEVED}; read ${said}`,
            `OpenCode first, at a checkout's root: ${PASSED}`,
            "1 cells as expected, 0 of them known limits",
        ]);
        expect(status).toBe(1);
        expect(closed).toHaveLength(worlds);
    });

    it("ends the first session early by an order of events, and fails where the answer comes first", async () => {
        const { status, closed } = await run(EARLY);
        const order = ["extraction asked", "session ended", "answer released"];
        const late = "decision read behind the stored correction";
        expect(closed.map(({ record }) => record)).toEqual([
            [...order, late],
            [...order, late],
        ]);
        const opened = closed.map(({ acts }) => acts.filter((act) => act.includes(" on daemon ")));
        expect(opened.map((names) => names.join(", "))).toEqual([
            "Pi on daemon 1, OpenCode on daemon 2, Pi on daemon 3, Pi on daemon 3",
            "OpenCode on daemon 1, Pi on daemon 2, OpenCode on daemon 3, OpenCode on daemon 3",
        ]);
        expect(status).toBe(0);
        const early = await run(EARLY, { releasesFirst: true });
        expect(early.lines[0]).toEndWith(
            '; read the order "extraction asked, answer released, session ended"',
        );
        expect(early.status).toBe(1);
    });

    it("fails in a folder of a checkout where OpenCode keeps a project of its own", async () => {
        const below = CELLS.filter(({ place }) => place === "below");
        const read = [];
        for (const cell of below) {
            const { status, lines } = await run([cell], { keepsFolderApart: true });
            expect(status).toBe(1);
            read.push(lines[0]?.split("; read ")[1]);
        }
        // The host's task reads the checkout's too, where OpenCode stored nothing as the first harness.
        expect(read).toEqual([
            "nothing, then the decision, and the decision by the tool mode's Read, and the decision by the host's task, told `content`",
            "the host's task ended with no half-way line",
        ]);
    });

    it("takes a correction that nobody stored for no known limit", async () => {
        for (const cell of EARLY)
            expect((await run([cell], { dropsCorrection: true })).status).toBe(1);
    });

    it("takes a decision that stands for no known limit where the restart lost its correction", async () => {
        for (const cell of EARLY) {
            const { status, lines } = await run([cell], { losesStore: true });
            expect(lines[0]).toEndWith("; read no decision read behind the stored correction");
            expect(status).toBe(1);
        }
    });

    it("fails under the limit marker once the Read finds the correction alone, and without it while it does not", async () => {
        for (const marked of EARLY) {
            const { limit: _, ...unmarked } = marked;
            const stays = { dropsLate: true } as const;
            expect((await run([marked])).status).toBe(0);
            expect(await run([marked], stays)).toMatchObject({
                status: 1,
                lines: [
                    expect.stringContaining(
                        "; read nothing, then the correction, and the correction by",
                    ),
                    "0 cells as expected, 0 of them known limits",
                ],
            });
            expect(await run([unmarked])).toMatchObject({
                status: 1,
                lines: [
                    expect.stringContaining(
                        "; read nothing, then the correction, and the decision and",
                    ),
                    "0 cells as expected, 0 of them known limits",
                ],
            });
            expect((await run([unmarked], stays)).status).toBe(0);
        }
    });

    it("reads the rules in the last block of a request's body, an old value in each, and no rule of a system text outside one", async () => {
        const system = `What stands in <project-memory> lasts. ${decision}`;
        const stale = blockOf([decision]);
        const bodies: [string, NonNullable<Fault["body"]>, number][] = [
            ["the guidance", (block) => ({ system, messages: block }), 0],
            ["the guidance alone", () => ({ system, messages: "" }), 1],
            [
                "an old value in a system text's block",
                (block) => ({
                    system: block.replace("</PROJECT_RULES>", "it was zq17\n</PROJECT_RULES>"),
                    messages: "",
                }),
                1,
            ],
            ["an old block in the system text", (block) => ({ system: stale, messages: block }), 1],
            [
                "a block that nothing opens",
                (block) => ({ system, messages: block.replace("<project-memory>\n", "") }),
                1,
            ],
            [
                "an empty block ahead",
                (block) => ({ system: "", messages: `${blockOf([])}\n${block}` }),
                0,
            ],
            [
                "an empty block behind",
                (block) => ({ system: "", messages: `${block}\n${blockOf([])}` }),
                1,
            ],
            ["old, new in it", (block) => ({ system: `${stale}\n${block}`, messages: "" }), 1],
            ["the block twice", (block) => ({ system: "", messages: `${block}\n${block}` }), 0],
            ["an old block ahead", (block) => ({ system: "", messages: `${stale}\n${block}` }), 1],
            ["an old block behind", (block) => ({ system: "", messages: `${block}\n${stale}` }), 1],
        ];
        for (const [name, body, status] of bodies)
            expect((await run([PI_FIRST], { body })).status, name).toBe(status);
    });

    it("holds an extraction for a message in which the user typed the decision, and for no other", () => {
        const prompt = (role: string, text: string, content = "") =>
            JSON.stringify({ messages: [{ role, text }], existing_memories: [{ content }] });
        expect(asksOfDecision(prompt("user", `${DECISION.typed} Thanks.`))).toBe(true);
        expect(asksOfDecision(prompt("assistant", DECISION.typed))).toBe(false);
        expect(asksOfDecision(prompt("user", "Go on.", DECISION.typed))).toBe(false);
    });

    it("reads each result of one whole Find, and takes a Find that can lack one for a failure", async () => {
        const calls: string[] = [];
        const content = (key: string) => ({ summary: `of ${key}`, rationale: "" });
        const reads = (count: number, outcome = "complete", revision = 7) =>
            readAll(async (name, args) => {
                calls.push(`${name} ${JSON.stringify(args)}`);
                const { key = "" } = args as { key?: string };
                const keys = [...Array(count).keys()].map((at) => `k${at}`);
                return {
                    sources: [{ outcome }],
                    results: keys.map((key) => ({ source: "memory", key, revision: 7 })),
                    outcome: "content",
                    revision,
                    content: content(key),
                };
            }, "two words");
        expect(await reads(2)).toEqual([content("k0"), content("k1")]);
        expect(calls).toEqual([
            'memory_find {"query":"two words","sources":["memory"],"limit":8}',
            'memory_read {"source":"memory","key":"k0","revision":7}',
            'memory_read {"source":"memory","key":"k1","revision":7}',
        ]);
        const lacks: Parameters<typeof reads>[] = [[8], [1, "partial"], [1, "complete", 8]];
        for (const lacking of lacks) await expect(reads(...lacking)).rejects.toThrow("memory_");
    });

    it("makes the places that the cells are named for", () => {
        const base = realpathSync(mkdtempSync(join(tmpdir(), "walk-places-")));
        process.env.GIT_DIR = join(base, "elsewhere");
        try {
            const at = (place: Parameters<typeof makePlace>[0]) => {
                const workdir = join(base, place);
                mkdirSync(workdir);
                return { workdir, entered: makePlace(place, workdir) };
            };
            const [root, bare, link, below] = [at("root"), at("bare"), at("link"), at("below")];
            expect([root.entered, bare.entered]).toEqual([root.workdir, bare.workdir]);
            expect(lstatSync(link.entered).isSymbolicLink()).toBe(true);
            expect(realpathSync(link.entered)).toBe(link.workdir);
            expect(relative(below.workdir, below.entered).split("/")).toHaveLength(2);
            const checkouts = [root, bare, link, below].map(({ workdir }) =>
                existsSync(join(workdir, ".git")),
            );
            expect(checkouts).toEqual([true, false, false, true]);
            expect(existsSync(join(base, "elsewhere"))).toBe(false);
        } finally {
            delete process.env.GIT_DIR;
            rmSync(base, { recursive: true, force: true });
        }
    });
});

describe("the typed walk's refusals", () => {
    /** The cases below want a path of 41 bytes at most. */
    const short = realpathSync(tmpdir()).length > 30 ? "/tmp" : realpathSync(tmpdir());
    /** Why a directory that a case makes there is none for the walk's own, or `undefined` where it is one. */
    const unfit = (() => {
        const probe = realpathSync(mkdtempSync(join(short, "a-")));
        try {
            return roomFault(probe);
        } finally {
            rmSync(probe, { recursive: true, force: true });
        }
    })();

    it.skipIf(unfit === undefined)(
        "print why the case below skips, and fail where the run is a gate's own",
        () => {
            console.log(`[typed-walk] SKIPPED: no directory for the case: ${unfit}`);
            expect(process.env.CI ? unfit : undefined).toBeUndefined();
        },
    );

    it.skipIf(unfit !== undefined)(
        "take the caller's repository out of the environment, and look above a relative path",
        () => {
            const before = { ...process.env };
            const base = realpathSync(mkdtempSync(join(short, "a-")));
            try {
                process.env.GIT_DIR = base;
                enterOwn(base);
                expect([process.env.GIT_DIR, process.env.TMPDIR]).toEqual([undefined, base]);
                const room = join(base, "room");
                mkdirSync(room);
                const named = relative(process.cwd(), room);
                requireNothingAbove(named);
                writeFileSync(join(base, "AGENTS.md"), "");
                expect(() => requireNothingAbove(named)).toThrow(
                    `below ${join(base, "AGENTS.md")}`,
                );
            } finally {
                for (const name of ["GIT_DIR", "TMPDIR"]) delete process.env[name];
                Object.assign(process.env, before);
                rmSync(base, { recursive: true, force: true });
            }
        },
    );

    /** Runs the script with programs on its path that only leave a mark, in a temporary directory of `length` bytes. */
    function start(length?: number, above?: string, mode = 0o700) {
        const dir = mkdtempSync(join(short, "w-"));
        try {
            const mark = join(dir, "started");
            for (const name of ["cargo", "git", "node", "npm", "opencode"]) {
                writeFileSync(
                    join(dir, name),
                    `#!/bin/sh\necho ${name} >> ${shellQuote(mark)}\nexit 1\n`,
                );
                chmodSync(join(dir, name), 0o700);
            }
            if (above) mkdirSync(join(dir, above));
            const room = `${dir}/`.padEnd(length ?? 0, "d");
            mkdirSync(room, { recursive: true, mode: 0o700 });
            // Bun's own `chmod` leaves the sticky bit out.
            expect(Bun.spawnSync(["chmod", mode.toString(8), dir]).exitCode).toBe(0);
            const { TMPDIR: _, ...env } = process.env;
            const script = Bun.spawnSync(
                [process.execPath, join(import.meta.dir, "typed-walk.ts")],
                { env: { ...env, PATH: dir, ...(length && { TMPDIR: room }) } },
            );
            if (length) expect([Buffer.byteLength(room), readdirSync(room)]).toEqual([length, []]);
            return {
                status: script.exitCode,
                said: script.stderr.toString(),
                started: existsSync(mark) ? readFileSync(mark, "utf8") : "",
            };
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    }

    // A data root adds 41 bytes to `TMPDIR`: `/tw-` and 6, `/opencode-e2e-` and 12, `/data`.
    it.each<[string, Parameters<typeof start>, string]>([
        ["without TMPDIR", [], "TMPDIR must name a directory"],
        ["with a data root of 83 bytes", [42], "has 83 bytes, over the 82"],
        ["where its group can swap it", [41, undefined, 0o770], "is writable by others"],
        ...[".git", ".opencode", "opencode.json", "opencode.jsonc", "AGENTS.md", "CONTEXT.md"].map(
            (name): [string, [number, string], string] => [
                `below ${name}`,
                [41, name],
                `/${name}, which the harnesses would meet`,
            ],
        ),
    ])("end it %s before it starts a program", (_name, args, reason) => {
        const { status, said, started } = start(...args);
        expect(said).toContain(reason);
        expect({ status, started }).toEqual({ status: 1, started: "" });
    });

    it.each([
        0o700, 0o1770,
    ])("let it go on to its first program with a data root of 82 bytes, mode %i", (mode) => {
        expect(start(41, undefined, mode)).toMatchObject({ status: 1, started: "cargo\n" });
    });
});
