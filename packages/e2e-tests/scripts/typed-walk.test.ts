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
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { CapturedBedrockRequest } from "../src/bedrock-peer/server";
import { shownAs } from "../src/standing-rules";
import { CELLS, type Cell, DECISION, extraction, nameOf, runCells, type World } from "./typed-walk";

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

const blockOf = (rules: readonly string[]): string =>
    `<project-memory>\n<PROJECT_RULES>\n${rules.map((rule, at) => `m${at}: ${rule}`).join("\n")}\n</PROJECT_RULES>\n</project-memory>`;

/**
 * The cell's world with a list of rules in place of the store. What is typed is read by the script's own extractor, and
 * a named rule gives way. Below a root OpenCode has a list of its own, and the tool mode reads the checkout's.
 */
function scripted({ place }: Cell, fault: Fault, closed: (readonly string[])[]): World {
    const lists = { checkout: [] as string[], folder: [] as string[] };
    const waiting: { harness: string; text: string }[] = [];
    const record: string[] = [];
    /** What the extractor has read. */
    const known = new Set<string>();
    let restarts = 0;
    let daemon = 1;
    let session = 0;
    let harness = "";
    let isHeld = false;
    const listOf = (name: string) =>
        place === "below" && name === "OpenCode" ? lists.folder : lists.checkout;
    const read = () => {
        const list = listOf(harness);
        for (const typed of waiting.filter((one) => one.harness === harness)) {
            waiting.splice(waiting.indexOf(typed), 1);
            const prompt = {
                messages: [{ id: "u", role: "user", text: typed.text }],
                existing_memories: list.map((content, at) => ({ id: String(at), content })),
            };
            for (const { quote, replaces } of JSON.parse(extraction(JSON.stringify(prompt)))
                .decisions[0].memories) {
                known.add(quote);
                const isLate = quote === DECISION.quote && replaces !== undefined;
                if (isLate && fault.keepsCorrection) continue;
                if (replaces !== undefined) list.splice(Number(replaces), 1);
                list.push(`User stated: ${quote}`);
            }
        }
    };
    return {
        record,
        daemon: () => daemon,
        async restart() {
            restarts += 1;
            if (restarts !== fault.keepsAt) daemon += 1;
        },
        async open(name) {
            harness = name;
            session += 1;
        },
        async say(text) {
            const rules = [...listOf(harness)];
            const block = blockOf(fault.block?.(rules, session) ?? rules);
            const body = fault.body?.(block, session) ?? { system: "", messages: block };
            waiting.push({ harness, text });
            if (isHeld) record.push("extraction asked");
            if (isHeld && fault.releasesFirst) record.push("answer released");
            if (!isHeld || fault.releasesFirst) read();
            const request = { ...body, messages: `${body.messages}\n${text}`, lastUser: text };
            return { caller: "conversation", request } as unknown as CapturedBedrockRequest;
        },
        async stored({ quote }) {
            if (!known.has(quote)) throw new Error(`"${quote}" was not read`);
        },
        hold() {
            isHeld = true;
            return {
                asked: Promise.resolve(),
                release() {
                    isHeld = false;
                    if (!fault.releasesFirst) record.push("answer released");
                },
            };
        },
        async end() {
            if (isHeld) record.push("session ended");
            harness = "";
        },
        async read() {
            return fault.tools?.([...lists.checkout]) ?? lists.checkout;
        },
        async close() {
            closed.push(record);
        },
    };
}

/** Runs `cells` in scripted worlds, of which the first has the fault, and gives what the script printed. */
async function run(cells: readonly Cell[], fault: Fault = {}) {
    const lines: string[] = [];
    /** The record of each world that was closed. */
    const closed: (readonly string[])[] = [];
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
const EARLY = CELLS.filter(({ endsEarly }) => endsEarly);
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
            "the second harness shows a part of the decision",
            { block: (rules, session) => (session === 2 ? [decision.slice(0, -1)] : rules) },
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
        expect(closed).toEqual([order, order]);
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

    it("reads the last block of a request's body, and no rule from a system text that names the tag", async () => {
        const system = `What stands in <project-memory> lasts. ${decision}`;
        const stale = blockOf([decision]);
        const bodies: [string, NonNullable<Fault["body"]>, number][] = [
            ["the guidance", (block) => ({ system, messages: block }), 0],
            ["the guidance alone", () => ({ system, messages: "" }), 1],
            ["a block ahead", (block) => ({ system: "", messages: `${stale}\n${block}` }), 0],
            ["a block behind", (block) => ({ system: "", messages: `${block}\n${stale}` }), 1],
        ];
        for (const [name, body, status] of bodies)
            expect((await run([PI_FIRST], { body })).status, name).toBe(status);
    });
});

describe("the typed walk's refusals", () => {
    /** Runs the script with programs on its path that only leave a mark, in a temporary directory of `length` bytes. */
    function start(length?: number, inRepository = false) {
        const dir = mkdtempSync(join(tmpdir(), "w-"));
        try {
            const mark = join(dir, "started");
            for (const name of ["cargo", "git", "node", "npm", "opencode"]) {
                writeFileSync(join(dir, name), `#!/bin/sh\necho ${name} >> '${mark}'\nexit 1\n`);
                chmodSync(join(dir, name), 0o700);
            }
            if (inRepository) mkdirSync(join(dir, ".git"));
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
        ["below a repository", [41, true], "TMPDIR lies in the repository"],
    ])("end it %s before it starts a program", (_name, args, reason) => {
        const { status, said, started } = start(...args);
        expect(said).toContain(reason);
        expect({ status, started }).toEqual({ status: 1, started: "" });
    });

    it("let it go on to its first program with a data root of 82 bytes", () => {
        expect(start(41)).toMatchObject({ status: 1, started: "cargo\n" });
    });
});
