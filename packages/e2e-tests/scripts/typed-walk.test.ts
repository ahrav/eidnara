import { describe, expect, it, spyOn } from "bun:test";
import {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { join } from "node:path";
import type { CapturedBedrockRequest } from "../src/bedrock-peer/server";
import { RULE as DECISION, shownAs } from "../src/standing-rules";
import { CELLS, type Cell, extraction, nameOf, runCells, type World } from "./typed-walk";

/** What a scripted world does otherwise than a sound one. */
interface Fault {
    /** The restart, by its number, through which the daemon runs on. */
    keepsAt?: number;
    /** The held answer comes ahead of the session's end, as it does behind a delay. */
    releasesFirst?: true;
    /** A statement that is read behind its correction leaves it as it is, as #1678 asks. */
    keepsCorrection?: true;
    /** The rules that a block shows, in place of the stored ones. */
    block?: (stored: string[], session: number) => string[];
    /** The rules that the tool mode reads, in place of the stored ones. */
    tools?: (stored: string[]) => string[];
    /** The request's body, in place of the usual one. */
    body?: (block: string, session: number) => { system: string; messages: string };
}

/** What a closed world leaves: the record of its held answer, and the harness of each session that was opened. */
interface Left {
    readonly record: readonly string[];
    readonly sessions: readonly string[];
}

const blockOf = (rules: readonly string[]): string =>
    `<project-memory>\n<PROJECT_RULES>\n${rules.map((rule, at) => `m${at}: ${rule}`).join("\n")}\n</PROJECT_RULES>\n</project-memory>`;

/**
 * The cell's world with a list of rules in place of the store. What is typed is read by the script's own extractor, and
 * a named rule gives way. A message is read once somebody waits for it, and the session that ends ahead of that leaves it.
 * Below a root OpenCode has a list of its own, and the tool mode reads the checkout's. One session is open at a time, and
 * no restart falls into one.
 */
function scripted({ place }: Cell, fault: Fault, closed: Left[]): World {
    const lists = { checkout: [] as string[], folder: [] as string[] };
    const waiting = { Pi: [] as string[], OpenCode: [] as string[] };
    const record: string[] = [];
    const asked = Promise.withResolvers<void>();
    let restarts = 0;
    let daemon = 1;
    const sessions: (keyof typeof waiting)[] = [];
    let harness: keyof typeof waiting = "Pi";
    let isOpen = false;
    let isHeld = false;
    const list = () =>
        place === "below" && harness === "OpenCode" ? lists.folder : lists.checkout;
    /** Reads the oldest message that waits in the open session's harness. */
    const readNext = () => {
        const rules = list();
        const text = waiting[harness].shift();
        if (text === undefined) throw new Error("nothing is left to read");
        const prompt = {
            messages: [{ id: "u", role: "user", text }],
            existing_memories: rules.map((content, at) => ({ id: String(at), content })),
        };
        const [decided] = JSON.parse(extraction(JSON.stringify(prompt))).decisions;
        for (const { quote, replaces } of decided.memories) {
            const isLate = quote === DECISION.quote && replaces !== undefined;
            if (isLate && fault.keepsCorrection) continue;
            if (replaces !== undefined) rules.splice(Number(replaces), 1);
            rules.push(`User stated: ${quote}`);
        }
    };
    const messagesLeft = () =>
        place === "below" ? waiting[harness].length : waiting.Pi.length + waiting.OpenCode.length;
    const refuseOpenSession = () => {
        if (isOpen) throw new Error("a session is open");
    };
    return {
        record,
        daemon: () => daemon,
        async restart() {
            refuseOpenSession();
            restarts += 1;
            if (restarts !== fault.keepsAt) daemon += 1;
        },
        async open(name) {
            refuseOpenSession();
            isOpen = true;
            harness = name;
            sessions.push(name);
        },
        async say(text) {
            const rules = [...list()];
            const block = blockOf(fault.block?.(rules, sessions.length) ?? rules);
            const body = fault.body?.(block, sessions.length) ?? { system: "", messages: block };
            waiting[harness].push(text, "the answer");
            // The request for an extraction comes behind the turn.
            if (isHeld)
                setImmediate(() => {
                    record.push("extraction asked");
                    if (fault.releasesFirst) record.push("answer released");
                    asked.resolve();
                });
            const request = { ...body, messages: `${body.messages}\n${text}`, lastUser: text };
            return { caller: "conversation", request } as unknown as CapturedBedrockRequest;
        },
        async stored(rule) {
            while (!list().includes(shownAs(rule))) readNext();
        },
        async waiting() {
            return messagesLeft();
        },
        async unread(left) {
            while (messagesLeft() > left) readNext();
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
            isOpen = false;
        },
        async read() {
            return fault.tools?.([...lists.checkout]) ?? lists.checkout;
        },
        async close() {
            closed.push({ record, sessions });
        },
    };
}

/** Runs `cells` in scripted worlds, of which the first has the fault, and gives what the script printed. */
async function run(cells: readonly Cell[], fault: Fault = {}) {
    const lines: string[] = [];
    const closed: Left[] = [];
    const errors = spyOn(console, "error").mockImplementation(() => undefined);
    try {
        const open = async (cell: Cell) => scripted(cell, cell === cells[0] ? fault : {}, closed);
        const status = await runCells(cells, open, (line) => lines.push(line));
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
    shows: ["nothing", "the decision", "the decision"],
} as const;
const EARLY = CELLS.filter(({ endsEarly }) => endsEarly).map((cell) => ({ ...cell, limit: LATE }));
const decision = shownAs(DECISION);

describe("the typed walk", () => {
    it("has ten cells, prints a line for each and one with the counts, and ends with 0 in a sound world", async () => {
        expect(new Set(CELLS.map(nameOf)).size).toBe(10);
        const { status, lines, closed } = await run(CELLS);
        const own = "known limit: below a checkout's root OpenCode keeps another project";
        const late = "known limit, ticket #1678: a statement read late replaced the correction";
        expect(lines).toEqual([
            "Pi first, at a checkout's root: retrieved, retrieved",
            "OpenCode first, at a checkout's root: retrieved, retrieved",
            "Pi first, in a directory with no repository: retrieved, retrieved",
            "OpenCode first, in a directory with no repository: retrieved, retrieved",
            "Pi first, in a directory with no repository, through a link: retrieved, retrieved",
            "OpenCode first, in a directory with no repository, through a link: retrieved, retrieved",
            `Pi first, two levels below a checkout's root: ${own}`,
            `OpenCode first, two levels below a checkout's root: ${own}`,
            `Pi first, at a checkout's root, the first session ends early: ${late}`,
            `OpenCode first, at a checkout's root, the first session ends early: ${late}`,
            "10 cells as expected, 4 of them known limits",
        ]);
        expect(status).toBe(0);
        expect(closed).toHaveLength(10);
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
            { tools: (rules) => [decision, ...rules] },
            "the decision, then the correction, and the decision and the correction",
        ],
        [
            "the Read gives the old value beside the correction",
            { tools: (rules) => [...rules, "it was zq17"] },
            "the decision, then the correction, and a word of the decision and the correction",
        ],
        [
            "the Read gives nothing",
            { tools: () => [] },
            "the decision, then the correction, and nothing",
        ],
    ])("fails and names the cell where %s", async (_name, fault, read) => {
        const { status, lines, closed } = await run([PI_FIRST, OPENCODE_FIRST], fault);
        const end = "by the tool mode's Read";
        expect(lines).toEqual([
            `Pi first, at a checkout's root: expected the decision, then the correction, and the correction ${end}; read ${read} ${end}`,
            "OpenCode first, at a checkout's root: retrieved, retrieved",
            "1 cells as expected, 0 of them known limits",
        ]);
        expect(status).toBe(1);
        expect(closed).toHaveLength(2);
    });

    it.each([1, 2])("fails a cell whose daemon runs on through restart %i", async (keepsAt) => {
        const { status, lines, closed } = await run([PI_FIRST], { keepsAt });
        expect(lines[0]).toEndWith("; read the daemon was not restarted");
        expect(status).toBe(1);
        expect(closed).toHaveLength(1);
    });

    it("ends the first session early by an order of events, and fails where the answer comes first", async () => {
        const { status, closed } = await run(EARLY);
        const order = ["extraction asked", "session ended", "answer released"];
        expect(closed).toEqual([
            { record: order, sessions: ["Pi", "OpenCode", "Pi", "Pi"] },
            { record: order, sessions: ["OpenCode", "Pi", "OpenCode", "OpenCode"] },
        ]);
        expect(status).toBe(0);
        const early = await run(EARLY, { releasesFirst: true });
        expect(early.lines[0]).toEndWith(
            '; read the order "extraction asked, answer released, session ended"',
        );
        expect(early.status).toBe(1);
    });

    it("fails under the limit marker once the correction stays, and without it while it does not", async () => {
        for (const marked of EARLY) {
            const { limit: _, ...unmarked } = marked;
            const stays = { keepsCorrection: true } as const;
            expect((await run([marked])).status).toBe(0);
            expect(await run([marked], stays)).toMatchObject({
                status: 1,
                lines: [
                    expect.stringContaining("; read nothing, then the correction, and"),
                    "0 cells as expected, 0 of them known limits",
                ],
            });
            expect(await run([unmarked])).toMatchObject({
                status: 1,
                lines: [
                    expect.stringContaining("; read nothing, then the decision, and"),
                    "0 cells as expected, 0 of them known limits",
                ],
            });
            expect((await run([unmarked], stays)).status).toBe(0);
        }
    });

    it("reads the rules in the last block of a request's body, an old value in each, and nothing from the system text", async () => {
        const system = `What stands in <project-memory> lasts. ${decision}`;
        const stale = blockOf([decision]);
        const bodies: [string, NonNullable<Fault["body"]>, number][] = [
            ["the guidance", (block) => ({ system, messages: block }), 0],
            ["the guidance alone", () => ({ system, messages: "" }), 1],
            [
                "an old value in a system text's block",
                (block) => ({
                    system: `${block.replace("</PROJECT_RULES>", "it was zq17\n</PROJECT_RULES>")}`,
                    messages: "",
                }),
                1,
            ],
            ["the block twice", (block) => ({ system: "", messages: `${block}\n${block}` }), 0],
            ["an old block ahead", (block) => ({ system: "", messages: `${stale}\n${block}` }), 1],
            ["an old block behind", (block) => ({ system: "", messages: `${block}\n${stale}` }), 1],
        ];
        for (const [name, body, status] of bodies)
            expect((await run([PI_FIRST], { body })).status, name).toBe(status);
    });
});

describe("the typed walk's refusals", () => {
    /** Runs the script with programs on its path that only leave a mark, in a temporary directory of `length` bytes. */
    function start(length?: number, above?: string) {
        // A path short enough for the cases below, whatever `TMPDIR` is here.
        const dir = mkdtempSync("/tmp/w-");
        try {
            const mark = join(dir, "started");
            for (const name of ["cargo", "git", "node", "npm", "opencode"]) {
                writeFileSync(join(dir, name), `#!/bin/sh\necho ${name} >> '${mark}'\nexit 1\n`);
                chmodSync(join(dir, name), 0o700);
            }
            if (above) mkdirSync(join(dir, above));
            const room = `${dir}/`.padEnd(length ?? 0, "d");
            mkdirSync(room, { recursive: true });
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
        ["with a data root of 83 bytes", [42], "has 83 bytes, and the fixture takes 82"],
        ["below a repository", [41, ".git"], "/.git, which the cells would meet"],
        ["below settings of OpenCode", [41, ".opencode"], "/.opencode, which the cells would meet"],
    ])("end it %s before it starts a program", (_name, args, reason) => {
        const { status, said, started } = start(...args);
        expect(said).toContain(reason);
        expect({ status, started }).toEqual({ status: 1, started: "" });
    });

    it("let it go on to its first program with a data root of 82 bytes", () => {
        expect(start(41)).toMatchObject({ status: 1, started: "cargo\n" });
    });
});
