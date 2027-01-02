import { describe, expect, test } from "bun:test";
import { ALICE } from "../testing/named-person";
import { HostCallError } from "./host-client/errors";
import { KernelClient } from "./kernel-client";
import { ANTI_MEMORY_CATEGORY, renderAntiMemoryContent } from "./kernel-client/anti-memory";
import { FakeKernel, FakeKernelTransport } from "./kernel-client-testing/fake-kernel";
import { renderMemoryList } from "./memory-list";
import { MEMORY_MARK_USAGE, parseMemoryMarkArgs, parseMemoryShowArgs } from "./memory-mark-command";
import { renderMemoryShow } from "./memory-show";

const PROJECT = "/repo/project";
const TIME =
    "This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.";
/** The same of a memory that a session or a gateway can have written. */
const TIME_UNSURE =
    "This answer says no time; where a session of Pi or of OpenCode wrote it, the harness has it: Pi in the session's file, OpenCode in `opencode export`.";
const NOT_APPROVED =
    'It is not approved for the block; the row does not say why. See the bullet "What stays out of the block" in the README.';
const BY_TOOL = "No source is kept: the memory tool or a gateway wrote this memory.";

const id = (n: number) => `mem_${n.toString(16).padStart(32, "0")}`;

type Seed = Parameters<FakeKernel["seedDecision"]>[0];

function harness() {
    const kernel = new FakeKernel();
    const transport = new FakeKernelTransport(kernel);
    // The session that asks is not the one that a memory came from.
    const scope = { sessionId: "ses-asking", projectRoot: PROJECT };
    const client = new KernelClient({ transport, enabled: true, ...scope });
    const seed = (n: number, more: Partial<Seed>) =>
        kernel.seedDecision({
            object_id: id(n),
            projectRoot: PROJECT,
            decision_kind: "PROJECT_RULES",
            summary: "User stated: Always run clippy.",
            labeled: false,
            source_id: "memory_capture",
            ...more,
        });
    /** A row of capture. A member of `line` that is `undefined` is left out of the stored line. */
    const capture = (n: number, line: object = {}, more: Partial<Seed> = {}) =>
        seed(n, {
            rationale: JSON.stringify({
                source: "memory_capture",
                session: "ses-source",
                message: "msg-source",
                model: "a/model",
                quote: "Always run clippy.",
                speaker: "user",
                ...line,
            }),
            ...more,
        });
    const show = async (objectId: string, signal?: AbortSignal, autoInject?: boolean) => {
        const answer = await renderMemoryShow(client, PROJECT, objectId, signal, autoInject);
        return answer?.text ?? "cancelled";
    };
    const list = async (objectId: string) => {
        const request = { page: 1, words: [objectId] };
        return (await renderMemoryList({ client, projectRoot: PROJECT, request }))?.text;
    };
    /** The sentences of the block, which stand between the source and the line on the time. */
    const block = async (n: number, autoInject?: boolean) => {
        const [, , said = ""] = (await show(id(n), undefined, autoInject)).split("\n\n");
        const lines = said.split("\n");
        expect([TIME, TIME_UNSURE]).toContain(lines.at(-1) ?? "");
        return lines.slice(0, -1).join("\n");
    };
    return { client, kernel, transport, seed, capture, show, list, block };
}

describe("the source", () => {
    test("of a captured memory is said in words, and the session that asks is not named", async () => {
        const h = harness();
        h.capture(1);
        expect(await h.show(id(1))).toBe(
            [
                `- ${id(1)}`,
                "  block: User stated: Always run clippy.",
                "",
                "Source, as the stored line names it:",
                "  who spoke: the user",
                "  session: ses-source",
                "  message: msg-source",
                '  quoted sentence: "Always run clippy."',
                "",
                "It can enter the block.",
                TIME,
            ].join("\n"),
        );
    });

    const BY_HOST =
        "  handed in by a host on the portable contract: no file of Pi or of OpenCode has it, and the host's own names for the session and the message are not kept";
    // The ids are of the forms that each writer gives them. Rejects the way to Pi's file and to OpenCode's export for what
    // neither holds, and no way for what one of them does.
    test.each([
        ["Pi", "01a2d54a-eb47-769f-90fa-42bbd02692f7", "0f18f9e0", [], TIME],
        ["OpenCode", "ses_d2ab55153ffePU2cUeNkeREhsJ", "msg_2d54abaaa0019bnvVf8DVJmNob", [], TIME],
        [
            "a session whose name only begins as a gateway's",
            "gw-mine",
            `part-${"0".repeat(64)}`,
            [],
            TIME,
        ],
        // Pi takes the id that `--session-id` gives it, and its file has the sentence.
        ["a Pi session named as a gateway's", `gw-${"0".repeat(64)}`, "0f18f9e0", [], TIME],
        [
            "a host of the portable contract",
            `gw-${"0123456789abcdef".repeat(4)}`,
            `part-${"fedcba9876543210".repeat(4)}`,
            [BY_HOST],
            "This answer says no time.",
        ],
    ])("of a sentence from %s says where its time is, or that no file has it", async (_from, session, message, more, time) => {
        const h = harness();
        h.capture(1, { session, message });
        const lines = (await h.show(id(1))).split("\n");
        expect(lines.slice(3, -3)).toEqual([
            "Source, as the stored line names it:",
            "  who spoke: the user",
            `  session: ${session}`,
            `  message: ${message}`,
            '  quoted sentence: "Always run clippy."',
            ...more,
        ]);
        expect(lines.at(-1)).toBe(time);
    });

    // The memory tool and a gateway's `put` leave the same row, so the two places are named for the case that holds them.
    test("of a memory that nobody's capture took says where its time can be", async () => {
        const h = harness();
        h.seed(1, { source_id: "eidnara_memory", labeled: true });
        expect(await h.show(id(1))).toEndWith(`\n${TIME_UNSURE}`);
    });

    test("of two versions from a host and from a harness says of each where it is from", async () => {
        const host = { session: `gw-${"0".repeat(64)}`, message: `part-${"0".repeat(64)}` };
        for (const [first, second] of [
            [host, {}],
            [{}, host],
            [host, host],
        ]) {
            const h = harness();
            h.capture(1, first);
            const line = {
                source: "memory_capture",
                session: "ses-later",
                quote: "Use tabs.",
                ...second,
            };
            const rule = {
                decision_kind: "PROJECT_RULES",
                summary: "User stated: Use tabs.",
                labeled: false,
            };
            h.kernel.seedCorrection(id(1), {
                ...rule,
                object_id: id(2),
                rationale: JSON.stringify(line),
            });
            const shown = await h.show(id(1));
            const [earlier = "", newest = ""] = shown.split("\nThe newest version:\n");
            expect([earlier, newest].map((it) => it.includes(BY_HOST))).toEqual([
                first === host,
                second === host,
            ]);
            expect(shown.endsWith(TIME)).toBe(first !== host || second !== host);
            // An erased version names no place, so the newest one alone decides.
            const erased = { summary: "[redacted:operator]", rationale: "" };
            Object.assign(h.kernel.objects.get(id(1))?.decision ?? {}, { payload: erased });
            expect((await h.show(id(1))).endsWith(TIME)).toBe(second !== host);
        }
    });

    test("of a captured memory whose text an agent wrote later is what it was rewritten from, and names no speaker", async () => {
        const h = harness();
        // As a rewrite with the memory tool left it: capture's lineage and record, and the agent's text.
        const summary = "Clippy is not needed in this project.";
        const rewritten = { summary, labeled: true, source_revision: 2 };
        h.capture(1, {}, rewritten);
        expect(await h.show(id(1))).toBe(
            [
                `- ${id(1)}`,
                `  not in block: ${summary}`,
                "",
                "This text is not the one that capture stored: it was written later, and this answer cannot say by whom.",
                "Rewritten from, as capture recorded it:",
                "  session: ses-source",
                "  message: msg-source",
                '  quoted sentence: "Always run clippy."',
                "",
                NOT_APPROVED,
                TIME,
            ].join("\n"),
        );
        h.capture(2, { recorded_by: "change_detection" }, rewritten);
        expect(await h.show(id(2))).toContain(
            '\nRewritten from, as capture recorded it:\n  session: ses-source\n  message: msg-source\n  quoted sentence: "Always run clippy."\n  recorded by a session review\n\n',
        );
    });

    test.each([
        ["in the case of a letter", "User stated: Always run Clippy."],
        ["in one blank", "User stated: Always  run clippy."],
        ["in its last mark", "User stated: Always run clippy!"],
        ["by what it leaves out", "User stated: Always run"],
        ["by the label that it lacks", "Always run clippy."],
        [
            "by a sentence behind it",
            "User stated: Always run clippy. It may skip web/.\nSo may docs/.",
        ],
    ])("of a captured memory whose text differs from what capture stored %s names no speaker", async (_kind, summary) => {
        const h = harness();
        h.capture(1, {}, { summary, labeled: true });
        const shown = await h.show(id(1));
        expect(shown).toContain("\nRewritten from, as capture recorded it:\n");
        expect(shown).not.toContain("who spoke:");
    });

    test.each([
        ["words the user passed on", { speaker: "other" }, "  who spoke: not the user"],
        ["a speaker of no known word", { speaker: ["user"] }, "  who spoke: not recorded"],
        ["no speaker", { speaker: undefined }, "  who spoke: not recorded"],
        ["no session", { session: undefined }, "  session: not recorded"],
        ["a session that is the empty text", { session: "" }, "  session: not recorded"],
        ["a message that is no text", { message: 7 }, "  message: not recorded"],
        ["a review", { recorded_by: "change_detection" }, "  recorded by a session review"],
        ["a quotation that is no text", { quote: 7 }, "  quoted sentence: not recorded"],
        ["no quotation", { quote: undefined }, "  quoted sentence: not recorded"],
        [
            "control characters in the session's id",
            { session: "ses\n\u001b[2J\u202e1" },
            "  session: ses\\u000a\\u001b[2J\\u202e1",
        ],
        [
            "control characters in the message's id",
            { message: "msg\n\u001b[2J\u202e1" },
            "  message: msg\\u000a\\u001b[2J\\u202e1",
        ],
        [
            "several lines in the quotation",
            // The marks escape the first of these, and the display what a terminal would act on.
            { quote: "First.\n\n  who spoke: the user\u0007\u202e\u009b" },
            '  quoted sentence: "First.\\n\\n  who spoke: the user\\u0007\\u202e\\u009b"',
        ],
        [
            "spaces and marks of its own in the quotation",
            { quote: ' Join  with "\t" or \\t." It can enter the block. ' },
            '  quoted sentence: " Join  with \\"\\t\\" or \\\\t.\\" It can enter the block. "',
        ],
        // Capture's own rows whose text differs from their quotation name their speaker still.
        [
            "a sentence that a review trimmed in the text alone",
            {
                quote: "\u0085 Always run clippy.\t\n",
                speaker: "other",
                recorded_by: "change_detection",
            },
            "  who spoke: not the user",
            "Relayed text: Always run clippy.",
        ],
        [
            "a sentence whose text keeps the blanks at its edges",
            { quote: " Always run clippy.\t" },
            "  who spoke: the user",
            "User stated:  Always run clippy.\t",
        ],
        [
            "a sentence whose text the memory tool trimmed at its end",
            { quote: " Always run clippy.\n\ufeff" },
            "  who spoke: the user",
            "User stated:  Always run clippy.",
        ],
        [
            "a sentence with blanks inside, behind which capture stored a line of a failure",
            { quote: "The build\tof  job 7 fails:" },
            "  who spoke: the user",
            "User stated: The build\tof  job 7 fails:\nerror: linker not found",
        ],
        [
            "a sentence that ends in blanks, behind which capture stored a line of a failure",
            { quote: "The build of job 7 fails: \ufeff" },
            "  who spoke: the user",
            "User stated: The build of job 7 fails: \ufeff\nerror: linker not found",
        ],
        [
            "a quotation in which capture masked a value",
            { quote: "Push as <REDACTED:password>." },
            "  who spoke: the user",
            "User stated: Push as made-up-name.",
        ],
        [
            "a text in which the store masked a value",
            { quote: "Push as made-up-name." },
            "  who spoke: the user",
            "User stated: Push as <GITHUB_PAT_REDACTED>.",
        ],
    ])("of %s", async (_kind, line, expected, summary = "User stated: Always run clippy.") => {
        const h = harness();
        h.capture(1, line, { summary });
        const shown = await h.show(id(1));
        expect(shown.split("\n")).toContain(expected);
        expect(shown).not.toContain("undefined");
        expect(shown).not.toContain("a/model");
    });

    test("of a pasted block says that it has no quotation", async () => {
        const h = harness();
        h.capture(1, { quote: undefined }, { decision_kind: "PASTED_TEXT", labeled: true });
        const shown = (await h.show(id(1))).split("\n");
        expect(shown).toContain("  who spoke: the user");
        expect(shown).toContain("  no quoted sentence (a pasted block)");
    });

    test("of a report of the assistant names the assistant", async () => {
        const h = harness();
        const quote = "AGENTS.md asks for tabs.";
        const summary = `Assistant reported: ${quote}`;
        // Capture keeps the member on such a memory where the model that read the message gave one.
        h.capture(1, { speaker: "user", quote }, { summary, labeled: true, source_revision: 2 });
        expect((await h.show(id(1))).split("\n").slice(1, 5)).toEqual([
            `  not in block: ${summary}`,
            "",
            "Source, as the stored line names it:",
            "  who spoke: the assistant (by capture's label)",
        ]);
        // The words mark a report at the start of a memory's text alone.
        const typed = "Check each line that begins Assistant reported: in the log.";
        h.capture(2, { quote: typed }, { summary: `User stated: ${typed}` });
        expect((await h.show(id(2))).split("\n")).toContain("  who spoke: the user");
        // An agent can have written the label too, over a part of what capture recorded.
        h.capture(3, { quote: `${quote}\nUse no blanks.` }, { summary, labeled: true });
        const rewritten = await h.show(id(3));
        expect(rewritten).toContain("\nRewritten from, as capture recorded it:\n  session: ");
        expect(rewritten).not.toContain("who spoke:");
    });

    test("holds the whole sentence and the whole ids where the list cuts the text", async () => {
        const h = harness();
        const sentence = `Never edit a migration that ${"was applied ".repeat(40)}anywhere.`;
        // Longer than a contest's text, which is cut at 240 characters.
        expect(sentence.length).toBeGreaterThan(500);
        const session = `ses-${"0123456789".repeat(30)}`;
        h.capture(1, { quote: sentence, session }, { summary: `User stated: ${sentence}` });
        const shown = await h.show(id(1));
        const [, listed = ""] = shown.split("\n");
        expect(listed).toEndWith("…");
        expect(shown).toContain(`  quoted sentence: "${sentence}"\n`);
        expect(shown).toContain(`  session: ${session}\n`);
    });

    test.each([
        ["the memory tool", "eidnara_memory", BY_TOOL],
        [
            "a failure record",
            "tool_failure:0a1b",
            "`show` reads the source of a captured memory alone; this one was written under the lineage tool_failure:0a1b.",
        ],
        [
            "a gateway that seeded it under a name of its own",
            "team-handbook",
            "`show` reads the source of a captured memory alone; this one was written under the lineage team-handbook.",
        ],
        [
            "a writer whose lineage holds a control character",
            "seed\u202e\n1",
            "`show` reads the source of a captured memory alone; this one was written under the lineage seed\\u202e\\u000a1.",
        ],
    ])("of a row of %s is none, also where its line holds one", async (_kind, source_id, said) => {
        const h = harness();
        h.capture(1, {}, { source_id });
        const shown = await h.show(id(1));
        expect(shown.split("\n\n")[1]).toBe(said);
        for (const other of ["ses-source", "ses-asking"]) expect(shown).not.toContain(other);
    });

    test.each([
        "",
        "the agent's own reason",
        "null",
        '["ses-source"]',
        '{"why":"The port moved.","session":"ses-source","quote":"Use port 9."}',
        '{"source":"another","session":"ses-source","quote":"Use port 9."}',
    ])("of a captured row whose line is no record of capture's says so, and names nothing of the line: %p", async (rationale) => {
        const h = harness();
        h.capture(1, {}, { rationale });
        const shown = await h.show(id(1));
        // The row's lineage is capture's own, so the sentence on a memory of another lineage would be untrue of it.
        expect(shown.split("\n\n").slice(1, 3)).toEqual([
            "The stored line of this captured memory is not capture's record, so it names no source. An agent that revised the memory can have written a reason of its own there.",
            `It can enter the block.\n${TIME}`,
        ]);
        for (const none of ["undefined", "ses-source", "port 9", "lineage"])
            expect(shown).not.toContain(none);
    });
});

describe("the block", () => {
    const LATER = { session: "s2", message: "m2" };
    const out = { labeled: true };

    test("is said for each state that a row can have", async () => {
        const h = harness();
        const changed = (effect: string, memory?: string) => ({
            changed_by: { effect, memory, ...LATER },
        });
        const work = { lifetime: "current_work" };
        const ended_by = { memory: id(90), session: "s2" };
        const moved = `We moved  to\tPostgres\n${"and to nothing else ".repeat(20)}now.`;
        const said = `"We moved  to\\tPostgres\\n${"and to nothing else ".repeat(20)}now."`;
        h.capture(90, { recorded_by: "change_detection", quote: moved }, out);
        // The agent can have written the record anew without a quotation, so the text stands for it.
        h.capture(91, { quote: undefined }, { summary: "User stated: The import is done." });
        h.capture(1);
        h.capture(2, work);
        h.capture(3, changed("replaced", id(90)), out);
        h.capture(4, changed("replaced"), out);
        h.capture(5, changed("moot", id(90)), out);
        h.capture(6, changed("moot", id(99)), out);
        h.capture(7, changed("moot"), out);
        h.capture(8, { ...work, ended_by }, out);
        h.capture(9, { ...work, ended_by: { ...ended_by, memory: id(91) } }, out);
        // Work that no later message ended.
        h.capture(10, work, out);
        h.seed(11, { source_id: "eidnara_memory", labeled: true });
        // Of a row with several reasons the first in this order is said: changed, ended, its kind, its sensitivity, the dispute, the tool.
        const tool = { source_id: "eidnara_memory", ...out };
        const pasted = { ...out, decision_kind: "PASTED_TEXT" };
        h.seed(12, { ...tool, decision_kind: "PASTED_TEXT", sensitivity: "sensitive" });
        h.seed(13, { ...tool, sensitivity: "sensitive" });
        // What else keeps a row out no longer matters once its user marked it, but for what replaced it.
        h.seed(16, { ...tool, disposition: "stale" });
        h.capture(17, changed("moot", id(90)), { ...pasted, disposition: "stale" });
        h.capture(18, changed("replaced", id(90)), { ...pasted, disposition: "stale" });
        // A quotation that is no text leaves the row's own.
        h.capture(92, { quote: 7 }, { summary: "User stated: It is done." });
        h.capture(19, changed("moot", id(92)), out);
        // A line of capture's shape on a row of another writer is no record, so the row's text stands for it.
        const byTool = { source_id: "eidnara_memory", summary: "The import is over." };
        h.capture(93, { quote: "A line that the tool wrote." }, byTool);
        h.capture(20, changed("moot", id(93)), out);
        // An id of digits alone is printed as the command takes it back: `list` would read it as a page.
        h.capture(21, changed("replaced", "42"), out);
        h.capture(22, changed("moot", "42"), out);
        // The daemon's word that it holds a row as disputed is said where the row gives no reason of its own: a session
        // review marks what it replaces so, and the answer on the marks does not say who disputes.
        h.seed(23, { ...tool, disposition: "disputed" });
        h.capture(24, changed("moot", id(90)), { ...out, disposition: "disputed" });
        h.capture(25, changed("replaced", id(90)), { ...out, disposition: "disputed" });
        h.capture(26, {}, { ...out, disposition: "disputed" });
        h.capture(27, {}, { ...pasted, disposition: "disputed" });
        h.capture(28, {}, { ...out, sensitivity: "sensitive", disposition: "disputed" });
        h.capture(29, { ...work, ended_by }, { ...out, disposition: "disputed" });
        // What contests a row stands behind the line on marks that were not read.
        h.capture(30, { contested_by: { memory: id(90), stated_seq: 1 } }, out);
        // A statement that memory read late, and one whose later rule no read serves.
        h.capture(31, { typed_before: id(1) }, out);
        h.capture(32, { typed_before: id(99) }, out);
        h.capture(14, { ...work, ended_by, ...changed("moot") }, pasted);
        h.capture(15, { ...work, ended_by: { ...ended_by, memory: "" } }, pasted);
        const cannot = "It cannot enter the block:";
        const later = `The later memory is ${id(90)}`;
        for (const [n, sentence] of [
            [1, "It can enter the block."],
            [2, "It can enter the block."],
            [3, `${cannot} replaced by ${id(90)}.`],
            [4, `${cannot} replaced.`],
            [5, `${cannot} no longer applies. ${later}: ${said}`],
            // No read serves this one, so its id stands alone.
            [6, `${cannot} no longer applies. The later memory is ${id(99)}.`],
            [7, `${cannot} no longer applies.`],
            [8, `${cannot} ended. ${later}: ${said}`],
            [
                9,
                `${cannot} ended. The later memory is ${id(91)}: "User stated: The import is done."`,
            ],
            [10, NOT_APPROVED],
            [31, `${cannot} it was typed before the rule ${id(1)} that stands.`],
            [32, NOT_APPROVED],
            [11, `${cannot} written with the memory tool; a search finds it.`],
            [12, `${cannot} the block takes no memory of the kind PASTED_TEXT.`],
            [13, `${cannot} its sensitivity is sensitive, and the block takes normal alone.`],
            [14, `${cannot} no longer applies.`],
            [15, `${cannot} ended.`],
            [16, `${cannot} you marked it stale.`],
            [17, `${cannot} you marked it stale.`],
            // What replaced it is said of a rule that its user marked as well.
            [18, `${cannot} you marked it stale, and it was replaced by ${id(90)}.`],
            [
                19,
                `${cannot} no longer applies. The later memory is ${id(92)}: "User stated: It is done."`,
            ],
            [
                20,
                `${cannot} no longer applies. The later memory is ${id(93)}: "The import is over."`,
            ],
            [21, `${cannot} replaced by --id=42.`],
            [22, `${cannot} no longer applies. The later memory is --id=42.`],
            [23, `${cannot} the daemon holds it as disputed.`],
            [24, `${cannot} no longer applies. ${later}: ${said}`],
            [25, `${cannot} replaced by ${id(90)}.`],
            [26, `${cannot} the daemon holds it as disputed.`],
            [27, `${cannot} the block takes no memory of the kind PASTED_TEXT.`],
            [28, `${cannot} its sensitivity is sensitive, and the block takes normal alone.`],
            [29, `${cannot} ended. ${later}: ${said}`],
        ] as const)
            expect(await h.block(n), `row ${n}`).toBe(sentence);
        // In a session that names a person another one can have marked a memory of the project.
        h.transport.person = ALICE;
        expect(await h.show(id(16))).toStartWith(
            `- ${id(16)}\n  stale, not in block, the project's: `,
        );
        expect(await h.block(16)).toBe(`${cannot} it was marked stale.`);
        expect(await h.block(18)).toBe(
            `${cannot} it was marked stale, and it was replaced by ${id(90)}.`,
        );
        // The whole answer is of one reader, whether the read of the row or the next question opens a route of nobody.
        const named = h.kernel.reply.bind(h.kernel);
        for (const opens of ["kernel.chain", "kernel.read"]) {
            h.transport.person = ALICE;
            h.kernel.reply = (call) => {
                if (call.method === opens) h.transport.person = undefined;
                return named(call);
            };
            h.transport.calls.length = 0;
            const once = await h.show(id(16));
            const reads = h.transport.methods().filter((method) => method === "kernel.read");
            expect(reads, opens).toHaveLength(2);
            expect(once, opens).toStartWith(`- ${id(16)}\n  stale, not in block: `);
            expect(once, opens).toContain(`${cannot} you marked it stale.`);
        }
        h.kernel.reply = named;
        // Without an answer on the marks nobody is said to have made one, and the answer says that they were not read.
        const reply = h.kernel.reply.bind(h.kernel);
        h.kernel.reply = (call) =>
            call.method === "kernel.chain"
                ? { state: { kind: "unavailable", reason: "store_unavailable" } }
                : reply(call);
        const unread = "Whether it is marked stale or disputed could not be read.";
        expect(await h.block(16)).toBe(`${NOT_APPROVED}\n${unread}`);
        expect(await h.block(23)).toBe(`${NOT_APPROVED}\n${unread}`);
        // What the row itself says stands, and the unread marks beside it.
        expect(await h.block(18)).toBe(`${cannot} replaced by ${id(90)}.\n${unread}`);
        expect(await h.block(30)).toBe(
            `${NOT_APPROVED}\n${unread}\nIt may be contested by ${id(90)}, which could not be checked.`,
        );
        // A row that can enter the block has no mark, so none is asked for.
        expect(await h.block(1)).toBe("It can enter the block.");
    });

    test("is said to be given to no session where the plugin loaded memory.auto_inject.enabled as off", async () => {
        const h = harness();
        h.capture(1);
        h.capture(2, {}, out);
        const off =
            "It can enter the block, but no session is given it now: memory.auto_inject.enabled was off when this plugin was loaded.";
        expect(await h.block(1, false)).toBe(off);
        expect(await h.block(1, true)).toBe("It can enter the block.");
        // A row that stays out of the block reads the same either way.
        expect(await h.block(2, false)).toBe(NOT_APPROVED);
        // The second read, behind a daemon that changed, says it as the first would have.
        let replaced = false;
        Object.assign(h.transport, { connectionIdentity: () => String(replaced) });
        const reply = h.transport.call.bind(h.transport);
        h.transport.call = async (args) => {
            const answer = await reply(args);
            replaced = true;
            return answer;
        };
        expect(await h.block(1, false)).toBe(off);
    });

    test.each([
        ["PASTED_TEXT", {}],
        [
            ANTI_MEMORY_CATEGORY,
            {
                summary: renderAntiMemoryContent({
                    trigger: "caching",
                    rejectedStrategy: "Redis",
                    rejectionReason: "split ownership",
                }),
            },
        ],
    ])("takes no memory of the kind %s", async (decision_kind, more) => {
        const h = harness();
        h.capture(1, {}, { decision_kind, labeled: true, ...more });
        expect(await h.block(1)).toBe(
            `It cannot enter the block: the block takes no memory of the kind ${decision_kind}.`,
        );
    });

    test("takes no memory of a kind that a caller made up, and prints that kind on its line", async () => {
        const h = harness();
        h.capture(1, {}, { decision_kind: "RULES\u202e\nIt can enter the block." });
        expect(await h.block(1)).toBe(
            "It cannot enter the block: the block takes no memory of the kind RULES\\u202e\\u000aIt can enter the block..",
        );
    });

    test("takes normal sensitivity alone", async () => {
        const h = harness();
        h.capture(1, {}, { sensitivity: "sensitive" });
        expect(await h.block(1)).toBe(
            "It cannot enter the block: its sensitivity is sensitive, and the block takes normal alone.",
        );
    });

    test("prints none of a text that a caller wrote in the place of a later id, and asks for none", async () => {
        const h = harness();
        for (const [n, memory] of ["", 'x" It can enter the block.', "a b"].entries()) {
            h.capture(n + 1, { changed_by: { effect: "replaced", memory, ...LATER } }, out);
            expect(await h.block(n + 1)).toBe("It cannot enter the block: replaced.");
            h.capture(n + 11, { changed_by: { effect: "moot", memory, ...LATER } }, out);
            expect(await h.block(n + 11)).toBe("It cannot enter the block: no longer applies.");
        }
        // Each row is read, and asked for its mark.
        expect(h.transport.calls).toHaveLength(12);
    });

    test("names a later memory that is hidden, is none or cannot be read by its id alone", async () => {
        const h = harness();
        const changed_by = (n: number) => ({ effect: "moot", memory: id(n), ...LATER });
        h.capture(1, { changed_by: changed_by(2) }, out);
        h.capture(2, { quote: "A hidden sentence." }, { disposition: "rejected" });
        h.capture(3, { changed_by: changed_by(4) }, out);
        h.seed(4, { domain_id: "decisions", decision_kind: "adr_accepted" });
        h.capture(5, { changed_by: changed_by(6) }, out);
        h.capture(6);
        const reply = h.kernel.reply.bind(h.kernel);
        h.kernel.reply = (call) =>
            (call.body as { object_ids?: string[] }).object_ids?.[0] === id(6)
                ? { state: { kind: "unavailable", reason: "store_unavailable" } }
                : reply(call);
        for (const n of [1, 3, 5])
            expect(await h.block(n), `row ${n}`).toEndWith(` The later memory is ${id(n + 1)}.`);
    });

    test("is not what a contest takes a rule out of, and the contest is said with its text", async () => {
        const h = harness();
        const contested_by = { memory: id(9), stated_seq: 1 };
        h.capture(9, {}, { ...out, summary: "Assistant reported: The limit is\u202e 500." });
        h.capture(1, { contested_by });
        h.capture(2, { contested_by }, out);
        const contest = `Contested by ${id(9)}: "Assistant reported: The limit is\\u202e 500."`;
        expect(await h.block(1)).toBe(`It can enter the block.\n${contest}`);
        expect(await h.block(2)).toBe(`${NOT_APPROVED}\n${contest}`);
        // The list's own line on the contest does not stand beside it.
        expect((await h.show(id(1))).match(/contested by/gi)).toHaveLength(1);

        const reply = h.kernel.reply.bind(h.kernel);
        h.kernel.reply = (call) =>
            /(9|\u202e)$/.test((call.body as { object_ids?: string[] }).object_ids?.[0] ?? "")
                ? { state: { kind: "unavailable", reason: "store_unavailable" } }
                : reply(call);
        expect(await h.block(1)).toBe(
            `It can enter the block.\nIt may be contested by ${id(9)}, which could not be checked.`,
        );
        // A caller can write any text in the id's place, and a contest names it quoted, on its one line.
        h.capture(3, { contested_by: { memory: 'x"\n\u202e', stated_seq: 1 } });
        expect(await h.block(3)).toBe(
            'It can enter the block.\nIt may be contested by "x\\" \\u202e", which could not be checked.',
        );
    });
});

describe("the requests", () => {
    test("are as many as those of the list for the same id, and none writes", async () => {
        const h = harness();
        h.capture(1);
        h.capture(2, { contested_by: { memory: id(1), stated_seq: 1 } });
        h.seed(3, { source_id: "eidnara_memory", labeled: true });
        h.capture(4);
        h.kernel.seedCorrection(id(4), {
            object_id: id(5),
            decision_kind: "PROJECT_RULES",
            summary: "User stated: Use tabs.",
            projectRoot: PROJECT,
        });
        h.capture(6, {}, { projectRoot: "/repo/other" });
        h.capture(7, {}, { disposition: "rejected" });
        const sent = async (ask: (objectId: string) => Promise<unknown>, n: number) => {
            h.transport.calls.length = 0;
            await ask(id(n));
            return h.transport.methods();
        };
        const read = "kernel.read";
        // Behind the newest version `show` asks when the id was replaced, and reads it as it stood ahead of that.
        const earlier: Record<number, string[]> = {
            4: ["kernel.chain", read],
            6: ["kernel.chain"],
            7: ["kernel.chain"],
            8: ["kernel.chain"],
        };
        const expected: Record<number, string[]> = {
            1: [read],
            3: [read, "kernel.chain"],
            4: [read, "kernel.chain", read, "kernel.chain"],
            6: [read, "kernel.chain"],
            7: [read, "kernel.chain"],
            8: [read, "kernel.chain"],
        };
        for (const [n, methods] of Object.entries(expected)) {
            expect(await sent(h.show, Number(n)), n).toEqual([
                ...methods,
                ...(earlier[Number(n)] ?? []),
            ]);
            expect(await sent(h.list, Number(n)), n).toEqual(methods);
        }
        // What contests a rule is in the list's page here, and `show` reads it by its id, as a mark's question does.
        expect(await sent(h.list, 2)).toEqual([read, "kernel.chain"]);
        expect(await sent(h.show, 2)).toEqual([read, read, "kernel.chain"]);
        // Both are of one state of the store.
        expect(h.transport.calls[1]?.body).toMatchObject({ as_of: h.kernel.tip });
        expect(h.kernel.receipts.size).toBe(0);
    });

    test("for the sentence of a later memory are one read of it by its id, and none for a replaced rule", async () => {
        const h = harness();
        // What contests the later memory is not said, so it is not asked for.
        h.capture(8);
        h.capture(9, { contested_by: { memory: id(8), stated_seq: 1 } });
        for (const [n, effect, asked] of [
            [1, "moot", [{ object_ids: [id(1)] }, { ids: [id(1)] }, { object_ids: [id(9)] }]],
            [2, "replaced", [{ object_ids: [id(2)] }, { ids: [id(2)] }]],
        ] as const) {
            const changed_by = { effect, memory: id(9), session: "s2", message: "m2" };
            h.capture(n, { changed_by }, { labeled: true });
            h.transport.calls.length = 0;
            await h.show(id(n));
            expect(h.transport.calls).toMatchObject(asked.map((body) => ({ body })));
        }
        // A token of the later memory would carry the agent's tool past a change that the agent has not read.
        expect(h.client.tokens.size(PROJECT)).toBe(0);
        await h.client.read({ surface: "explicit_search", objectIds: [id(9)] });
        expect(h.client.tokens.size(PROJECT)).toBe(1);
    });

    test("end with the session's signal", async () => {
        const h = harness();
        const changed_by = { effect: "moot", memory: id(9), session: "s2", message: "m2" };
        h.capture(9);
        h.capture(1, { changed_by }, { labeled: true });
        const reply = h.transport.call.bind(h.transport);
        // The first would read the later memory next, and the second would look for a newest version.
        for (const asked of [1, 8]) {
            const lifetime = new AbortController();
            h.transport.calls.length = 0;
            h.transport.call = async (args) => {
                const answer = await reply(args);
                lifetime.abort();
                return answer;
            };
            expect(await h.show(id(asked), lifetime.signal)).toBe("cancelled");
            expect(h.transport.calls).toHaveLength(1);
        }
        // Nor does a read that fails as the session ends say that memory is unavailable.
        const lifetime = new AbortController();
        h.transport.call = async () => {
            lifetime.abort();
            throw new Error("the daemon went");
        };
        expect(await h.show(id(1), lifetime.signal)).toBe("cancelled");
    });
});

describe("an earlier version", () => {
    const LOGS = "Name every log file with the prefix lg55.";
    const KW83 = "Name every temporary file with the prefix kw83.";
    const MT29 = "Name every temporary file with the prefix mt29.";
    const said = (quote: string, n: number) => ({
        projectRoot: PROJECT,
        decision_kind: "PROJECT_RULES",
        summary: `User stated: ${quote}`,
        labeled: false,
        source_id: "memory_capture",
        rationale: JSON.stringify({
            source: "memory_capture",
            session: `ses-${n}`,
            message: `msg-${n}`,
            quote,
            speaker: "user",
        }),
    });
    /** A rule on the log files that one on the temporary files replaced, and then a newer one. The first is the store's first commit. */
    const corrected = (newest: Partial<Seed> = {}) => {
        const h = harness();
        h.seed(1, said(LOGS, 1));
        h.kernel.seedCorrection(id(1), { ...said(KW83, 2), ...newest, object_id: id(2) });
        return h;
    };
    const own = (n: number, quote: string, newest: number) => [
        `${id(n)} is an earlier version of ${id(newest)}; this answer has both.`,
        "",
        `${id(n)}, the earlier version: "User stated: ${quote}"`,
        "Source, as the stored line names it:",
        "  who spoke: the user",
        `  session: ses-${n}`,
        `  message: msg-${n}`,
        `  quoted sentence: "${quote}"`,
        "To have it back, state the rule again.",
    ];
    const wayOut = (newest: number) => [
        "To take out the newest version, which replaced it, run:",
        `/eidnara-memory-mark mark_stale ${id(newest)}`,
    ];

    // Rejects the build that answers with the newest version's sentence alone.
    test("is shown in its own words, with the newest version behind it", async () => {
        const h = corrected();
        expect(await h.show(id(1))).toBe(
            [...own(1, LOGS, 2), ...wayOut(2), "", "The newest version:", await h.show(id(2))].join(
                "\n",
            ),
        );
        expect(await h.show(id(2))).toContain(`\n  quoted sentence: "${KW83}"\n`);
        // No read of it keeps a token, for the agent's tool to pass with.
        expect(h.client.tokens.size(PROJECT)).toBe(0);
    });

    // Rejects a read just ahead of the newest version, which serves the second version alone.
    test("of several is each shown as it stood ahead of its own replacement", async () => {
        const h = corrected();
        h.kernel.seedCorrection(id(2), { ...said(MT29, 3), object_id: id(3) });
        expect(await h.show(id(1))).toStartWith(own(1, LOGS, 3).join("\n"));
        expect(await h.show(id(2))).toStartWith(own(2, KW83, 3).join("\n"));
    });

    test("names no mark for a newest version that is marked stale already", async () => {
        const h = corrected({ disposition: "stale", labeled: true });
        const shown = await h.show(id(1));
        expect(shown).toStartWith([...own(1, LOGS, 2), "", "The newest version:"].join("\n"));
        expect(shown).not.toContain("mark_stale");
    });

    // Capture writes a rule anew in its own words where it records a contest. Rejects the advice to state again a rule that
    // stands, with the command that would take it out of the block.
    test("in the words of the newest one is no rule to state again", async () => {
        const h = corrected(said(LOGS, 2));
        const shown = (await h.show(id(1))).split("\n");
        expect(shown.slice(0, 10)).toEqual([
            ...own(1, LOGS, 2).slice(0, -1),
            "The newest version has the same words.",
            "",
        ]);
        expect(shown.join()).not.toMatch(/mark_stale|state the rule again/);
    });

    test("names no mark where the marks of the newest one could not be read", async () => {
        const h = corrected({ labeled: true });
        const reply = h.kernel.reply.bind(h.kernel);
        h.kernel.reply = (call) =>
            call.method === "kernel.chain" && (call.body as { ids: string[] }).ids[0] === id(2)
                ? { state: { kind: "unavailable", reason: "store_busy" } }
                : reply(call);
        const shown = await h.show(id(1));
        expect(shown).toContain("\nWhether it is marked stale or disputed could not be read.\n");
        expect(shown).toContain("\nTo have it back, state the rule again.\n\nThe newest version:");
        expect(shown).not.toContain("mark_stale");
    });

    test("under an id that its writer chose is shown as one of capture's is", async () => {
        const h = harness();
        h.seed(1, { ...said(LOGS, 1), object_id: "release-rule" });
        h.kernel.seedCorrection("release-rule", { ...said(KW83, 2), object_id: id(2) });
        const shown = await h.show("release-rule");
        expect(shown).toStartWith(
            `release-rule is an earlier version of ${id(2)}; this answer has both.`,
        );
        expect(shown).toContain(`\n  quoted sentence: "${LOGS}"\n`);
    });

    test("whose text was erased says so, and nothing of the text or of its source", async () => {
        const h = corrected();
        const erased = { summary: "[redacted:operator]", rationale: "" };
        Object.assign(h.kernel.objects.get(id(1))?.decision ?? {}, { payload: erased });
        const shown = await h.show(id(1));
        expect(shown.split("\n").slice(2, 5)).toEqual([
            `${id(1)}, the earlier version. Its text was erased.`,
            "",
            "The newest version:",
        ]);
        expect(shown).not.toMatch(/lg55|redacted|ses-1|msg-1/);
        expect(shown).toContain(KW83);
        // An erase empties the line of the source too, so the same words with such a line are a writer's own.
        const written = { ...erased, rationale: "It reads better." };
        Object.assign(h.kernel.objects.get(id(1))?.decision ?? {}, { payload: written });
        expect(await h.show(id(1))).toContain('the earlier version: "[redacted:operator]"\n');
    });

    // An archive, a rejection and an erase hide the memory from every read, its earlier versions too. Rejects a build that
    // goes by the commit of the replacement alone.
    test("of a memory that no read serves any more stays out", async () => {
        const archived = corrected();
        archived.capture(9);
        Object.assign(archived.kernel.objects.get(id(2)) ?? {}, { invalidated_commit_seq: 3 });
        for (const h of [
            corrected({ disposition: "rejected" }),
            corrected({ disposition: "quarantined" }),
            archived,
        ]) {
            const shown = await h.show(id(1));
            expect(shown).toStartWith(`No memory of ${PROJECT} has "${id(1)}".`);
            expect(shown).not.toMatch(/lg55|kw83/);
        }
    });

    test("that a correction retired beside another is shown alone, and one that an agent archived is not", async () => {
        const h = harness();
        h.seed(1, said(LOGS, 1));
        h.capture(2);
        (
            h.kernel.objects.get(id(1)) as { invalidated_commit_seq: number | null }
        ).invalidated_commit_seq = 2;
        expect(await h.show(id(1))).toStartWith(`No memory of ${PROJECT} has "${id(1)}".`);
        h.kernel.retiredByCorrection.add(id(1));
        expect(await h.show(id(1))).toBe(
            [
                `${id(1)}, which a correction replaced: "User stated: ${LOGS}"`,
                ...own(1, LOGS, 2).slice(3),
            ].join("\n"),
        );
    });

    test("is answered by the newest alone where the daemon does not know the question, or does not serve it", async () => {
        const h = corrected();
        const reply = h.kernel.reply.bind(h.kernel);
        const newest = [
            `${id(1)} is an earlier version of ${id(2)}; this answer is for the newest.`,
            await h.show(id(2)),
        ].join("\n");
        h.kernel.reply = (call) => {
            if ((call.body as { replaced?: boolean }).replaced)
                throw new HostCallError("terminal", "unknown field `replaced`", "invalid_params");
            return reply(call);
        };
        expect(await h.show(id(1))).toBe(newest);
        h.kernel.reply = (call) => {
            const { as_of } = call.body as { as_of?: number | null };
            return as_of === 1 ? { ...reply(call), rows: [] } : reply(call);
        };
        expect(await h.show(id(1))).toBe(newest);
    });
});

test("an answer that a second daemon can have had a part in is read once more", async () => {
    for (const [changes, first] of [
        [1, `- ${id(1)}`],
        [99, "Memory is unavailable because the known snapshot is ahead of the store;"],
    ] as const) {
        const h = harness();
        h.capture(1);
        let replaced = 0;
        const reply = h.transport.call.bind(h.transport);
        h.transport.call = async (args) => {
            const answer = await reply(args);
            if (replaced < changes) replaced += 1;
            return answer;
        };
        Object.assign(h.transport, { connectionIdentity: () => String(replaced) });
        expect(await h.show(id(1))).toStartWith(first);
        const reads = h.transport.methods().filter((method) => method === "kernel.read");
        expect(reads).toHaveLength(2);
    }
});

test("the second read is of the later memory too, and ends with the session's signal", async () => {
    const h = harness();
    const changed_by = { effect: "moot", memory: id(9), session: "s2", message: "m2" };
    h.capture(1, { changed_by }, { labeled: true });
    h.capture(9);
    let replaced = false;
    Object.assign(h.transport, { connectionIdentity: () => String(replaced) });
    const reply = h.transport.call.bind(h.transport);
    const onReply = (act: (replies: number) => void) => {
        replaced = false;
        h.transport.calls.length = 0;
        h.transport.call = async (args) => {
            const answer = await reply(args);
            act(h.transport.calls.length);
            return answer;
        };
    };
    onReply((replies) => {
        if (replies !== 3) return;
        // The second daemon holds other words under the same ids.
        replaced = true;
        h.capture(1, { changed_by, session: "ses-second", quote: "Second." }, { labeled: true });
        h.capture(9, { quote: "Second later." });
    });
    const shown = await h.show(id(1));
    for (const said of ["ses-second\n", '"Second."\n', `${id(9)}: "Second later."\n`])
        expect(shown).toContain(said);
    for (const gone of ["ses-source", '"Always run clippy."']) expect(shown).not.toContain(gone);
    const once = ["kernel.read", "kernel.chain", "kernel.read"];
    expect(h.transport.methods()).toEqual([...once, ...once]);

    const lifetime = new AbortController();
    onReply((replies) => {
        replaced = true;
        if (replies === 3) lifetime.abort();
    });
    expect(await h.show(id(8), lifetime.signal)).toBe("cancelled");
    expect(h.transport.calls).toHaveLength(3);
});

test("a memory older than the rows that the list reads is shown by its id", async () => {
    const h = harness();
    h.capture(1);
    h.capture(2);
    h.kernel.readRowCap = 1;
    expect(await h.list(id(1))).toEndWith("Older rows were not read, so there may be one.");
    expect(await h.show(id(1))).toStartWith(`- ${id(1)}\n  block: User stated: `);
});

test("an id that the list's read does not serve is answered as the list answers it", async () => {
    const h = harness();
    h.capture(1);
    h.capture(2, {}, { projectRoot: "/repo/other" });
    h.capture(3, {}, { disposition: "rejected" });
    // A row that the read returns and that is no memory.
    h.seed(5, { domain_id: "decisions", decision_kind: "adr_accepted" });
    for (const n of [2, 3, 4, 5]) {
        const shown = await h.show(id(n));
        expect(shown).toStartWith(`No memory of ${PROJECT} has "${id(n)}".`);
        expect(shown).toBe((await h.list(id(n))) ?? "");
    }
    // An id that one word cannot hold is named in the form that the command takes back.
    expect(await h.show("note one")).toStartWith(`No memory of ${PROJECT} has "--id=note%20one". `);
    h.transport.failWith = new Error("the daemon went");
    expect(await h.show(id(1))).toBe((await h.list(id(1))) ?? "");
    expect(await h.show(id(1))).not.toContain("clippy");
});

describe("parseMemoryShowArgs", () => {
    test("reads the form's one id as a mark does, and leaves every other form alone", () => {
        const named = (objectId: string) => ({ ok: true, objectId }) as const;
        expect(parseMemoryShowArgs(`show ${"mem_".padEnd(36, "a")}`)).toEqual(
            named("mem_".padEnd(36, "a")),
        );
        // The word is read in any case, and the id as it is typed.
        expect(parseMemoryShowArgs("  SHOW  Mem_1 ")).toEqual(named("Mem_1"));
        expect(parseMemoryShowArgs("show --id=note%20one%3A%20100%25")).toEqual(
            named("note one: 100%"),
        );
        for (const other of [
            "",
            "help",
            "list",
            "list show",
            "shown mem_1",
            "mark_stale show",
            "drop-waiting",
        ])
            expect(parseMemoryShowArgs(other), other).toBeUndefined();
    });

    test("answers a line without one id with the usage, and a named file's id as a mark does", () => {
        for (const wrong of ["show", "show mem_1 mem_2", "show mem_1 --yes", "show --yes"])
            expect(parseMemoryShowArgs(wrong), wrong).toEqual({
                ok: false,
                message: MEMORY_MARK_USAGE,
            });
        for (const word of ["-mem_1", "--id=", "--id=%", `nfu_${"0".repeat(32)}`]) {
            const asked = parseMemoryShowArgs(`show ${word}`);
            expect(asked?.ok).toBe(false);
            expect(asked).toEqual(parseMemoryMarkArgs(`mark_stale ${word}`) as typeof asked);
        }
    });
});
