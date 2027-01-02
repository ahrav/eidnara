import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { HostCallError } from "./host-client/errors";
import {
    type DispositionOperation,
    type DispositionPreview,
    deriveRequestDigest,
    KernelClient,
    type StateKey,
} from "./kernel-client";
import { FakeKernel, FakeKernelTransport } from "./kernel-client-testing/fake-kernel";
import { memoryStateForKey } from "./kernel-client-testing/state-table";
import {
    formatMemoryMarkConfirmation,
    formatMemoryMarkOutcome,
    formatMemoryMarkUsage,
    formatVisibilityDelta,
    MEMORY_MARK_COMMAND,
    MEMORY_MARK_USAGE,
    type MemoryMarkArgs,
    type MemoryMarkOutcome,
    markableId,
    memoryMarkOperationId,
    namedFileAnswer,
    parseMemoryMarkArgs,
    runMemoryMarkCommand,
} from "./memory-mark-command";

const PROJECT = "/tmp/memory-mark-project";
const SESSION = "session-mark";

function harness() {
    const kernel = new FakeKernel();
    const transport = new FakeKernelTransport(kernel);
    const client = new KernelClient({
        transport,
        enabled: true,
        sessionId: SESSION,
        projectRoot: PROJECT,
    });
    // A route-written memory: labeled on `explicit_search`, hidden on the automatic surfaces.
    kernel.seedDecision({
        object_id: "mem_labeled",
        decision_kind: "PROJECT_RULES",
        summary: "labeled",
        projectRoot: PROJECT,
    });
    // A verified memory: visible on every surface.
    kernel.seedDecision({
        object_id: "mem_verified",
        decision_kind: "PROJECT_RULES",
        summary: "verified",
        labeled: false,
        projectRoot: PROJECT,
    });
    return { kernel, transport, client };
}

const OID = "0123456789abcdef0123456789abcdef01234567";

/** The hex characters of a named file's id, which the daemon cuts from a digest. */
const NAMED_FILE_HEX = "58543811d6f363858f368626007af796";
/** The README's sentence on a named file. */
const NAMED_FILE_STAYS =
    "No mark and no tool takes a named file out: later sessions can be given its path while the file exists, and again when it is back.";
/** What the replies that take a memory out say of its text. */
const TEXT_STAYS =
    "The memory's text stays in the store and is hidden from every read while the memory is";

/** What a rejection or a quarantine of a memory without a valid approval says, before it and behind it. */
const NO_WAY_BACK =
    "This cannot be taken back: the memory has no valid approval, so no mark brings it back.";
/** The lines that one with a way back prints for `mem_labeled`. */
const wayBackLines = (disposition: string) =>
    [
        `${TEXT_STAYS} ${disposition}.`,
        "To take it back, run:",
        `/${MEMORY_MARK_COMMAND} mark_stale mem_labeled`,
        "Once that is applied, state the rule again. A rule stored again has a new id.",
        "The command is refused when this memory has no valid approval.",
        "Another copy of the same words that you took out can still hold them back.",
    ].join("\n");

/** A dispute cites a repository file, the evidence `mark_disputed` and `contradict` must carry. */
function args(event: MemoryMarkArgs["event"], objectId: string, confirmed = false): MemoryMarkArgs {
    return event === "mark_disputed" || event === "contradict"
        ? { event, objectId, evidenceRef: { path: "src/lib.rs", git_object_id: OID }, confirmed }
        : { event, objectId, confirmed };
}

/** A replayed identity answers its receipt without a preview, so it carries no visibility verdict. */
function replayOf(first: Awaited<ReturnType<typeof runMemoryMarkCommand>>) {
    if (first.kind !== "applied") throw new Error(first.kind);
    const { visibilityChanged: _judged, ...receipt } = first;
    return { ...receipt, replayed: true };
}

/** The commands a reply names, as a user copies them: whole lines, without the command's name. */
function commandsIn(reply: string): string[] {
    const name = `/${MEMORY_MARK_COMMAND} `;
    return reply
        .split("\n")
        .filter((line) => line.startsWith(name))
        .map((line) => line.slice(name.length));
}

/** Confirmation is refused by default so a test that expects none fails loudly if it is asked. */
const UNEXPECTED_CONFIRMATION = async (): Promise<boolean> => {
    throw new Error("confirmation was not expected");
};

async function run(
    h: ReturnType<typeof harness>,
    input: MemoryMarkArgs,
    confirm:
        | NonNullable<Parameters<typeof runMemoryMarkCommand>[0]["confirm"]>
        | "none" = UNEXPECTED_CONFIRMATION,
    actor = "user:test",
) {
    return runMemoryMarkCommand({
        client: h.client,
        operationId: memoryMarkOperationId(SESSION, input),
        actor,
        args: input,
        ...(confirm === "none" ? {} : { confirm }),
    });
}

describe("parseMemoryMarkArgs", () => {
    test("accepts the wire event in either spelling and the confirm flag anywhere", () => {
        expect(parseMemoryMarkArgs("mark-stale mem_1")).toEqual({
            ok: true,
            args: { event: "mark_stale", objectId: "mem_1", confirmed: false },
        });
        expect(parseMemoryMarkArgs("--yes quarantine mem_1")).toEqual({
            ok: true,
            args: { event: "quarantine", objectId: "mem_1", confirmed: true },
        });
    });

    test("refuses a target disposition, a missing id, and a flag-shaped id", () => {
        expect(parseMemoryMarkArgs("stale mem_1")).toEqual({
            ok: false,
            message: `Unknown event "stale". ${MEMORY_MARK_USAGE}`,
        });
        expect(parseMemoryMarkArgs("mark_stale")).toEqual({
            ok: false,
            message: MEMORY_MARK_USAGE,
        });
        expect(parseMemoryMarkArgs("mark_stale --force").ok).toBe(false);
    });

    test("answers help with the usage under a title of its own, and the usage says what each mark does", () => {
        for (const line of ["help", " Help mark_stale"]) {
            const parsed = parseMemoryMarkArgs(line);
            if (parsed.ok) throw new Error("help is no mark");
            expect(formatMemoryMarkUsage(parsed)).toBe(
                `## Eidnara Memory: Help\n\n${MEMORY_MARK_USAGE}`,
            );
        }
        const wrong = parseMemoryMarkArgs("stale mem_1");
        if (wrong.ok) throw new Error("stale is no mark");
        expect(formatMemoryMarkUsage(wrong)).toStartWith(
            '## Eidnara Memory: Invalid Arguments\n\nUnknown event "stale".',
        );
        // A memory can have any word for its id.
        expect(parseMemoryMarkArgs("mark_stale help")).toMatchObject({
            args: { objectId: "help" },
        });
        // The daemon's ranked route returns no memory marked stale, and a disputed one it does.
        const stale =
            "mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read.";
        const disputed = "stays listed, and a search can still find it.";
        const hidden = "No list and no search shows it";
        for (const [mark, effect] of [
            ["mark_stale", stale],
            ["mark_disputed", disputed],
            ["explicit_reject", hidden],
            ["contradict", hidden],
            ["quarantine", hidden],
        ] as const) {
            const lines = MEMORY_MARK_USAGE.split("\n").filter((line) =>
                line.startsWith(`${mark}: `),
            );
            expect(lines).toEqual([expect.stringContaining(effect)]);
        }
        expect(MEMORY_MARK_USAGE).toContain(
            "\nFor a memory that no list shows, mark_stale and mark_disputed need a valid approval. With one, they bring it back to the list without a question, but not into the block. After mark_disputed every search can find it again. After mark_stale the plugin's own scan can, and ranked search cannot.\n",
        );
    });

    test("knows each prefix and the length of the ids that the daemon gives the record of a named file", () => {
        const rust = readFileSync(
            join(import.meta.dir, "../../../../crates/daemon/src/named_files.rs"),
            "utf8",
        );
        const list = rust.match(/const ID_PREFIXES: \[&str; (\d+)\] = \[([^\]]*)\];/);
        if (!list) throw new Error("ID_PREFIXES not found in named_files.rs");
        const prefixes = [...(list[2] ?? "").matchAll(/"([^"]+)"/g)].map((match) => match[1]);
        expect(prefixes).toHaveLength(Number(list[1]));
        for (const n of prefixes.keys())
            expect(rust).toContain(
                `format!("{}{}", ID_PREFIXES[${n}], &identity[..${NAMED_FILE_HEX.length}])`,
            );
        for (const prefix of prefixes)
            expect(namedFileAnswer([`${prefix}${NAMED_FILE_HEX}`])).toStartWith(
                `An id of the form ${prefixes.join(" or ")} and 32 hex characters is a named file's. `,
            );
    });

    test("answers a named file's id with the README's sentence, whole", () => {
        const readme = readFileSync(join(import.meta.dir, "../../../../README.md"), "utf8");
        expect(readme.replace(/\s+/g, " ")).toContain(` ${NAMED_FILE_STAYS} `);
        expect(namedFileAnswer([`nfu_${NAMED_FILE_HEX}`])).toEndWith(` ${NAMED_FILE_STAYS}`);
    });

    test("answers a named file's id by its form, and takes an encoded one and a memory's as before", () => {
        for (const line of [
            `explicit_reject nfu_${NAMED_FILE_HEX}`,
            `quarantine dnf_${NAMED_FILE_HEX} --yes`,
            `contradict nfu_${NAMED_FILE_HEX}`,
        ]) {
            expect(parseMemoryMarkArgs(line)).toEqual({
                ok: false,
                message: `An id of the form nfu_ or dnf_ and 32 hex characters is a named file's. ${NAMED_FILE_STAYS}`,
            });
        }
        for (const [word, objectId] of [
            [`--id=nfu_${NAMED_FILE_HEX}`, `nfu_${NAMED_FILE_HEX}`],
            [`--id=dnf_${NAMED_FILE_HEX}`, `dnf_${NAMED_FILE_HEX}`],
            [`mem_nfu_${NAMED_FILE_HEX}`, `mem_nfu_${NAMED_FILE_HEX}`],
            [`mem_${NAMED_FILE_HEX}`, `mem_${NAMED_FILE_HEX}`],
            // A caller could give a memory such an id before the daemon kept the prefixes for itself.
            ["nfu_1", "nfu_1"],
            [`dnf_${NAMED_FILE_HEX}0`, `dnf_${NAMED_FILE_HEX}0`],
            [`nfu_${NAMED_FILE_HEX.slice(1)}`, `nfu_${NAMED_FILE_HEX.slice(1)}`],
            [`nfu_${NAMED_FILE_HEX.toUpperCase()}`, `nfu_${NAMED_FILE_HEX.toUpperCase()}`],
            [`dnf_g${NAMED_FILE_HEX.slice(1)}`, `dnf_g${NAMED_FILE_HEX.slice(1)}`],
            ["nfd_0", "nfd_0"],
        ] as const) {
            expect(parseMemoryMarkArgs(`explicit_reject ${word}`)).toEqual({
                ok: true,
                args: { event: "explicit_reject", objectId, confirmed: false },
            });
        }
    });
});

describe("parseMemoryMarkArgs evidence", () => {
    test("a dispute takes --evidence, --path split at the last @, or both, in any order", () => {
        expect(parseMemoryMarkArgs("mark-disputed mem_1 --evidence ev:1/x")).toEqual({
            ok: true,
            args: {
                event: "mark_disputed",
                objectId: "mem_1",
                evidenceId: "ev:1/x",
                confirmed: false,
            },
        });
        expect(parseMemoryMarkArgs(`--path docs/a@b.md@${OID} contradict mem_1 --yes`)).toEqual({
            ok: true,
            args: {
                event: "contradict",
                objectId: "mem_1",
                evidenceRef: { path: "docs/a@b.md", git_object_id: OID },
                confirmed: true,
            },
        });
        expect(
            parseMemoryMarkArgs(`mark_disputed mem_1 --path src/a.rs@${OID} --evidence ev`),
        ).toMatchObject({
            ok: true,
            args: { evidenceId: "ev", evidenceRef: { path: "src/a.rs", git_object_id: OID } },
        });
        expect(parseMemoryMarkArgs(`mark_disputed mem_1 --path --notes.md@${OID}`)).toMatchObject({
            ok: true,
            args: { evidenceRef: { path: "--notes.md", git_object_id: OID } },
        });
    });

    test("a dispute without evidence, and evidence on another event, print usage", () => {
        for (const raw of [
            "mark_disputed mem_1",
            "contradict mem_1 --yes",
            "mark_stale mem_1 --evidence ev",
            `quarantine mem_1 --path src/a.rs@${OID}`,
        ]) {
            expect(parseMemoryMarkArgs(raw)).toEqual({ ok: false, message: MEMORY_MARK_USAGE });
        }
    });

    test("a flag without a value, a repeated flag, or a malformed path is refused", () => {
        for (const raw of [
            "mark_disputed mem_1 --evidence",
            "mark_disputed mem_1 --evidence --yes",
            "mark_disputed mem_1 --evidence a --evidence b",
            `mark_disputed mem_1 --path a@${OID} --path b@${OID}`,
        ]) {
            expect(parseMemoryMarkArgs(raw)).toEqual({ ok: false, message: MEMORY_MARK_USAGE });
        }
        for (const path of ["src/a.rs", `@${OID}`, "src/a.rs@", `src\u001fa.rs@${OID}`]) {
            const parsed = parseMemoryMarkArgs(`mark_disputed mem_1 --path ${path}`);
            expect(parsed).toEqual({
                ok: false,
                message: `Invalid evidence path "${path}". ${MEMORY_MARK_USAGE}`,
            });
        }
        expect(parseMemoryMarkArgs("mark_disputed mem_1 --evidence a\u001fb").ok).toBe(false);
    });

    test("the usage states the evidence requirement, the refusals, and the preview's limit", () => {
        for (const text of [
            "--evidence <id>",
            "--path <path>@<oid>",
            "mark_disputed and contradict cite evidence",
            "invalid_input",
            "not_found",
            "admission_policy",
            "class_over_declared",
            "operation_key_reused",
            "visibility only",
        ]) {
            expect(MEMORY_MARK_USAGE).toContain(text);
        }
    });
});

describe("runMemoryMarkCommand evidence", () => {
    test("the evidence rides the preview and the commit byte for byte under the user source kind", async () => {
        const h = harness();
        const input: MemoryMarkArgs = {
            event: "mark_disputed",
            objectId: "mem_labeled",
            evidenceId: "ev:café/1",
            evidenceRef: { path: "docs/a@b.md", git_object_id: OID },
            confirmed: false,
        };
        const outcome = await run(h, input);
        expect(outcome).toMatchObject({ kind: "applied", result: { disposition: "disputed" } });
        const operation = {
            op: "disposition",
            object_id: "mem_labeled",
            event: "mark_disputed",
            evidence_id: "ev:café/1",
            evidence_ref: { path: "docs/a@b.md", git_object_id: OID },
        };
        for (const call of h.transport.calls) {
            expect(call.body).toMatchObject({ source_kind: "user", operations: [operation] });
            expect(call.body.intent).toMatchObject({
                cause: `/eidnara-memory-mark mark_disputed mem_labeled --evidence ev:café/1 --path docs/a@b.md@${OID}`,
            });
        }
        expect(h.transport.calls).toHaveLength(2);
    });

    test("two disputes with different evidence in one session are two commits; the same evidence replays", async () => {
        const h = harness();
        const byId: MemoryMarkArgs = {
            event: "mark_disputed",
            objectId: "mem_labeled",
            evidenceId: "ev-a",
            confirmed: false,
        };
        const byFile = args("mark_disputed", "mem_labeled");
        expect(memoryMarkOperationId(SESSION, byId)).not.toBe(
            memoryMarkOperationId(SESSION, byFile),
        );
        expect(memoryMarkOperationId(SESSION, { ...byId, evidenceId: "ev-b" })).not.toBe(
            memoryMarkOperationId(SESSION, byId),
        );
        expect(
            memoryMarkOperationId(SESSION, {
                ...byFile,
                evidenceRef: { path: "src/lib.rs", git_object_id: "f".repeat(40) },
            }),
        ).not.toBe(memoryMarkOperationId(SESSION, byFile));
        expect(
            memoryMarkOperationId(SESSION, {
                ...byFile,
                evidenceRef: { path: "src/main.rs", git_object_id: OID },
            }),
        ).not.toBe(memoryMarkOperationId(SESSION, byFile));
        const first = await run(h, byId);
        const second = await run(h, byFile);
        expect(first).toMatchObject({ kind: "applied", replayed: false });
        expect(second).toMatchObject({ kind: "applied", replayed: false });
        expect(h.kernel.receipts.size).toBe(2);
        const again = await run(h, byId);
        expect(again).toEqual(replayOf(first));
        expect(h.kernel.receipts.size).toBe(2);
    });

    test("the commit sends the reference the preview judged when the caller edits its args during confirmation", async () => {
        const h = harness();
        const input: MemoryMarkArgs = {
            event: "mark_disputed",
            objectId: "mem_verified",
            evidenceRef: { path: "docs/a.md", git_object_id: OID },
            confirmed: false,
        };
        let asked = false;
        const outcome = await run(h, input, async () => {
            asked = true;
            (input.evidenceRef as { git_object_id: string }).git_object_id = "f".repeat(40);
            return true;
        });
        expect(asked).toBe(true);
        expect(outcome.kind).toBe("applied");
        expect(h.transport.calls.map((call) => call.body.operations[0].evidence_ref)).toEqual([
            { path: "docs/a.md", git_object_id: OID },
            { path: "docs/a.md", git_object_id: OID },
        ]);
    });

    test("the fake refuses the reference shapes the route refuses", async () => {
        for (const evidenceRef of [
            { path: "../a.rs", git_object_id: OID },
            { path: "/etc/passwd", git_object_id: OID },
            { path: "src/.Git/config", git_object_id: OID },
            { path: "double%2Fencoded", git_object_id: OID },
            { path: `${"a".repeat(1025)}`, git_object_id: OID },
            { path: Array(17).fill("d").join("/"), git_object_id: OID },
        ]) {
            const h = harness();
            const outcome = await run(h, {
                event: "mark_disputed",
                objectId: "mem_labeled",
                evidenceRef,
                confirmed: false,
            });
            expect(outcome).toMatchObject({ kind: "refused", step: "preview" });
        }
    });

    test("the fake accepts a path of 16 components, the route's confined-path limit", async () => {
        const h = harness();
        const outcome = await run(h, {
            event: "mark_disputed",
            objectId: "mem_labeled",
            evidenceRef: { path: Array(16).fill("d").join("/"), git_object_id: OID },
            confirmed: false,
        });
        expect(outcome).toMatchObject({ kind: "applied" });
    });

    test("the fake refuses evidence whose rendered reason exceeds the route's 4096-byte cap", async () => {
        // An unreserved byte renders as itself and `/` renders as `%2F`.
        const prefix =
            "v=1;op=kernel.commit;event=mark_disputed;reporter_taint=user_inferred;evidence_id=";
        const room = 4096 - prefix.length;
        for (const [evidenceId, applied] of [
            ["e".repeat(room), true],
            ["e".repeat(room + 1), false],
            ["/".repeat(Math.floor(room / 3) + 1), false],
        ] as const) {
            const h = harness();
            const outcome = await run(h, {
                event: "mark_disputed",
                objectId: "mem_labeled",
                evidenceId,
                confirmed: false,
            });
            expect(outcome).toMatchObject(
                applied ? { kind: "applied" } : { kind: "refused", step: "preview" },
            );
        }
    });

    test("a dispute the daemon refuses for its evidence is reported by name and writes nothing", async () => {
        const h = harness();
        const outcome = await run(h, {
            event: "contradict",
            objectId: "mem_labeled",
            evidenceRef: { path: "src/a.rs", git_object_id: OID.toUpperCase() },
            confirmed: false,
        });
        expect(outcome).toEqual({
            kind: "refused",
            step: "preview",
            state: { kind: "invalid", reason: "invalid_input" },
        });
        expect(h.kernel.receipts.size).toBe(0);
        expect(h.transport.methods()).toEqual(["kernel.commit"]);
    });
});

describe("runMemoryMarkCommand", () => {
    test("a tightening on an explicit-labeled object applies without confirmation", async () => {
        const h = harness();
        const outcome = await run(h, args("mark_stale", "mem_labeled"));
        expect(outcome).toEqual({
            kind: "applied",
            result: {
                object_id: "mem_labeled",
                event: "mark_stale",
                outcome: "deny",
                previous_disposition: "active",
                disposition: "stale",
                denied: false,
            },
            commitSeq: 3,
            replayed: false,
            visibilityChanged: false,
        });
        expect(h.kernel.objects.get("mem_labeled")?.disposition).toBe("stale");
        expect(h.transport.methods()).toEqual(["kernel.commit", "kernel.commit"]);
        expect(h.transport.calls[0]?.body).toMatchObject({ preview: true, tokens: [] });
        expect(h.transport.calls[1]?.body).not.toHaveProperty("preview");
    });

    test("the same command on a verified object asks first, and leaving it open writes nothing", async () => {
        const h = harness();
        const tip = h.kernel.tip;
        const outcome = await run(h, args("mark_stale", "mem_verified"), "none");
        expect(outcome.kind).toBe("needs_confirmation");
        expect(h.kernel.tip).toBe(tip);
        expect(h.kernel.receipts.size).toBe(0);
        expect(h.kernel.objects.get("mem_verified")?.disposition).toBe("active");
        if (outcome.kind !== "needs_confirmation") throw new Error(outcome.kind);
        expect(formatVisibilityDelta(outcome.preview)).toBe(
            [
                "- auto_inject: visible -> hidden",
                "- auto_search: visible -> hidden",
                "- explicit_search: visible -> labeled",
            ].join("\n"),
        );
        const reply = formatMemoryMarkOutcome(outcome, args("mark_stale", "mem_verified"));
        expect(reply).toContain(
            "Nothing was written. To apply it, run:\n/eidnara-memory-mark mark_stale mem_verified --yes\n\n",
        );
    });

    test("declining writes nothing; accepting applies and shows the receipt", async () => {
        const h = harness();
        const declined = await run(h, args("quarantine", "mem_verified"), async () => false);
        expect(declined.kind).toBe("declined");
        expect(h.kernel.receipts.size).toBe(0);
        expect(h.kernel.objects.get("mem_verified")?.disposition).toBe("active");

        const accepted = await run(h, args("quarantine", "mem_verified"), async () => true);
        expect(accepted).toMatchObject({
            kind: "applied",
            result: { disposition: "quarantined", outcome: "quarantine" },
            replayed: false,
        });
        expect(h.kernel.objects.get("mem_verified")?.disposition).toBe("quarantined");
        expect(formatMemoryMarkOutcome(accepted, args("quarantine", "mem_verified"))).toContain(
            "Receipt #3.",
        );
    });

    test("reads the named memory for the question alone, and asks with the id where nothing is read", async () => {
        const row = "- mem_verified\n  block: verified";
        const asked = args("mark_stale", "mem_verified");
        const mark = async (
            input: MemoryMarkArgs,
            listed: () => Promise<string | undefined>,
            more: Partial<Parameters<typeof runMemoryMarkCommand>[0]> = {},
        ) => {
            const h = harness();
            const outcome = await runMemoryMarkCommand({
                client: h.client,
                operationId: memoryMarkOperationId(SESSION, input),
                actor: "user:test",
                args: input,
                readListed: listed,
                ...more,
            });
            return { outcome, reply: formatMemoryMarkOutcome(outcome, input), kernel: h.kernel };
        };
        const { reply } = await mark(asked, async () => row);
        expect(reply).toContain(`\n\nThe memory, as the list shows it:\n${row}\n\nmark_stale on `);
        const { reply: byId } = await mark(asked, async () => undefined);
        expect(byId).toBe(reply.replace(`The memory, as the list shows it:\n${row}\n\n`, ""));
        expect(byId).toContain("mark_stale on mem_verified changes what is served");

        const fails = async () => {
            throw new Error("the read broke");
        };
        expect((await mark(asked, fails)).reply).toBe(byId);
        const questions: string[] = [];
        const accepted = await mark(asked, fails, {
            confirm: async (_preview, question) => {
                questions.push(question);
                return true;
            },
        });
        expect(questions).toEqual([expect.stringMatching(/^mark_stale on mem_verified changes/)]);
        expect(accepted.outcome.kind).toBe("applied");
        expect(accepted.kernel.receipts.size).toBe(1);

        const shown: string[] = [];
        const declined = await mark(asked, async () => row, {
            confirm: async (_preview, question) => {
                shown.push(question);
                return false;
            },
        });
        const read = `The memory, as the list shows it:\n${row}\n\n`;
        expect(shown).toEqual([read + questions[0]]);
        // Pi keeps the outcome of a command in the session, which is no place for the memory's text.
        expect(JSON.stringify(declined.outcome)).not.toContain("block: verified");

        // A read that throws would pass for none, since a failed read fails no mark, so the reads are counted.
        let reads = 0;
        const counted = async () => {
            reads += 1;
            return row;
        };
        expect((await mark(asked, counted)).reply).toBe(reply);
        expect(reads).toBe(1);
        expect((await mark(args("mark_stale", "mem_verified", true), counted)).outcome.kind).toBe(
            "applied",
        );
        expect((await mark(args("mark_stale", "mem_labeled"), counted)).outcome.kind).toBe(
            "applied",
        );
        // Nothing is asked, so nothing is read.
        expect(reads).toBe(1);

        // The session went while the memory was read.
        let gone = false;
        const late = await mark(
            asked,
            async () => {
                gone = true;
                return row;
            },
            { confirm: UNEXPECTED_CONFIRMATION, isCancelled: () => gone },
        );
        expect(late.outcome).toEqual({
            kind: "refused",
            step: "preview",
            state: { kind: "cancelled" },
        });
        expect(late.kernel.receipts.size).toBe(0);
    });

    test("the reply to an applied mark_stale does not read as a refusal", async () => {
        const h = harness();
        const applied = await run(h, args("mark_stale", "mem_verified"), async () => true);
        expect(applied).toMatchObject({ kind: "applied", result: { disposition: "stale" } });
        const reply = formatMemoryMarkOutcome(applied, args("mark_stale", "mem_verified"));
        expect(reply.split("\n")[0]).toBe("## Eidnara Memory: Applied");
        // The Kernel's admission word for a stale memory is `deny`; under "Applied" a user reads it as the verdict on the command just confirmed.
        expect(reply).not.toMatch(/\bdeny\b/i);
        expect(reply).toContain("by mark_stale on mem_verified\nTo have it back, ");
    });

    test.each([
        ["explicit_reject", "reject", "rejected"],
        ["quarantine", "quarantine", "quarantined"],
    ] as const)("the reply to %s names the receipt and the command that takes it back", (event, outcome, disposition) => {
        for (const objectId of ["mem_rule", "my rule", "rule,", "42"]) {
            for (const replayed of [false, true]) {
                const reply = formatMemoryMarkOutcome(
                    {
                        kind: "applied",
                        result: {
                            object_id: objectId,
                            event,
                            outcome,
                            previous_disposition: "active",
                            disposition,
                            denied: false,
                        },
                        commitSeq: 12,
                        replayed,
                    },
                    args(event, objectId),
                );
                expect(commandsIn(reply)).toEqual([`mark_stale ${markableId(objectId)}`]);
                expect(parseMemoryMarkArgs(commandsIn(reply)[0] ?? "")).toEqual({
                    ok: true,
                    args: args("mark_stale", objectId),
                });
                // The admission word, here `outcome`, is no part of the answer.
                expect(reply.split("\n")[3]).toBe(
                    `Disposition active -> ${disposition}, by ${event} on ${markableId(objectId)}`,
                );
                expect(reply).toContain(
                    `\n${TEXT_STAYS} ${disposition}.\nTo take it back, run:\n/`,
                );
                expect(reply).toContain("refused when this memory has no valid approval.");
                expect(reply).toContain(
                    "Another copy of the same words that you took out can still",
                );
                expect(reply).toContain("\nReceipt #12.");
                expect(reply.split("\n")[0]).toBe(
                    `## Eidnara Memory: ${replayed ? "Recorded Before" : "Applied"}`,
                );
                expect(reply.includes("the memory may have changed since")).toBe(replayed);
            }
        }
        const result = {
            object_id: "mem_rule",
            event,
            outcome,
            previous_disposition: disposition,
            disposition,
            denied: false,
        };
        const repeated = formatMemoryMarkOutcome(
            { kind: "unchanged", result },
            args(event, "mem_rule"),
        );
        expect(repeated).toContain(`\n${TEXT_STAYS} ${disposition}.\nTo take it back, run:\n/`);
    });

    test.each([
        "mark_stale",
        "mark_disputed",
    ] as const)("the reply to %s says nothing of a kept text", async (event) => {
        const h = harness();
        const mark = args(event, "mem_labeled", true);
        const applied = await run(h, mark);
        if (applied.kind !== "applied") throw new Error(applied.kind);
        const { result } = applied;
        const repeated: MemoryMarkOutcome = {
            kind: "unchanged",
            result: { ...result, previous_disposition: result.disposition },
        };
        for (const outcome of [applied, repeated])
            expect(formatMemoryMarkOutcome(outcome, mark)).not.toContain(TEXT_STAYS);
    });

    test("the reply to a contradiction or a dispute names no command", () => {
        for (const [event, disposition] of [
            ["contradict", "contradicted"],
            ["mark_disputed", "disputed"],
        ] as const) {
            const reply = formatMemoryMarkOutcome(
                {
                    kind: "applied",
                    result: {
                        object_id: "mem_rule",
                        event,
                        outcome: "deny",
                        previous_disposition: "active",
                        disposition,
                        denied: false,
                    },
                    commitSeq: 12,
                    replayed: false,
                },
                args(event, "mem_rule"),
            );
            // `commandsIn` reads whole lines alone, and a sentence can name a command as well.
            expect(reply).not.toContain(`/${MEMORY_MARK_COMMAND}`);
        }
    });

    test("a command to confirm runs as its line stands, for an id and evidence of any shape", async () => {
        const h = harness();
        for (const objectId of ["mem_plain", "note one,"]) {
            const seed = { object_id: objectId, decision_kind: "PROJECT_RULES", summary: "r" };
            h.kernel.seedDecision({ ...seed, labeled: false, projectRoot: PROJECT });
            for (const input of [args("quarantine", objectId), args("contradict", objectId)]) {
                const asked = await run(h, input, "none");
                expect(asked.kind).toBe("needs_confirmation");
                const lines = commandsIn(formatMemoryMarkOutcome(asked, input));
                expect(lines).toHaveLength(1);
                expect(parseMemoryMarkArgs(lines[0] ?? "")).toEqual({
                    ok: true,
                    args: { ...input, confirmed: true },
                });
            }
        }
    });

    test("an object id of any shape goes into a command line as one word and comes back whole", () => {
        const whole = ["mem_1", "a/b@c", 'say"it"', "100%", "att:7f", "id:1", "id:my%20rule", "4x"];
        for (const id of whole) expect(markableId(id)).toBe(id);
        const encoded = [
            ...[" ", "my rule", "-x", "--yes", "--id=1", "42", "é", "\u{1f600}"],
            ...["a\tb", "a\u001fb", "\u202e1"],
        ];
        for (const id of encoded) expect(markableId(id)).toMatch(/^--id=[!-~]+$/);
        // An id typed as it stands names what it always named, also one that the list encodes.
        const typed = ["é", "\u{1f600}", "42"].map((id) => [id, id] as const);
        const listed = [...whole, ...encoded].map((id) => [markableId(id), id] as const);
        for (const [word, objectId] of [...typed, ...listed]) {
            expect(parseMemoryMarkArgs(`mark_stale ${word}`)).toMatchObject({
                ok: true,
                args: { objectId },
            });
        }
        for (const word of ["--id=", "--id=%", "-x", "a\u001fb", "--id=a\u001fb"]) {
            expect(parseMemoryMarkArgs(`mark_stale ${word}`)).toMatchObject({ ok: false });
        }
    });

    test("an id with half of a surrogate pair is refused in either spelling", () => {
        for (const half of ["\ud83d", "\ude00", "a\ud83db"]) {
            for (const word of [half, `--id=${half}`]) {
                expect(parseMemoryMarkArgs(`mark_stale ${word}`)).toEqual({
                    ok: false,
                    message: `Invalid object id "${word}". ${MEMORY_MARK_USAGE}`,
                });
            }
        }
    });

    test("an id is marked by its own spelling, beside one that reads like its encoding", async () => {
        const h = harness();
        const pair = ["id:note", "note"];
        for (const object_id of pair)
            h.kernel.seedDecision({ object_id, decision_kind: "PROJECT_RULES", summary: "r" });
        const disposed = () => pair.map((id) => h.kernel.objects.get(id)?.disposition);
        for (const [word, after] of [
            ["id:note", ["stale", "active"]],
            ["note", ["stale", "stale"]],
        ] as const) {
            const parsed = parseMemoryMarkArgs(`mark_stale ${word}`);
            if (!parsed.ok) throw new Error(parsed.message);
            expect(await run(h, parsed.args)).toMatchObject({ kind: "applied" });
            expect(disposed()).toEqual([...after]);
        }
    });

    test("a receipt stands under the stored id, however the id is typed or shown", async () => {
        const keyOf = (objectId: string) =>
            memoryMarkOperationId(SESSION, args("mark_stale", objectId)).split("\u001f");
        // The key the command has always used for an id that one word can name.
        for (const id of ["mem_1", "id:note%20one", "é", "42", "note one"])
            expect(keyOf(id)).toEqual([SESSION, "mark_stale", id]);
        expect(keyOf("-x")).toEqual([SESSION, "mark_stale", "--id=-x"]);
        expect(keyOf("a\u001fb")).toEqual([SESSION, "mark_stale", "--id=a%1Fb"]);
        expect(keyOf("--id=-x")).not.toEqual(keyOf("-x"));

        const h = harness();
        for (const object_id of ["id:note%20one", "note one"]) {
            h.kernel.seedDecision({ object_id, decision_kind: "PROJECT_RULES", summary: "r" });
            expect(await run(h, args("mark_stale", object_id))).toMatchObject({
                kind: "applied",
                replayed: false,
            });
        }
    });

    test("no reply prints a stored id's control or direction characters", () => {
        const objectId = "a\nb\u001b[31m\u202ec";
        const shown = "--id=a%0Ab%1B%5B31m%E2%80%AEc";
        const surfaces = { auto_inject: "hidden", auto_search: "hidden" } as const;
        const result = {
            object_id: objectId,
            event: "mark_stale" as const,
            outcome: "deny",
            previous_disposition: "rejected",
            disposition: "rejected",
            denied: false,
        };
        const preview = {
            ...result,
            visibility_changes: true,
            current: { ...surfaces, explicit_search: "visible" as const },
            projected: { ...surfaces, explicit_search: "hidden" as const },
        } as DispositionPreview;
        const replies = [
            formatMemoryMarkConfirmation(preview),
            ...[
                { kind: "needs_confirmation", preview } as const,
                { kind: "declined", preview } as const,
                { kind: "unchanged", result } as const,
                { kind: "denied", result } as const,
                { kind: "applied", result, commitSeq: 1, replayed: false } as const,
            ].map((outcome) => formatMemoryMarkOutcome(outcome, args("mark_stale", objectId))),
        ];
        for (const reply of replies) {
            expect(reply).toContain(shown);
            for (const raw of ["\u001b", "\u202e", "a\nb"]) expect(reply).not.toContain(raw);
        }
    });

    test("a user's applied mark gives the agent's tool no token that passes over a change the agent has not read", async () => {
        const h = harness();
        const mutation = { actor: "agent:opencode", cause: "archive" };
        // The agent reads the memory, another commit changes it, and then the user marks it.
        await h.client.read({ surface: "explicit_search", objectIds: ["mem_verified"] });
        h.kernel.touch("mem_verified");
        expect(await run(h, args("mark_stale", "mem_verified", true))).toMatchObject({
            kind: "applied",
        });
        expect(
            await h.client.archive("mem_verified", { ...mutation, operationId: "archive-1" }),
        ).toEqual({ state: { kind: "conflict", reason: "known_as_of_advanced" } });

        // The agent's own dispute is its own commit, whose token it keeps: its next commit needs no read.
        const outcome = await runMemoryMarkCommand({
            client: h.client,
            operationId: "dispute-1",
            actor: "agent:opencode",
            sourceKind: "assistant",
            args: args("mark_disputed", "mem_labeled", true),
        });
        expect(outcome).toMatchObject({ kind: "applied" });
        h.transport.calls.length = 0;
        await h.client.archive("mem_labeled", { ...mutation, operationId: "archive-2" });
        expect(h.transport.methods()).toEqual(["kernel.commit"]);
    });

    test("a relaxation without an approval is denied before anything is written", async () => {
        const h = harness();
        // Hiding a labeled row from `explicit_search` is a visibility change, so the flag confirms it.
        await run(h, args("quarantine", "mem_labeled", true));
        const receipts = h.kernel.receipts.size;
        const outcome = await run(h, args("mark_stale", "mem_labeled"));
        expect(outcome).toMatchObject({
            kind: "denied",
            result: { denied: true, disposition: "quarantined" },
        });
        expect(h.kernel.receipts.size).toBe(receipts);
        expect(h.kernel.objects.get("mem_labeled")?.disposition).toBe("quarantined");
        const reply = formatMemoryMarkOutcome(outcome, args("mark_stale", "mem_labeled"));
        expect(reply).toContain("Denied");
        // The memory stays quarantined, and a `mark_stale`'s reply has no line on the kept text.
        expect(reply).not.toContain(TEXT_STAYS);
    });

    test("a quarantine of a rejected memory changes no surface, and its reply still says that the text is kept", async () => {
        const h = harness();
        await run(h, args("explicit_reject", "mem_labeled", true));
        const mark = args("quarantine", "mem_labeled");
        const applied = await run(h, mark);
        expect(applied).toMatchObject({
            kind: "applied",
            result: { previous_disposition: "rejected", disposition: "quarantined" },
            visibilityChanged: false,
        });
        expect(formatMemoryMarkOutcome(applied, mark)).toContain(
            `\nThe memory's text stays in the store and is hidden from every read.\n${NO_WAY_BACK}\n`,
        );
    });

    test("repeating a command with the same identity replays the receipt", async () => {
        const h = harness();
        const first = await run(h, args("mark_disputed", "mem_labeled"));
        const again = await run(h, args("mark_disputed", "mem_labeled"));
        expect(again).toEqual(replayOf(first));
        expect(h.kernel.receipts.size).toBe(1);
        expect(formatMemoryMarkOutcome(again, args("mark_disputed", "mem_labeled"))).toContain(
            "## Eidnara Memory: Recorded Before\n",
        );
    });

    test("a repeat after the object moved on still replays instead of being judged again", async () => {
        const h = harness();
        const first = await run(h, args("mark_stale", "mem_labeled"));
        expect(first.kind).toBe("applied");
        await run(h, args("quarantine", "mem_labeled", true));
        const receipts = h.kernel.receipts.size;
        // Judged fresh, `mark_stale` on a quarantined object would be a denied relaxation.
        const again = await run(h, args("mark_stale", "mem_labeled"));
        expect(again).toEqual(replayOf(first));
        expect(h.kernel.receipts.size).toBe(receipts);
        expect(h.kernel.objects.get("mem_labeled")?.disposition).toBe("quarantined");
    });

    /** The command as a user gives it, where a repeat is a wish of its own. */
    const wish = (h: ReturnType<typeof harness>, input: MemoryMarkArgs) =>
        runMemoryMarkCommand({
            client: h.client,
            operationId: memoryMarkOperationId(SESSION, input),
            repeats: true,
            actor: "user:test",
            args: input,
        });

    test("a user's repeat is applied as often as it changes the object, however often that is", async () => {
        const h = harness();
        h.kernel.seedApproval("approval-1", PROJECT);
        const rule = h.kernel.objects.get("mem_labeled");
        if (rule) rule.approval_object_id = "approval-1";
        const stale = args("mark_stale", "mem_labeled", true);
        const reject = args("explicit_reject", "mem_labeled", true);
        for (let round = 0; round < 40; round += 1) {
            for (const [input, disposition] of [
                [stale, "stale"],
                [reject, "rejected"],
            ] as const) {
                const before = h.transport.calls.length;
                expect(await wish(h, input)).toMatchObject({
                    kind: "applied",
                    replayed: false,
                    result: { disposition },
                });
                expect(rule?.disposition).toBe(disposition);
                // A first mark asks once, a repeat twice, a rejection once more for its way back, and then each commits.
                const asked = (round === 0 ? 1 : 2) + (input === reject ? 1 : 0);
                expect(h.transport.calls.length - before).toBe(asked + 1);
            }
        }
        expect(h.kernel.receipts.size).toBe(80);
        const again = await wish(h, reject);
        expect(again).toMatchObject({ kind: "unchanged", result: { disposition: "rejected" } });
        const reply = formatMemoryMarkOutcome(again, reject);
        expect(reply).toContain("mem_labeled is rejected already");
        expect(commandsIn(reply)).toEqual(["mark_stale mem_labeled"]);
        expect(h.kernel.receipts.size).toBe(80);
    });

    test("of two marks given at once, the later is told that its mark was recorded before", async () => {
        const h = harness();
        const stale = args("mark_stale", "mem_labeled", true);
        const outcomes = await Promise.all([wish(h, stale), wish(h, stale)]);
        expect(outcomes).toMatchObject([
            { kind: "applied", replayed: false },
            { kind: "applied", replayed: true },
        ]);
        expect(outcomes.map((outcome) => formatMemoryMarkOutcome(outcome, stale))).toEqual([
            expect.stringMatching(/^## Eidnara Memory: Applied\n[\s\S]*Receipt #3\.$/),
            expect.stringMatching(
                /^## Eidnara Memory: Recorded Before\n[\s\S]*Receipt #3\. It was/,
            ),
        ]);
        expect(h.kernel.receipts.size).toBe(1);
    });

    test("a user's repeat of a dispute with the same evidence records it once", async () => {
        const h = harness();
        const dispute = args("mark_disputed", "mem_labeled", true);
        expect(await wish(h, dispute)).toMatchObject({ kind: "applied", replayed: false });
        expect(await wish(h, dispute)).toMatchObject({ kind: "unchanged" });
        expect(h.kernel.receipts.size).toBe(1);
    });

    test("a user's repeat that a held memory does not allow is denied, not reported as applied", async () => {
        const h = harness();
        const stale = args("mark_stale", "mem_labeled", true);
        await wish(h, stale);
        await wish(h, args("quarantine", "mem_labeled", true));
        expect(await wish(h, stale)).toMatchObject({
            kind: "denied",
            result: { disposition: "quarantined" },
        });
        expect(h.kernel.receipts.size).toBe(2);
    });

    test("a repeat asks the daemon nothing more once the session is gone", async () => {
        const h = harness();
        const stale = args("mark_stale", "mem_labeled", true);
        await wish(h, stale);
        const before = h.transport.calls.length;
        const outcome = await runMemoryMarkCommand({
            client: h.client,
            operationId: memoryMarkOperationId(SESSION, stale),
            repeats: true,
            actor: "user:test",
            args: stale,
            isCancelled: () => h.transport.calls.length > before,
        });
        expect(outcome).toMatchObject({ kind: "refused", state: { kind: "cancelled" } });
        expect(h.transport.calls.length - before).toBe(1);
    });

    /** Loses the answer of every commit from now on, or its verdict alone, after the daemon has recorded it. */
    function loseCommitAnswers(
        h: ReturnType<typeof harness>,
        what: "answer" | "verdict",
    ): () => void {
        const { transport } = h;
        const call = transport.call.bind(transport);
        transport.call = async (request) => {
            const reply = await call(request);
            const body = request.body as { preview?: boolean };
            if (request.method !== "kernel.commit" || body.preview) return reply;
            if (what === "verdict") return { ...(reply as object), dispositions: [] };
            throw new HostCallError("outcome_unknown", "deadline", "request_deadline");
        };
        return () => {
            transport.call = call;
        };
    }

    for (const [which, repeat, what] of [
        ["a first one", false, "answer"],
        ["a repeat", true, "answer"],
        ["a first one that came without its verdict", false, "verdict"],
    ] as const) {
        test(`the line of a mark whose answer was lost settles that mark, ${which}`, async () => {
            const h = harness();
            h.kernel.seedApproval("approval-1", PROJECT);
            const rule = h.kernel.objects.get("mem_labeled");
            if (!rule) throw new Error("no rule");
            rule.approval_object_id = "approval-1";
            const stale = args("mark_stale", "mem_labeled", true);
            if (repeat) {
                await wish(h, stale);
                await wish(h, args("explicit_reject", "mem_labeled", true));
            }
            const answersCome = loseCommitAnswers(h, what);
            const lost = await wish(h, stale);
            expect(lost).toMatchObject({ kind: "refused", step: "commit", open: "sent" });
            const reply = formatMemoryMarkOutcome(lost, stale);
            expect(reply).toStartWith("## Eidnara Memory: Outcome Unknown\n");
            expect(commandsIn(reply)).toEqual(["mark_stale mem_labeled --yes"]);
            expect(commandsIn(reply).map((line) => parseMemoryMarkArgs(line))).toEqual([
                { ok: true, args: stale },
            ]);
            expect(rule.disposition).toBe("stale");
            // Another lost answer leaves it as unknown as before.
            if (what === "answer") expect(await wish(h, stale)).toEqual(lost);
            answersCome();

            await run(h, args("quarantine", "mem_labeled", true));
            const receipts = h.kernel.receipts.size;
            const settled = await wish(h, stale);
            expect(settled).toMatchObject({ kind: "applied", replayed: true });
            expect(formatMemoryMarkOutcome(settled, stale)).toStartWith(
                "## Eidnara Memory: Recorded Before\n",
            );
            expect(h.kernel.receipts.size).toBe(receipts);
            expect(rule.disposition).toBe("quarantined");

            // The next one is a new wish, judged against the memory as it stands.
            expect(await wish(h, stale)).toMatchObject({
                kind: "applied",
                replayed: false,
                result: { previous_disposition: "quarantined", disposition: "stale" },
            });
        });
    }

    test("the line of a rejection whose answer was lost says that no mark takes it back", async () => {
        const h = harness();
        const reject = args("explicit_reject", "mem_labeled", true);
        const answersCome = loseCommitAnswers(h, "answer");
        expect(await wish(h, reject)).toMatchObject({ kind: "refused", open: "sent" });
        answersCome();
        const settled = await wish(h, reject);
        expect(settled).toMatchObject({ kind: "applied", replayed: true });
        const reply = formatMemoryMarkOutcome(settled, reject);
        expect(reply).toContain(`\n${NO_WAY_BACK}\nReceipt #`);
        expect(reply).not.toContain("mark_stale");
        expect(h.kernel.receipts.size).toBe(1);
    });

    test("a refusal that is known keeps its heading, and the line is judged anew", async () => {
        const h = harness();
        const stale = args("mark_stale", "mem_labeled", true);
        const refused = await runMemoryMarkCommand({
            client: h.client,
            operationId: memoryMarkOperationId(SESSION, stale),
            repeats: true,
            actor: "user:test",
            args: stale,
            // Asked between the preview and the commit.
            isCancelled: () => {
                h.kernel.nextCommitState = { kind: "unavailable", reason: "store_unavailable" };
                return false;
            },
        });
        const reply = formatMemoryMarkOutcome(refused, stale);
        expect(reply).toStartWith("## Eidnara Memory: Commit Refused\n");
        expect(reply).not.toContain("needs memory on");
        const before = h.transport.calls.length;
        expect(await wish(h, stale)).toMatchObject({ kind: "applied", replayed: false });
        // The preview and the commit.
        expect(h.transport.calls.length - before).toBe(2);
    });

    test.each([
        "explicit_reject",
        "quarantine",
    ] as const)("%s of a memory without an approval says before it and behind it that no mark takes it back", async (event) => {
        const h = harness();
        const mark = args(event, "mem_labeled");
        const asked = await run(h, mark, "none");
        const question = formatMemoryMarkOutcome(asked, mark);
        expect(question).toEndWith(`\n- explicit_search: labeled -> hidden\n\n${NO_WAY_BACK}`);

        h.transport.calls.length = 0;
        const questions: string[] = [];
        const applied = await run(h, mark, async (_preview, question) => {
            questions.push(question);
            return true;
        });
        expect(questions).toEqual([expect.stringMatching(/brings it back\.$/)]);
        expect(applied).toMatchObject({ kind: "applied" });
        const operation = { op: "disposition", object_id: "mem_labeled", event };
        const back = { ...operation, event: "mark_stale" };
        const sent = h.transport.calls.map(({ body }) => body as Record<string, unknown>);
        expect(sent.map(({ preview, operations }) => [preview, operations])).toEqual([
            [true, [operation]],
            [true, [operation, back]],
            [undefined, [operation]],
        ]);
        const keys = sent.map(({ intent }) => (intent as { operation_key: string }).operation_key);
        expect(keys[2]).toBe(keys[0]);
        expect(keys[1]).not.toBe(keys[0]);
        expect(sent[1]).toMatchObject({
            source_kind: "user",
            intent: {
                request_digest: deriveRequestDigest({
                    operations: [operation, back] as DispositionOperation[],
                    sourceKind: "user",
                }),
            },
        });
        expect(h.kernel.receipts.size).toBe(1);

        const again = await wish(h, { ...mark, confirmed: true });
        expect(again).toMatchObject({ kind: "unchanged" });
        for (const outcome of [applied, again]) {
            const reply = formatMemoryMarkOutcome(outcome, mark);
            expect(reply).toContain(
                `\nThe memory's text stays in the store and is hidden from every read.\n${NO_WAY_BACK}`,
            );
            expect(reply).not.toContain("mark_stale");
        }
        // It is true: the mark that the answer leaves out is denied.
        expect(await wish(h, args("mark_stale", "mem_labeled"))).toMatchObject({ kind: "denied" });
    });

    /** `mem_labeled` with a valid approval, as capture leaves a user's own rule. */
    function approved() {
        const h = harness();
        h.kernel.seedApproval("approval-1", PROJECT);
        const rule = h.kernel.objects.get("mem_labeled");
        if (rule) rule.approval_object_id = "approval-1";
        return h;
    }

    test.each([
        ["explicit_reject", "rejected"],
        ["quarantine", "quarantined"],
    ] as const)("%s of a memory whose approval stands names the command that takes it back", async (event, disposition) => {
        const h = approved();
        const mark = args(event, "mem_labeled");
        const questions: string[] = [];
        const applied = await run(h, mark, async (_preview, question) => {
            questions.push(question);
            return true;
        });
        expect(questions).toEqual([expect.stringMatching(/labeled -> hidden$/)]);
        const again = await wish(h, { ...mark, confirmed: true });
        expect(again).toMatchObject({ kind: "unchanged" });
        for (const outcome of [applied, again])
            expect(formatMemoryMarkOutcome(outcome, mark)).toContain(
                `\n${wayBackLines(disposition)}`,
            );
        const back = parseMemoryMarkArgs(
            commandsIn(formatMemoryMarkOutcome(applied, mark))[0] ?? "",
        );
        if (!back.ok) throw new Error(back.message);
        expect(await wish(h, back.args)).toMatchObject({
            kind: "applied",
            result: { previous_disposition: disposition, disposition: "stale" },
        });
    });

    test("the line of a rejection whose answer was lost names the way back of a memory that was brought back since", async () => {
        const h = approved();
        const rule = h.kernel.objects.get("mem_labeled");
        if (!rule) throw new Error("mem_labeled was not seeded");
        const reject = args("explicit_reject", "mem_labeled", true);
        const answersCome = loseCommitAnswers(h, "answer");
        expect(await wish(h, reject)).toMatchObject({ kind: "refused", open: "sent" });
        answersCome();
        await run(h, args("mark_stale", "mem_labeled", true));
        rule.approval_object_id = null;
        const receipts = h.kernel.receipts.size;

        const settled = await wish(h, reject);
        expect(settled).toMatchObject({ kind: "applied", replayed: true });
        const reply = formatMemoryMarkOutcome(settled, reject);
        expect(reply).toContain(`\n${wayBackLines("rejected")}\n`);
        expect(reply).not.toContain(NO_WAY_BACK);
        expect(rule.disposition).toBe("stale");
        expect(h.kernel.receipts.size).toBe(receipts);
    });

    test("a rejection that is denied asks nothing of its way back", async () => {
        const h = harness();
        await run(h, args("quarantine", "mem_labeled", true));
        h.transport.calls.length = 0;
        const outcome = await run(h, args("explicit_reject", "mem_labeled"));
        expect(outcome).toMatchObject({ kind: "denied" });
        expect(h.transport.calls).toHaveLength(1);
    });

    type Verdict = Record<
        "object_id" | "event" | "previous_disposition" | "disposition",
        string
    > & { denied: boolean };
    type Previews = { previews: Verdict[] };
    const changed =
        (which: 0 | 1, change: Partial<Verdict>) =>
        ({ previews, ...reply }: Previews) => ({
            ...reply,
            previews: previews.map((verdict, at) =>
                at === which ? { ...verdict, ...change } : verdict,
            ),
        });
    test.each<[string, (reply: Previews) => unknown]>([
        [
            "no answer",
            () => {
                throw new HostCallError("outcome_unknown", "gone", "route_gone");
            },
        ],
        ["a refusal", () => ({ state: { kind: "unavailable", reason: "store_unavailable" } })],
        [
            "a receipt",
            (reply) => ({ ...reply, receipt: { commit_seq: 1, replayed: true }, previews: [] }),
        ],
        ["a verdict for another object", changed(1, { object_id: "mem_verified" })],
        ["a verdict for another object ahead of it", changed(0, { object_id: "mem_verified" })],
        ["a verdict for another mark", changed(1, { event: "mark_disputed" })],
        ["a verdict for another mark ahead of it", changed(0, { event: "quarantine" })],
        ["a denial that brings it back", changed(1, { disposition: "stale" })],
        [
            "a verdict from another state than the mark leaves",
            changed(1, { previous_disposition: "quarantined", disposition: "quarantined" }),
        ],
        [
            "a mark that hides nothing",
            ({ previews: [mark, back], ...reply }) => ({
                ...reply,
                previews: [
                    { ...mark, disposition: "stale" },
                    { ...back, previous_disposition: "stale", disposition: "stale" },
                ],
            }),
        ],
        [
            "verdicts from another state than the mark's own",
            changed(0, { previous_disposition: "stale" }),
        ],
        [
            "the verdicts in another order",
            ({ previews, ...reply }) => ({ ...reply, previews: previews.toReversed() }),
        ],
        [
            "one verdict alone",
            ({ previews, ...reply }) => ({ ...reply, previews: previews.slice(1) }),
        ],
    ])("a rejection whose way back got %s reads as one that has it, and is applied once", async (what, answer) => {
        const h = harness();
        const call = h.transport.call.bind(h.transport);
        const asked: unknown[] = [];
        h.transport.call = async (request) => {
            const reply = await call(request);
            const { operations, intent, preview } = request.body as Record<string, unknown>;
            if ((operations as unknown[]).length !== 2) return reply;
            asked.push({ operations, intent, preview });
            return answer(reply as Previews);
        };
        const mark = args("explicit_reject", "mem_labeled");
        const questions: string[] = [];
        const applied = await run(h, mark, async (_preview, question) => {
            expect(h.kernel.receipts.size).toBe(0);
            questions.push(question);
            return true;
        });
        expect(questions).toEqual([expect.stringMatching(/labeled -> hidden$/)]);
        // The client sends a preview whose answer was lost once more, as it was.
        expect(asked).toHaveLength(what === "no answer" ? 2 : 1);
        expect(asked.at(-1)).toEqual(asked[0]);
        expect(applied).toMatchObject({ kind: "applied", replayed: false });
        expect(formatMemoryMarkOutcome(applied, mark)).toContain(`\n${wayBackLines("rejected")}\n`);
        expect(h.kernel.receipts.size).toBe(1);
        expect(h.kernel.objects.get("mem_labeled")?.disposition).toBe("rejected");
        // The command that the answer names is refused, as the answer says it can be.
        const back = parseMemoryMarkArgs(commandsIn(formatMemoryMarkOutcome(applied, mark))[0]);
        if (!back.ok) throw new Error(back.message);
        expect(await wish(h, back.args)).toMatchObject({ kind: "denied" });
        expect(h.kernel.objects.get("mem_labeled")?.disposition).toBe("rejected");
    });

    test("a rejection asks nothing of its way back once the session is gone", async () => {
        const h = harness();
        const mark = args("explicit_reject", "mem_labeled", true);
        const outcome = await runMemoryMarkCommand({
            client: h.client,
            operationId: memoryMarkOperationId(SESSION, mark),
            actor: "user:test",
            args: mark,
            isCancelled: () => h.transport.calls.length > 0,
        });
        expect(outcome).toMatchObject({ kind: "refused", state: { kind: "cancelled" } });
        expect(h.transport.calls).toHaveLength(1);
    });

    for (const ended of ["session", "signal"] as const)
        for (const during of ["the preview of the way back", "the read of the list"] as const)
            test(`a ${ended} that ends during ${during} leads to no question`, async () => {
                const h = harness();
                const controller = new AbortController();
                let isOver = false;
                const end = () => {
                    if (ended === "signal") controller.abort();
                    else isOver = true;
                };
                const call = h.transport.call.bind(h.transport);
                h.transport.call = async (request) => {
                    const reply = await call(request);
                    const { operations } = request.body as { operations: unknown[] };
                    if (operations.length === 2 && during === "the preview of the way back") end();
                    return reply;
                };
                let reads = 0;
                const mark = args("explicit_reject", "mem_labeled");
                const outcome = await runMemoryMarkCommand({
                    client: h.client,
                    operationId: memoryMarkOperationId(SESSION, mark),
                    actor: "user:test",
                    args: mark,
                    confirm: UNEXPECTED_CONFIRMATION,
                    readListed: async () => {
                        reads += 1;
                        end();
                        return undefined;
                    },
                    ...(ended === "signal"
                        ? { signal: controller.signal }
                        : { isCancelled: () => isOver }),
                });
                expect(outcome).toMatchObject({ kind: "refused", state: { kind: "cancelled" } });
                expect(reads).toBe(during === "the read of the list" ? 1 : 0);
                expect(h.kernel.receipts.size).toBe(0);
            });

    test("no punctuation touches an id that a reply shows", async () => {
        for (const objectId of ["mem_rule", "my rule"]) {
            const shown = markableId(objectId);
            const result = {
                object_id: objectId,
                event: "explicit_reject" as const,
                outcome: "reject",
                previous_disposition: "active" as const,
                disposition: "rejected" as const,
                denied: false,
            };
            const visible = { auto_inject: "visible", auto_search: "visible" } as const;
            const preview = {
                ...result,
                visibility_changes: true,
                current: { ...visible, explicit_search: "visible" },
                projected: { ...visible, explicit_search: "hidden" },
            } as DispositionPreview;
            for (const outcome of [
                { kind: "needs_confirmation", preview },
                { kind: "declined", preview },
                { kind: "unchanged", result },
                { kind: "denied", result },
                { kind: "applied", result, commitSeq: 12, replayed: false },
                ...(["sent", "recorded"] as const).map((open) => ({
                    kind: "refused" as const,
                    step: "commit" as const,
                    state: { kind: "unavailable", reason: "outcome_unknown" } as const,
                    open,
                })),
            ] satisfies MemoryMarkOutcome[]) {
                const reply = formatMemoryMarkOutcome(outcome, args("explicit_reject", objectId));
                const pieces = reply.split(shown);
                expect(pieces.length).toBeGreaterThan(1);
                for (const after of pieces.slice(1)) expect(after).toMatch(/^(\s|$)/);
            }
        }
    });

    test("a denial recorded by the commit itself is reported as denied", async () => {
        const h = harness();
        // The object is quarantined by another writer between the preview and the confirmed commit.
        const outcome = await run(h, args("mark_stale", "mem_verified"), async () => {
            const quarantine = await run(h, args("quarantine", "mem_verified", true));
            expect(quarantine.kind).toBe("applied");
            return true;
        });
        expect(outcome).toMatchObject({
            kind: "denied",
            result: { denied: true, disposition: "quarantined", event: "mark_stale" },
        });
        expect(formatMemoryMarkOutcome(outcome, args("mark_stale", "mem_verified"))).toContain(
            "Denied",
        );
        expect(h.kernel.objects.get("mem_verified")?.disposition).toBe("quarantined");
    });

    test("a session that ends after the preview commits nothing", async () => {
        const h = harness();
        let ended = false;
        const outcome = await runMemoryMarkCommand({
            client: h.client,
            operationId: memoryMarkOperationId(SESSION, args("mark_stale", "mem_labeled")),
            actor: "user:test",
            args: args("mark_stale", "mem_labeled"),
            isCancelled: () => ended,
            confirm: UNEXPECTED_CONFIRMATION,
        });
        expect(outcome.kind).toBe("applied");
        ended = true;
        const cancelled = await runMemoryMarkCommand({
            client: h.client,
            operationId: memoryMarkOperationId(SESSION, args("mark_disputed", "mem_labeled")),
            actor: "user:test",
            args: args("mark_disputed", "mem_labeled"),
            isCancelled: () => ended,
        });
        expect(cancelled).toEqual({
            kind: "refused",
            step: "commit",
            state: { kind: "cancelled" },
        });
        expect(h.transport.methods().filter((method) => method === "kernel.commit")).toHaveLength(
            3,
        );
        expect(h.kernel.objects.get("mem_labeled")?.disposition).toBe("stale");
    });

    test("an actor carrying the key separator is refused before any call", async () => {
        const h = harness();
        const outcome = await run(
            h,
            args("mark_stale", "mem_labeled"),
            UNEXPECTED_CONFIRMATION,
            "user\u001fx",
        );
        expect(outcome).toEqual({
            kind: "refused",
            step: "preview",
            state: { kind: "invalid", reason: "invalid_input" },
        });
        expect(h.transport.calls).toEqual([]);
    });

    test("a refused preview names the state and writes nothing", async () => {
        const h = harness();
        const outcome = await run(h, args("quarantine", "mem_missing"));
        expect(outcome).toEqual({
            kind: "refused",
            step: "preview",
            state: { kind: "invalid", reason: "not_found" },
        });
        expect(h.kernel.receipts.size).toBe(0);
        expect(formatMemoryMarkOutcome(outcome, args("quarantine", "mem_missing"))).toContain(
            "invalid:not_found",
        );
    });

    test("a verdict for another object or event, or one that contradicts itself, never decides the one the user named", async () => {
        // A well-typed reply whose verdict names a different object would otherwise skip the prompt and commit the requested operation blind.
        const available = { kind: "available" } as const;
        const verdict = (object_id: string, event: MemoryMarkArgs["event"]) => ({
            object_id,
            event,
            outcome: "deny",
            previous_disposition: "active",
            disposition: "stale",
            denied: false,
        });
        const quiet = {
            auto_inject: "hidden",
            auto_search: "hidden",
            explicit_search: "labeled",
        } as const;
        const preview = (object_id: string, event: MemoryMarkArgs["event"]) => ({
            ...verdict(object_id, event),
            current: quiet,
            projected: quiet,
            visibility_changes: false,
        });
        let commits = 0;
        const stub = (previews: unknown[], dispositions: unknown[]) =>
            ({
                person: () => undefined,
                previewDispositions: async () => ({ state: available, known_as_of: 1, previews }),
                commit: async () => {
                    commits += 1;
                    return {
                        state: available,
                        receipt: { commit_seq: 2, replayed: false },
                        known_as_of: 2,
                        tokens: [],
                        merged: [],
                        dispositions,
                    };
                },
            }) as unknown as KernelClient;
        const base = {
            operationId: "op",
            actor: "user:test",
            args: args("mark_stale", "mem_a"),
            confirm: UNEXPECTED_CONFIRMATION,
        };
        const refused = {
            kind: "refused",
            step: "preview",
            state: { kind: "invalid", reason: "internal" },
        } as const;
        for (const previews of [
            [],
            [preview("mem_b", "mark_stale")],
            [preview("mem_a", "quarantine")],
            [preview("mem_a", "mark_stale"), preview("mem_b", "mark_stale")],
            [{ ...preview("mem_a", "mark_stale"), denied: true }],
        ]) {
            const outcome = await runMemoryMarkCommand({ ...base, client: stub(previews, []) });
            expect(outcome).toEqual(refused);
        }
        expect(commits).toBe(0);

        for (const committed of [
            verdict("mem_b", "mark_stale"),
            { ...verdict("mem_a", "mark_stale"), denied: true },
        ]) {
            const unknown = await runMemoryMarkCommand({
                ...base,
                client: stub([preview("mem_a", "mark_stale")], [committed]),
            });
            expect(unknown).toEqual({
                kind: "refused",
                step: "commit",
                state: { kind: "unavailable", reason: "outcome_unknown" },
                open: "sent",
            });
        }
        expect(commits).toBe(2);
    });

    test("a mark without evidence that another session sends again records nothing, and a dispute with other evidence does", async () => {
        /** The command in a session of its own: another window, the other harness, or one `opencode run`. */
        const from = (h: ReturnType<typeof harness>, session: string, input: MemoryMarkArgs) =>
            runMemoryMarkCommand({
                client: new KernelClient({
                    transport: h.transport,
                    enabled: true,
                    sessionId: session,
                    projectRoot: PROJECT,
                }),
                operationId: memoryMarkOperationId(session, input),
                repeats: true,
                actor: "user:test",
                args: input,
            });
        const applied = { kind: "applied", replayed: false };
        for (const [event, disposition] of [
            ["mark_stale", "stale"],
            ["explicit_reject", "rejected"],
            ["quarantine", "quarantined"],
        ] as const) {
            const h = harness();
            const mark = args(event, "mem_labeled", true);
            expect(await from(h, "ses-one", mark)).toMatchObject(applied);
            const again = await from(h, "ses-two", mark);
            expect(again).toMatchObject({ kind: "unchanged", result: { disposition } });
            expect(formatMemoryMarkOutcome(again, mark)).toContain(
                `mem_labeled is ${disposition} already, so ${event} changes nothing. Nothing was written.`,
            );
            expect(h.kernel.receipts.size).toBe(1);
        }
        // Evidence that the memory does not hold yet is written, though the disposition stays.
        for (const event of ["mark_disputed", "contradict"] as const) {
            const h = harness();
            const dispute = args(event, "mem_labeled", true);
            expect(await from(h, "ses-one", dispute)).toMatchObject(applied);
            const other = { ...dispute, evidenceRef: { path: "src/main.rs", git_object_id: OID } };
            expect(await from(h, "ses-two", other)).toMatchObject(applied);
            expect(h.kernel.receipts.size).toBe(2);
        }
    });
});

describe("runMemoryMarkCommand cancellation", () => {
    test("the caller's signal reaches each preview and the commit", async () => {
        const h = harness();
        const controller = new AbortController();
        // A rejection asks for its way back too.
        const input = args("quarantine", "mem_verified", true);
        const outcome = await runMemoryMarkCommand({
            client: h.client,
            operationId: memoryMarkOperationId(SESSION, input),
            actor: "user:test",
            args: input,
            signal: controller.signal,
        });
        expect(outcome).toMatchObject({ kind: "applied", replayed: false });
        expect(h.transport.calls).toHaveLength(3);
        for (const call of h.transport.calls) expect(call.signal).toBe(controller.signal);
    });
});

describe("runMemoryMarkCommand approval authority", () => {
    function approvedQuarantine() {
        const h = harness();
        h.kernel.seedApproval("approval-1", PROJECT);
        const object = h.kernel.seedDecision({
            object_id: "mem_held",
            decision_kind: "PROJECT_RULES",
            summary: "held",
            disposition: "quarantined",
            projectRoot: PROJECT,
        });
        object.approval_object_id = "approval-1";
        return h;
    }

    test("an assistant-sourced dispute is refused on a memory that rests on an approval", async () => {
        const h = approvedQuarantine();
        const input = args("mark_disputed", "mem_held", true);
        const outcome = await runMemoryMarkCommand({
            client: h.client,
            operationId: memoryMarkOperationId(SESSION, input),
            actor: "agent:test",
            sourceKind: "assistant",
            args: input,
        });
        expect(outcome).toEqual({
            kind: "refused",
            step: "preview",
            state: { kind: "invalid", reason: "admission_policy" },
        });
        expect(
            h.transport.calls.map((call) => (call.body as { preview?: boolean }).preview),
        ).toEqual([true]);
        expect(h.kernel.receipts.size).toBe(0);
        expect(h.kernel.objects.get("mem_held")?.disposition).toBe("quarantined");
    });

    test("a user command relaxes through the stored approval", async () => {
        const h = approvedQuarantine();
        const outcome = await run(h, args("mark_disputed", "mem_held", true));
        expect(outcome).toMatchObject({
            kind: "applied",
            result: { previous_disposition: "quarantined", disposition: "disputed", denied: false },
        });
        expect(h.kernel.objects.get("mem_held")?.disposition).toBe("disputed");
    });
});

describe("runMemoryMarkCommand request digest", () => {
    test("the preview and the commit carry one digest of the operation and the source kind", async () => {
        for (const sourceKind of ["user", "assistant"] as const) {
            const h = harness();
            const input = args("contradict", "mem_verified", true);
            const outcome = await runMemoryMarkCommand({
                client: h.client,
                operationId: memoryMarkOperationId(SESSION, input),
                actor: "user:test",
                args: input,
                ...(sourceKind === "user" ? {} : { sourceKind }),
            });
            expect(outcome).toMatchObject({ kind: "applied", replayed: false });
            const bodies = h.transport.calls.map((call) => call.body as Record<string, any>);
            expect(bodies.map((body) => body.preview === true)).toEqual([true, false]);
            const digest = deriveRequestDigest({
                operations: [
                    {
                        op: "disposition",
                        object_id: "mem_verified",
                        event: "contradict",
                        evidence_ref: { path: "src/lib.rs", git_object_id: OID },
                    },
                ],
                sourceKind,
            });
            for (const body of bodies) {
                expect(body.source_kind).toBe(sourceKind);
                expect(body.intent.request_digest).toBe(digest);
            }
        }
    });
});

describe("memoryMarkOperationId flag order", () => {
    test("both flag orders parse to one args value and one identity", () => {
        const pathFirst = parseMemoryMarkArgs(
            `mark_disputed mem_1 --path src/a.rs@${OID} --evidence ev`,
        );
        const evidenceFirst = parseMemoryMarkArgs(
            `mark_disputed mem_1 --evidence ev --path src/a.rs@${OID}`,
        );
        if (!pathFirst.ok || !evidenceFirst.ok) throw new Error("both orders parse");
        expect(evidenceFirst.args).toEqual(pathFirst.args);
        expect(memoryMarkOperationId(SESSION, evidenceFirst.args)).toBe(
            memoryMarkOperationId(SESSION, pathFirst.args),
        );
    });
});

describe("runMemoryMarkCommand after a commit that was lost and did not land", () => {
    test("the line given again is judged anew, and asks where the memory has moved since", async () => {
        const h = harness();
        const give = (input: MemoryMarkArgs, confirm?: () => Promise<boolean>) =>
            runMemoryMarkCommand({
                client: h.client,
                operationId: memoryMarkOperationId(SESSION, input),
                repeats: true,
                actor: "user:test",
                args: input,
                ...(confirm === undefined ? {} : { confirm }),
            });
        const call = h.transport.call.bind(h.transport);
        h.transport.call = async (request) => {
            if ((request.body as { preview?: boolean }).preview) return call(request);
            throw new HostCallError("outcome_unknown", "deadline", "request_deadline");
        };
        const stale = args("mark_stale", "mem_labeled");
        // The mark changed nothing of what is visible, so the user was never asked.
        expect(await give(stale)).toMatchObject({
            kind: "refused",
            state: { kind: "unavailable", reason: "outcome_unknown" },
        });
        h.transport.call = call;

        // Another writer verified the memory: the mark would now take it out of the automatic surfaces.
        const rule = h.kernel.objects.get("mem_labeled");
        if (!rule) throw new Error("no rule");
        rule.labeled = false;
        // The first send can still land, so neither reply says that nothing was written.
        const earlier = "This line wrote nothing, but an earlier send of the mark had no answer";
        const asked = await give(stale);
        expect(asked).toMatchObject({ kind: "needs_confirmation", open: "sent" });
        expect(formatMemoryMarkOutcome(asked, stale)).toContain(`\n${earlier}`);
        const declined = await give(stale, async () => false);
        expect(declined).toMatchObject({ kind: "declined", open: "sent" });
        expect(formatMemoryMarkOutcome(declined, stale)).toContain(` was declined. ${earlier}`);
        expect(h.kernel.receipts.size).toBe(0);
        expect(rule.disposition).toBe("active");

        expect(await give(args("mark_stale", "mem_labeled", true))).toMatchObject({
            kind: "applied",
            replayed: false,
            visibilityChanged: true,
        });
        expect(h.kernel.receipts.size).toBe(1);
    });
});

describe("runMemoryMarkCommand while an earlier send of the mark has no verdict", () => {
    const stale = args("mark_stale", "mem_labeled");

    /** The command as a user gives it; `atCommit` runs between the preview and the commit, and its `true` cancels. */
    const give = (h: ReturnType<typeof harness>, atCommit: () => unknown = () => false) =>
        runMemoryMarkCommand({
            client: h.client,
            operationId: memoryMarkOperationId(SESSION, stale),
            repeats: true,
            actor: "user:test",
            args: stale,
            isCancelled: () => atCommit() === true,
        });

    /** The daemon records each commit, and its answer is lost or comes without the verdict. */
    function lose(h: ReturnType<typeof harness>, what: "answer" | "verdict"): () => void {
        const call = h.transport.call.bind(h.transport);
        h.transport.call = async (request) => {
            const reply = await call(request);
            if ((request.body as { preview?: boolean }).preview) return reply;
            if (what === "verdict") return { ...(reply as object), dispositions: [] };
            throw new HostCallError("outcome_unknown", "deadline", "request_deadline");
        };
        return () => {
            h.transport.call = call;
        };
    }

    /** Each commit gets no answer and is not recorded, unless `land` lets the last one through. */
    function hold(h: ReturnType<typeof harness>) {
        const call = h.transport.call.bind(h.transport);
        let land: () => Promise<unknown> = async () => undefined;
        h.transport.call = async (request) => {
            if ((request.body as { preview?: boolean }).preview) return call(request);
            land = () => call(request);
            throw new HostCallError("outcome_unknown", "deadline", "request_deadline");
        };
        const answersCome = () => {
            h.transport.call = call;
        };
        return { answersCome, land: () => land() };
    }

    // Rejects an answer that commits nothing: the first send would still land, behind the way back too, and reject the memory again.
    test.each([
        ["first send", "ahead of it"],
        ["first send", "while it is judged"],
        ["first send", "behind it"],
        ["repeat", "ahead of it"],
        ["repeat", "while it is judged"],
        ["repeat", "behind it"],
        ["repeat beside a recorded one", "while it is judged"],
        ["repeat beside a recorded one", "behind it"],
    ])("the line given again settles its %s, lost %s, also where another session has made the mark", async (send, lost) => {
        const h = harness();
        h.kernel.seedApproval("approval-1", PROJECT);
        const rule = h.kernel.objects.get("mem_labeled");
        if (rule) rule.approval_object_id = "approval-1";
        const one = `ses-one, ${send} lost ${lost}`;
        const give = (
            transport: FakeKernelTransport,
            session: string,
            event: MemoryMarkArgs["event"],
            readReach?: () => Promise<undefined>,
        ) => {
            const mark = args(event, "mem_labeled", true);
            return runMemoryMarkCommand({
                client: new KernelClient({
                    transport,
                    enabled: true,
                    sessionId: session,
                    projectRoot: PROJECT,
                }),
                operationId: memoryMarkOperationId(session, mark),
                repeats: true,
                actor: "user:test",
                args: mark,
                ...(readReach ? { readReach } : {}),
            });
        };
        // The first send reaches the daemon at `land` alone, and its loss is told at `lose`.
        const losing = new FakeKernelTransport(h.kernel);
        const call = losing.call.bind(losing);
        const sent = Promise.withResolvers<() => Promise<unknown>>();
        const told = Promise.withResolvers<void>();
        losing.call = async (request) => {
            if ((request.body as { preview?: boolean }).preview) return call(request);
            sent.resolve(() => call(request));
            await told.promise;
            throw new HostCallError("outcome_unknown", "deadline", "request_deadline");
        };
        const isRepeat = send !== "first send";
        if (isRepeat) {
            // A repeat has an identity of its own, since the line has a receipt from before the mark was taken back.
            await give(h.transport, one, "explicit_reject");
            await give(h.transport, one, "mark_stale");
        }
        if (send === "repeat beside a recorded one") {
            const answered = new FakeKernelTransport(h.kernel);
            const answer = answered.call.bind(answered);
            const recorded = Promise.withResolvers<void>();
            answered.call = async (request) => {
                const reply = await answer(request);
                if ((request.body as { preview?: boolean }).preview) return reply;
                recorded.resolve();
                await told.promise;
                return reply;
            };
            void give(answered, one, "explicit_reject");
            await recorded.promise;
            await give(h.transport, one, "mark_stale");
        }
        const before = h.kernel.receipts.size;
        const first = give(losing, one, "explicit_reject");
        const land = await sent.promise;
        const lose = async () => {
            told.resolve();
            const open = lost === "behind it" ? "recorded" : "sent";
            expect(await first).toMatchObject({ kind: "refused", open });
            return undefined;
        };
        if (lost === "ahead of it") await lose();
        const applied = (previous_disposition: string) => ({
            kind: "applied",
            replayed: false,
            result: { previous_disposition },
        });
        const meanwhile = lost === "while it is judged" ? lose : undefined;
        expect(await give(h.transport, "ses-two", "explicit_reject")).toMatchObject(
            applied(isRepeat ? "stale" : "active"),
        );
        expect(await give(h.transport, one, "explicit_reject", meanwhile)).toMatchObject(
            applied("rejected"),
        );
        expect(h.kernel.receipts.size).toBe(before + 2);
        expect(await give(h.transport, one, "mark_stale")).toMatchObject(applied("rejected"));
        await land();
        expect(rule?.disposition).toBe("stale");
        expect(h.kernel.receipts.size).toBe(before + 3);
        expect(await give(h.transport, one, "explicit_reject")).toMatchObject(applied("stale"));
        expect(rule?.disposition).toBe("rejected");
        if (lost !== "behind it") return;
        // The loss is told behind the verdict, so the line is a new wish again.
        await lose();
        await give(h.transport, one, "mark_stale");
        expect(await give(h.transport, one, "explicit_reject")).toMatchObject(applied("stale"));
    });

    for (const step of ["preview", "commit"] as const) {
        test(`a refused ${step} says that the earlier send can have been applied`, async () => {
            const h = harness();
            const answersCome = lose(h, "answer");
            await give(h);
            answersCome();
            const refuse = () => {
                h.kernel.nextCommitState = { kind: "unavailable", reason: "store_unavailable" };
            };
            if (step === "preview") refuse();
            const refused = await give(h, step === "commit" ? refuse : undefined);
            expect(refused).toEqual({
                kind: "refused",
                step,
                state: { kind: "unavailable", reason: "store_unavailable" },
                open: "sent",
            });
            const reply = formatMemoryMarkOutcome(refused, stale);
            expect(reply).toStartWith("## Eidnara Memory: Outcome Unknown\n");
            expect(reply).toContain("store_unavailable");
            expect(commandsIn(reply)).toEqual(["mark_stale mem_labeled"]);

            expect(await give(h)).toMatchObject({ kind: "applied", replayed: true });
            expect(h.kernel.receipts.size).toBe(1);
        });
    }

    test("a line refused while the first send can still land says that it can have been applied", async () => {
        const h = harness();
        const { answersCome, land } = hold(h);
        expect(await give(h)).toMatchObject({ kind: "refused", open: "sent" });
        answersCome();

        // The preview finds no receipt, since the daemon still works on the first send.
        const call = h.transport.call;
        h.transport.call = async (request) => ({
            ...((await call(request)) as object),
            previews: [],
        });
        const unanswered = await give(h);
        expect(unanswered).toMatchObject({ kind: "refused", step: "preview", open: "sent" });
        expect(commandsIn(formatMemoryMarkOutcome(unanswered, stale))).toEqual([
            "mark_stale mem_labeled",
        ]);
        h.transport.call = call;
        const state = { kind: "unavailable", reason: "store_unavailable" } as const;
        const refused = await give(h, () => {
            h.kernel.nextCommitState = state;
        });
        expect(refused).toEqual({ kind: "refused", step: "commit", state, open: "sent" });
        expect(h.kernel.receipts.size).toBe(0);

        await land();
        expect(await give(h)).toMatchObject({ kind: "applied", replayed: true });
        expect(h.kernel.receipts.size).toBe(1);
    });

    for (const [waits, withDialog] of [
        ["while the memory is read", false],
        ["while the dialog is open", true],
    ] as const) {
        test(`an answer says that the same line was sent and lost ${waits}`, async () => {
            const h = harness();
            const line = args("mark_stale", "mem_verified");
            const give = (input: MemoryMarkArgs, during: () => Promise<unknown>) =>
                runMemoryMarkCommand({
                    client: h.client,
                    operationId: memoryMarkOperationId(`${SESSION}-${waits}`, input),
                    repeats: true,
                    actor: "user:test",
                    args: input,
                    ...(withDialog
                        ? { confirm: async () => (await during()) === "accepted" }
                        : { readListed: async () => void (await during()) }),
                });
            const answersCome = lose(h, "answer");
            const other = async () => {
                expect(
                    await give({ ...line, confirmed: true }, UNEXPECTED_CONFIRMATION),
                ).toMatchObject({ kind: "refused", open: "sent" });
            };
            const outcome = await give(line, other);
            expect(outcome).toMatchObject({
                kind: withDialog ? "declined" : "needs_confirmation",
                open: "sent",
            });
            expect(formatMemoryMarkOutcome(outcome, line)).toContain(
                "This line wrote nothing, but an earlier send of the mark had no answer",
            );
            answersCome();
            const settled = await give({ ...line, confirmed: true }, UNEXPECTED_CONFIRMATION);
            expect(settled).toMatchObject({ kind: "applied", replayed: true });
            expect(settled).not.toHaveProperty("open");
            expect(h.kernel.receipts.size).toBe(1);
        });
    }

    test("an answer says that the same line is under way while its commit has no answer yet", async () => {
        const h = harness();
        const line = args("mark_stale", "mem_verified");
        const give = (input: MemoryMarkArgs, readListed?: () => Promise<undefined>) =>
            runMemoryMarkCommand({
                client: h.client,
                operationId: memoryMarkOperationId(`${SESSION}-under-way`, input),
                repeats: true,
                actor: "user:test",
                args: input,
                readListed,
            });
        const call = h.transport.call.bind(h.transport);
        const sent = Promise.withResolvers<void>();
        const answers = Promise.withResolvers<void>();
        h.transport.call = async (request) => {
            if ((request.body as { preview?: boolean }).preview) return call(request);
            sent.resolve();
            await answers.promise;
            return call(request);
        };
        let other: ReturnType<typeof give> | undefined;
        // The first line is judged, and then the same one is confirmed elsewhere in the session and sent.
        const asked = await give(line, async () => {
            other = give({ ...line, confirmed: true });
            await sent.promise;
            return undefined;
        });
        expect(asked).toMatchObject({ kind: "needs_confirmation", open: "sent" });
        answers.resolve();
        expect(await other).toMatchObject({ kind: "applied", replayed: false });
        // With its verdict the send is under way no more.
        h.transport.call = call;
        expect(await give(line)).toMatchObject({ kind: "unchanged" });

        // A commit that is refused for certain leaves nothing open either.
        const reject = args("explicit_reject", "mem_verified", true);
        h.transport.call = async (request) => {
            if (!(request.body as { preview?: boolean }).preview)
                h.kernel.nextCommitState = { kind: "invalid", reason: "admission_policy" };
            return call(request);
        };
        const refused = await give(reject);
        expect(refused).toMatchObject({ kind: "refused", step: "commit" });
        expect(refused).not.toHaveProperty("open");
        h.transport.call = call;
        expect(await give({ ...reject, confirmed: false })).not.toHaveProperty("open");
    });

    function sends(session: string) {
        const h = harness();
        const give = (input: MemoryMarkArgs) =>
            runMemoryMarkCommand({
                client: h.client,
                operationId: memoryMarkOperationId(`${SESSION}-${session}`, input),
                repeats: true,
                actor: "user:test",
                args: input,
            });
        const call = h.transport.call.bind(h.transport);
        /** Each commit that is sent waits for its own answer, which the daemon gives ahead of the wait once `recorded` is set. */
        let waits = Promise.withResolvers<() => void>();
        const daemon = { recorded: false };
        h.transport.call = async (request) => {
            if ((request.body as { preview?: boolean }).preview) return call(request);
            const early = daemon.recorded ? await call(request) : undefined;
            await new Promise<void>((answer) => waits.resolve(answer));
            return early ?? call(request);
        };
        /** Sends the confirmed line, and comes back once its commit waits, with what lets its answer come. The outcome stands in an object, since one returned bare would be awaited here. */
        const send = async (input: MemoryMarkArgs) => {
            waits = Promise.withResolvers<() => void>();
            const outcome = give({ ...input, confirmed: true });
            const answer = await Promise.race([waits.promise, outcome.then(() => undefined)]);
            if (answer === undefined) throw new Error("the line sent no commit");
            return { outcome, answer };
        };
        return { h, give, send, daemon };
    }

    test("an answer ends the send that it answers, whichever of two lines was sent first", async () => {
        const lines = [
            args("mark_stale", "mem_verified"),
            args("quarantine", "mem_labeled"),
        ] as const;
        // An answer that struck the newest entry would fail where the first line is answered, and one that struck the oldest where the second is.
        for (const [answered, waiting] of [
            [0, 1],
            [1, 0],
        ] as const) {
            const { h, give, send } = sends(`own-answer-${answered}`);
            const sent = [await send(lines[0]), await send(lines[1])] as const;
            // A refusal leaves the memory as it was, so the line asks again, and says then whether a send of it is open.
            h.kernel.nextCommitState = { kind: "invalid", reason: "admission_policy" };
            sent[answered].answer();
            expect(await sent[answered].outcome).toMatchObject({ kind: "refused" });
            const again = await give(lines[answered]);
            expect(again).toMatchObject({ kind: "needs_confirmation" });
            expect(again).not.toHaveProperty("open");
            expect(await give(lines[waiting])).toMatchObject({
                kind: "needs_confirmation",
                open: "sent",
            });
            sent[waiting].answer();
            expect(await sent[waiting].outcome).toMatchObject({ kind: "applied" });
        }
    });

    test("a send is under way until its own answer comes, and a mark that is done is open no more", async () => {
        const { h, give, send, daemon } = sends("two-sends");
        const line = args("mark_stale", "mem_verified");
        const first = await send(line);
        const second = await send(line);
        const third = await send(line);
        const other = await send(args("quarantine", "mem_labeled"));

        // The answer to another mark of the session ends no send of this line.
        other.answer();
        expect(await other.outcome).toMatchObject({ kind: "applied", replayed: false });
        expect(await give(line)).toMatchObject({ kind: "needs_confirmation", open: "sent" });

        // A send of the line that is refused for certain ends itself alone: two more wait.
        h.kernel.nextCommitState = { kind: "invalid", reason: "admission_policy" };
        first.answer();
        expect(await first.outcome).toMatchObject({ kind: "refused", step: "commit" });
        expect(await give(line)).toMatchObject({ kind: "needs_confirmation", open: "sent" });

        // The second send has its verdict while the third has none yet.
        second.answer();
        const applied = await second.outcome;
        expect(applied).toMatchObject({ kind: "applied", replayed: false });
        expect(applied).not.toHaveProperty("open");
        third.answer();
        const replayed = await third.outcome;
        expect(replayed).toMatchObject({ kind: "applied", replayed: true });
        expect(replayed).not.toHaveProperty("open");
        expect(h.kernel.receipts.size).toBe(2);

        // The daemon has recorded a mark whose answer is on its way, so the same line changes nothing and is not open.
        daemon.recorded = true;
        const reject = args("explicit_reject", "mem_verified");
        const late = await send(reject);
        const unchanged = await give(reject);
        expect(unchanged).toMatchObject({ kind: "unchanged" });
        expect(unchanged).not.toHaveProperty("open");
        late.answer();
        expect(await late.outcome).toMatchObject({ kind: "applied", replayed: false });
    });

    test("a refusal that is certain keeps the lost send of the same line open", async () => {
        const h = harness();
        const line = args("mark_stale", "mem_verified");
        const give = (input: MemoryMarkArgs, confirm?: () => Promise<boolean>) =>
            runMemoryMarkCommand({
                client: h.client,
                operationId: memoryMarkOperationId(`${SESSION}-lost-beside`, input),
                repeats: true,
                actor: "user:test",
                args: input,
                confirm,
            });
        // The first line is judged. While its dialog is open, the same one is sent and lost, and then its own commit is refused.
        const refused = await give(line, async () => {
            const answersCome = lose(h, "answer");
            expect(await give({ ...line, confirmed: true })).toMatchObject({ open: "sent" });
            answersCome();
            h.kernel.nextCommitState = { kind: "invalid", reason: "admission_policy" };
            return true;
        });
        expect(refused).toMatchObject({ kind: "refused", step: "commit", open: "sent" });
        expect(await give({ ...line, confirmed: true })).toMatchObject({
            kind: "applied",
            replayed: true,
        });
        expect(h.kernel.receipts.size).toBe(1);
    });

    test("the same line in another project of the session says nothing of the first", async () => {
        const h = harness();
        const { answersCome, land } = hold(h);
        expect(await give(h)).toMatchObject({ kind: "refused", open: "sent" });
        answersCome();

        const client = new KernelClient({
            transport: h.transport,
            enabled: true,
            sessionId: SESSION,
            projectRoot: `${PROJECT}-elsewhere`,
        });
        const elsewhere = await give({ ...h, client });
        expect(elsewhere).toEqual({
            kind: "refused",
            step: "preview",
            state: { kind: "invalid", reason: "not_found" },
        });
        expect(formatMemoryMarkOutcome(elsewhere, stale)).toStartWith(
            "## Eidnara Memory: Preview Refused\n",
        );

        await land();
        expect(await give(h)).toMatchObject({ kind: "applied", replayed: true });
    });

    // Rejects an entry that stays for a send that never left, and is then told as one that may have been applied.
    test("a commit that the client throws out of leaves no send open", async () => {
        const h = harness();
        const give = (input: MemoryMarkArgs) =>
            runMemoryMarkCommand({
                client: h.client,
                operationId: memoryMarkOperationId("ses-thrown", input),
                repeats: true,
                actor: "user:test",
                args: input,
            });
        const commit = h.client.commit;
        h.client.commit = () => Promise.reject(new Error("no connection file"));
        await expect(give(args("mark_stale", "mem_verified", true))).rejects.toThrow();
        h.client.commit = commit;
        const asked = await give(args("mark_stale", "mem_verified"));
        expect(asked.kind).toBe("needs_confirmation");
        expect(asked).not.toHaveProperty("open");
    });

    // Rejects a commit under the identity of a later send, which would be a new write in place of the verdict that the line came for.
    test.each([
        false,
        true,
    ])("a line that found the receipt of its lost send brings that verdict, also where a new send began meanwhile, and its own loss hides no newer one: %s", async (isLostToo) => {
        const h = harness();
        h.kernel.seedApproval("approval-1", PROJECT);
        const rule = h.kernel.objects.get("mem_labeled");
        if (rule) rule.approval_object_id = "approval-1";
        const give = (event: MemoryMarkArgs["event"], readReach?: () => Promise<undefined>) => {
            const mark = args(event, "mem_labeled", true);
            return runMemoryMarkCommand({
                client: h.client,
                operationId: memoryMarkOperationId(`ses-recorded ${isLostToo}`, mark),
                repeats: true,
                actor: "user:test",
                args: mark,
                ...(readReach ? { readReach } : {}),
            });
        };
        let land = async (): Promise<unknown> => undefined;
        let back = lose(h, "answer");
        expect(await give("explicit_reject")).toMatchObject({ open: "sent" });
        back();
        const first = {
            kind: "applied",
            replayed: true,
            result: { previous_disposition: "active" },
        };
        const outcome = await give("explicit_reject", async () => {
            expect(await give("explicit_reject")).toMatchObject(first);
            await give("mark_stale");
            const held = hold(h);
            expect(await give("explicit_reject")).toMatchObject({ open: "sent" });
            held.answersCome();
            land = held.land;
            if (isLostToo) back = lose(h, "answer");
            return undefined;
        });
        expect(outcome).toMatchObject(isLostToo ? { kind: "refused", open: "sent" } : first);
        expect(rule?.disposition).toBe("stale");
        expect(h.kernel.receipts.size).toBe(2);
        // The held send is settled by the next line, so it lands behind the way back as a replay.
        back();
        expect(await give("explicit_reject")).toMatchObject({ kind: "applied", replayed: false });
        await give("mark_stale");
        await land();
        expect(rule?.disposition).toBe("stale");
    });

    // Rejects an identity of its own for each of two repeats at once, whose second would land as a commit beside the first.
    test("two repeats given at once are one commit, and the second is told that the mark was recorded before", async () => {
        const h = harness();
        h.kernel.seedApproval("approval-1", PROJECT);
        const rule = h.kernel.objects.get("mem_labeled");
        if (rule) rule.approval_object_id = "approval-1";
        // With the line recorded once, a repeat is sent under an identity of its own.
        await give(h);
        await run(h, args("explicit_reject", "mem_labeled", true));
        expect(h.kernel.receipts.size).toBe(2);
        const result = { previous_disposition: "rejected", disposition: "stale" };
        expect(await Promise.all([give(h), give(h)])).toMatchObject([
            { kind: "applied", replayed: false, result },
            { kind: "applied", replayed: true, result },
        ]);
        expect(h.kernel.receipts.size).toBe(3);
    });

    test("a retry cancelled ahead of its commit says that the earlier send can have been applied", async () => {
        const h = harness();
        const answersCome = lose(h, "answer");
        await give(h);
        answersCome();
        const before = h.transport.calls.length;
        const cancelled = await give(h, () => true);
        // The preview found the receipt, and a further send can still bring its verdict.
        expect(cancelled).toEqual({
            kind: "refused",
            step: "commit",
            state: { kind: "cancelled" },
            open: "sent",
        });
        expect(formatMemoryMarkOutcome(cancelled, stale)).toStartWith(
            "## Eidnara Memory: Outcome Unknown\n",
        );
        expect(h.transport.calls.length - before).toBe(1);
        expect(await give(h)).toMatchObject({ kind: "applied", replayed: true });
    });

    test("a refusal that every repeat gets names the list, and no line to give again", async () => {
        const h = harness();
        const { answersCome, land } = hold(h);
        await give(h);
        answersCome();
        const rule = h.kernel.objects.get("mem_labeled");
        if (!rule) throw new Error("no rule");
        rule.invalidated_commit_seq = h.kernel.tip;
        for (let repeat = 0; repeat < 2; repeat += 1) {
            const refused = await give(h);
            expect(refused).toEqual({
                kind: "refused",
                step: "preview",
                state: { kind: "invalid", reason: "not_found" },
                open: "sent",
            });
            const reply = formatMemoryMarkOutcome(refused, stale);
            expect(reply).toStartWith("## Eidnara Memory: Outcome Unknown\n");
            expect(reply).toContain(
                "may have been applied. This line was refused, and a repeat cannot tell. The named object does not exist",
            );
            expect(commandsIn(reply)).toEqual(["list mem_labeled"]);
        }

        // The send is remembered all the same, so the line settles it once the memory is there again.
        rule.invalidated_commit_seq = null;
        await land();
        expect(await give(h)).toMatchObject({ kind: "applied", replayed: true });
    });

    test("a line refused with memory off says that a mark needs memory on, also behind an earlier send", () => {
        const refused = { kind: "refused", step: "preview", state: { kind: "disabled" } } as const;
        expect(formatMemoryMarkOutcome({ ...refused, open: "sent" }, stale)).toMatch(
            /Memory is disabled by configuration .+ A mark needs memory on\. To see how the memory stands/,
        );
    });

    test("the line is offered again only where another answer than this refusal can come", () => {
        const offered = (key: StateKey) =>
            commandsIn(
                formatMemoryMarkOutcome(
                    {
                        kind: "refused",
                        step: "preview",
                        state: memoryStateForKey(key),
                        open: "sent",
                    },
                    stale,
                ),
            );
        for (const key of [
            "unavailable:store_starting",
            "unavailable:store_unavailable",
            "unavailable:daemon_absent",
            "unavailable:daemon_silent",
            "unavailable:deadline_passed",
            "unavailable:lane_full",
            "unavailable:outcome_unknown",
            "invalid:internal",
            "cancelled",
        ] as const)
            expect([key, offered(key)]).toEqual([key, ["mark_stale mem_labeled"]]);
        for (const key of [
            "unavailable:store_unsupported",
            "unavailable:daemon_unconfirmed",
            "invalid:not_found",
            "invalid:admission_policy",
            "disabled",
        ] as const)
            expect([key, offered(key)]).toEqual([key, ["list mem_labeled"]]);
    });

    test("a receipt without a verdict asks for one repeat, and then for a look at the list", async () => {
        const h = harness();
        const answersCome = lose(h, "verdict");
        expect(await give(h)).toMatchObject({ kind: "refused", open: "sent" });
        const recorded = await give(h);
        expect(recorded).toMatchObject({ kind: "refused", open: "recorded" });
        const reply = formatMemoryMarkOutcome(recorded, stale);
        expect(reply).toStartWith("## Eidnara Memory: Outcome Unknown\n");
        expect(commandsIn(reply)).toEqual(["list mem_labeled"]);
        expect(h.kernel.receipts.size).toBe(1);
        answersCome();

        // The next line is a wish of its own, judged against the memory as it stands.
        expect(await give(h)).toMatchObject({ kind: "unchanged" });
        expect(h.kernel.receipts.size).toBe(1);
    });
});

test("a_stale_mark_says_what_the_rule_now_is_and_how_it_comes_back", async () => {
    const h = harness();
    const stale = args("mark_stale", "mem_verified", true);
    const became = [
        "",
        "mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read.",
        "Disposition active -> stale, by mark_stale on mem_verified",
        "To have it back, state the rule again. A rule stored again has a new id.",
    ];
    const applied = await run(h, stale);
    expect(formatMemoryMarkOutcome(applied, stale).split("\n")).toEqual([
        "## Eidnara Memory: Applied",
        ...became,
        "Receipt #3.",
    ]);
    expect(formatMemoryMarkOutcome(await run(h, stale), stale).split("\n")).toEqual([
        "## Eidnara Memory: Recorded Before",
        ...became,
        "Receipt #3. It was recorded before this answer, so the memory may have changed since.",
    ]);
    const again = await runMemoryMarkCommand({
        client: h.client,
        operationId: memoryMarkOperationId(SESSION, stale),
        repeats: true,
        actor: "user:test",
        args: stale,
    });
    expect(formatMemoryMarkOutcome(again, stale).split("\n")).toEqual([
        "## Eidnara Memory: Unchanged",
        "",
        "mem_verified is stale already, so mark_stale changes nothing. Nothing was written.",
        "To have it back, state the rule again. A rule stored again has a new id.",
    ]);
    expect(h.kernel.receipts.size).toBe(1);
});

// Rejects an answer that names no way back, one by a command, and a verdict on it that is asked of the daemon.
test("an applied contradiction says that stating the rule again brings it back", async () => {
    const back = [
        "The memory's text stays in the store and is hidden from every read while the memory is contradicted.",
        "To have it back, state the rule again. A rule stored again has a new id.",
        "Another copy of the same words that you took out can still hold them back.",
    ];
    const h = harness();
    const mark = args("contradict", "mem_verified", true);
    const applied = await run(h, mark);
    const reply = formatMemoryMarkOutcome(applied, mark);
    expect(reply.split("\n").slice(3)).toEqual([
        "Disposition active -> contradicted, by contradict on mem_verified",
        ...back,
        "Receipt #3.",
    ]);
    const previews = h.transport.calls.map(({ body }) => (body as { preview?: true }).preview);
    expect(previews).toEqual([true, undefined]);
    // A session that names a person has the same way back, for her own name alone.
    if (applied.kind !== "applied") throw new Error(applied.kind);
    expect(formatMemoryMarkOutcome({ ...applied, reach: ALICE_REACH }, mark)).toBe(
        `${reply}\n${ALICE_REACH}\n${ALICE_BACK}`,
    );
    const again = await runMemoryMarkCommand({
        client: h.client,
        operationId: memoryMarkOperationId(SESSION, mark),
        repeats: true,
        actor: "user:test",
        args: mark,
    });
    expect(formatMemoryMarkOutcome(again, mark).split("\n").slice(3)).toEqual(back);
    expect(h.kernel.receipts.size).toBe(1);
});

import { ALICE, ALICE_BACK, ALICE_REACH } from "../testing/named-person";

test("an applied mark says under its reach that it holds back no rule that a person states again, where it took the rule out", async () => {
    for (const [event, back] of [
        [
            "mark_stale",
            ["To have it back, state the rule again. A rule stored again has a new id."],
        ],
        ["explicit_reject", wayBackLines("rejected").split("\n")],
        ["quarantine", wayBackLines("quarantined").split("\n")],
        ["mark_disputed", []],
    ] as const) {
        const mark = args(event, "mem_labeled", true);
        // The harness's memory has no approval, so the daemon would deny the way back of a hidden one.
        const { noWayBack, ...open } = await run(harness(), mark);
        expect(noWayBack, event).toBe(back.length > 1 ? true : undefined);
        const plain = formatMemoryMarkOutcome(open, mark);
        expect(plain.split("\n").slice(4), event).toEqual([...back, "Receipt #3."]);
        // The usage's line says of a rejecting mark that it keeps the same words out, which is not so of hers.
        const keptOut =
            ", and the same words of a rule that was approved for the block are normally kept out when you state them again";
        expect(plain.includes(keptOut), event).toBe(back.length > 1);
        const reached = (outcome: typeof open & { noWayBack?: true }) =>
            formatMemoryMarkOutcome({ ...outcome, reach: ALICE_REACH }, mark);
        const lines = [plain.replace(keptOut, ""), ALICE_REACH];
        expect(reached(open)).toBe([...lines, ...(back.length ? [ALICE_BACK] : [])].join("\n"));
        if (!noWayBack) continue;
        const closed = { ...open, noWayBack };
        const plainly = formatMemoryMarkOutcome(closed, mark).replace(keptOut, "");
        expect(reached(closed)).toBe(`${plainly}\n${ALICE_REACH}\n${ALICE_BACK}`);
    }
});

test("a mark is not sent under another name than the one that its question was asked under", async () => {
    const mark = args("mark_stale", "mem_verified");
    const bob = { ...ALICE, name: "bob" };
    // A name that comes to a session of none is another name too, and no name stays the same.
    for (const [asked, later] of [
        [ALICE, undefined],
        [ALICE, bob],
        [ALICE, ALICE],
        [undefined, ALICE],
        [undefined, undefined],
    ] as const) {
        const h = harness();
        h.transport.person = asked;
        const outcome = await runMemoryMarkCommand({
            client: h.client,
            operationId: memoryMarkOperationId(SESSION, mark),
            actor: "user:test",
            args: mark,
            confirm: async () => {
                h.transport.person = later;
                return true;
            },
        });
        const isSame = later === asked;
        expect(outcome.kind).toBe(isSame ? "applied" : "refused");
        expect(h.kernel.receipts.size).toBe(isSame ? 1 : 0);
    }
});

test("a mark is neither asked about nor answered where a read behind its preview opened the route under another name", async () => {
    const mark = args("mark_stale", "mem_labeled");
    for (const moves of ["reach", "reach and back", "listed", "none"] as const) {
        for (const hasDialog of [true, false]) {
            const h = harness();
            h.transport.person = ALICE;
            const read = (what: "reach" | "listed", text: string) => async () => {
                if (moves.startsWith(what)) h.transport.person = { ...ALICE, name: "bob" };
                else if (moves === "reach and back") h.transport.person = ALICE;
                return text;
            };
            const questions: string[] = [];
            const confirm = async (_: DispositionPreview, question: string) => {
                questions.push(question);
                return false;
            };
            const outcome = await runMemoryMarkCommand({
                client: h.client,
                operationId: memoryMarkOperationId(SESSION, mark),
                actor: "user:test",
                args: mark,
                readReach: read("reach", ALICE_REACH),
                readListed: read("listed", "- mem_labeled"),
                ...(hasDialog ? { confirm } : {}),
            });
            expect(h.kernel.receipts.size).toBe(0);
            if (moves === "none") {
                expect(outcome.kind).toBe(hasDialog ? "declined" : "needs_confirmation");
                expect(questions).toHaveLength(hasDialog ? 1 : 0);
                continue;
            }
            expect(outcome).toEqual({
                kind: "refused",
                step: "preview",
                state: { kind: "unavailable", reason: "snapshot_diverged" },
            });
            expect(questions).toEqual([]);
        }
    }
    // The preview of the way back opens the route under the first name again.
    const h = harness();
    h.transport.person = ALICE;
    const call = h.transport.call.bind(h.transport);
    h.transport.call = async (request) => {
        h.transport.person = ALICE;
        return call(request);
    };
    const reject = args("explicit_reject", "mem_labeled");
    const mixed = await runMemoryMarkCommand({
        client: h.client,
        operationId: memoryMarkOperationId(SESSION, reject),
        actor: "user:test",
        args: reject,
        readReach: async () => {
            h.transport.person = { ...ALICE, name: "bob" };
            return ALICE_REACH;
        },
    });
    expect(mixed).toMatchObject({ kind: "refused", state: { reason: "snapshot_diverged" } });
    // Alice's own note has the mark already, and the read that says whom it reaches finds no row for bob.
    for (const isMoved of [true, false]) {
        const h = harness();
        h.transport.person = ALICE;
        const rule = h.kernel.objects.get("mem_labeled");
        if (rule) rule.disposition = "stale";
        const outcome = await runMemoryMarkCommand({
            client: h.client,
            operationId: memoryMarkOperationId("ses-moved", mark),
            repeats: true,
            actor: "user:test",
            args: mark,
            readReach: async () => {
                if (isMoved) h.transport.person = { ...ALICE, name: "bob" };
                return undefined;
            },
        });
        expect(outcome.kind).toBe(isMoved ? "refused" : "unchanged");
        expect(h.kernel.receipts.size).toBe(0);
    }
});

test("the answer to any applied mark says what that mark did, in the usage's own line", async () => {
    for (const event of ["mark_disputed", "explicit_reject", "contradict", "quarantine"] as const) {
        const mark = args(event, "mem_labeled", true);
        const reply = formatMemoryMarkOutcome(await run(harness(), mark), mark);
        const [title, , meaning = ""] = reply.split("\n");
        expect(title).toBe("## Eidnara Memory: Applied");
        expect(meaning).toStartWith(`${event}: `);
        expect(MEMORY_MARK_USAGE.split("\n")).toContain(meaning);
        // The way back by stating the rule again is a stale rule's and a contradicted rule's: a rejected and a quarantined
        // one stay out when stated again, and a disputed one was never taken out.
        expect(reply.includes("To have it back"), event).toBe(event === "contradict");
    }
});

test("the answer to a mark that brought a memory back to the list says that, and not what the mark takes from a listed one", () => {
    const first = (event: Parameters<typeof args>[0], before: string, disposition: string) => {
        const result = {
            object_id: "mem_verified",
            event,
            outcome: "allow",
            previous_disposition: before,
            disposition,
            denied: false,
        };
        const applied = { kind: "applied", result, commitSeq: 7, replayed: false } as const;
        return formatMemoryMarkOutcome(applied, args(event, "mem_verified", true)).split("\n")[2];
    };
    const back =
        "no list showed this memory, and the mark brings it back to the list, but not into the block.";
    for (const before of ["rejected", "contradicted", "quarantined"]) {
        expect(first("mark_stale", before, "stale")).toBe(
            `mark_stale: ${back} The plugin's own scan can find it again, and ranked search cannot.`,
        );
        expect(first("mark_disputed", before, "disputed")).toBe(
            `mark_disputed: ${back} Every search can find it again.`,
        );
    }
    // A mark on a listed memory, and one that brings none back to a list, keep the usage's line.
    const usage = MEMORY_MARK_USAGE.split("\n");
    for (const [event, before, disposition] of [
        ["mark_stale", "active", "stale"],
        ["mark_stale", "disputed", "stale"],
        ["mark_disputed", "stale", "disputed"],
        ["explicit_reject", "quarantined", "rejected"],
    ] as const) {
        const line = first(event, before, disposition);
        expect(line).toStartWith(`${event}: `);
        expect(usage).toContain(line);
    }
});

test("a preview that a silent start refused says that a daemon holds the data root", async () => {
    const h = harness();
    h.transport.failWith = Object.assign(new Error("refused"), {
        code: "startup_timeout",
        state: "running",
    });
    const refused = await run(h, args("mark_stale", "mem_labeled"));
    expect(formatMemoryMarkOutcome(refused, args("mark_stale", "mem_labeled"))).toBe(
        "## Eidnara Memory: Preview Refused\n\nMemory is unavailable because a daemon holds this data root and gives no answer; nothing was written. `eidnara daemon status` says more. (unavailable:daemon_silent)",
    );
    expect(h.transport.methods()).toEqual(["kernel.commit"]);
});
