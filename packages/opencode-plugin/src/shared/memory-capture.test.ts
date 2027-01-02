import { afterEach, beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { loadedOffSources, type MemoryOptOutTier } from "../config/project-security";
import { shownFilePath } from "../config/schema/eidnara";
import { CAPTURE_IS_OFF } from "../testing/capture-off-files";
import { CAPTURE_QUEUE, severalRest } from "../testing/capture-queue-block";
import { getEidnaraStorageDir } from "./data-path";
import { _resetHarnessForTesting, setHarness } from "./harness";
import {
    CAPTURE_MAX_AGE_MS,
    type CaptureMessage,
    captureCameOnNotice,
    captureFragments,
    captureStatusText,
    createMemoryCaptureCheckpoint,
    givenUpIn,
    givenUpNotice,
    givenUpToast,
    MEMORY_EXTRACTION_WAITS_NOTICE,
    MEMORY_EXTRACTION_WAITS_STATUS,
    markOpenCodeCommandParts,
    markOpenCodeUntypedParts,
    memoryAutoCaptureEnabled,
    memoryExtractionNotice,
    memoryExtractionStatus,
    memoryOffNotice,
    memoryStatusText,
    NativeCaptureError,
    noticeFailedExtraction,
    noticeUnreadText,
    openCodeCaptureMessages,
    openCodeLastFinalMessageId,
    openCodeMessagesSince,
    openCodeQuestionAnswers,
    piCaptureMessages,
    piUserOffer,
    projectCaptureOffText,
    refusesForeignSession,
    SETTINGS_REFUSED_NOTICE,
    SETTINGS_REFUSED_STATUS,
    tellingOfTheSwitch,
} from "./memory-capture";
import { FAILURE_CAUSES } from "./summarizer-failure";
import { noteName, noteTyped } from "./typed-roots";

const message: CaptureMessage = {
    id: "native-1",
    role: "user",
    text: "Use port 4321. Fix the test.",
};
const scope = { sessionId: "session", projectRoot: "/project", model: "provider/model" };

describe("memory auto-capture gate", () => {
    it("is on unless memory, auto_promote, or auto_capture is explicitly false", () => {
        expect(memoryAutoCaptureEnabled({})).toBe(true);
        expect(memoryAutoCaptureEnabled({ memory: {} })).toBe(true);
        expect(memoryAutoCaptureEnabled({ memory: { auto_capture: true } })).toBe(true);
        expect(memoryAutoCaptureEnabled({ memory: { enabled: false } })).toBe(false);
        expect(memoryAutoCaptureEnabled({ memory: { auto_promote: false } })).toBe(false);
        expect(memoryAutoCaptureEnabled({ memory: { auto_capture: false } })).toBe(false);
    });
});

describe("a configuration file that the daemon cannot read", () => {
    const unread = { state: "disabled", unread: true };
    const request = {
        sessionId: "session",
        projectRoot: "/project",
        method: "memory.capture",
        body: {},
    } as const;
    /** How many notices were shown behind each of `answers`, what they said, and which of the tries was a first one.
     * `tries` says what comes of the first of them. */
    async function told(
        answers: unknown[],
        config: Parameters<typeof tellingOfTheSwitch>[1] = {},
        tries: (() => boolean | Promise<boolean>)[] = [],
    ) {
        const shown: string[] = [];
        const firsts: boolean[] = [];
        const queue = [...answers];
        const client = tellingOfTheSwitch(
            { call: async () => queue.shift() },
            config,
            async (notice, isFirst) => {
                firsts.push(isFirst);
                const isShown = (await tries.shift()?.()) ?? true;
                if (isShown) shown.push(notice());
                return isShown;
            },
        );
        const counts: number[] = [];
        for (const answer of answers) {
            expect(await client.call(request)).toBe(answer);
            await Bun.sleep(0);
            counts.push(shown.length);
        }
        return { counts, shown, firsts };
    }

    it("is told once, and once more where the file was read in between", async () => {
        const { counts, shown } = await told([
            { state: "disabled" },
            unread,
            unread,
            { state: "pending" },
            unread,
            { state: "accepted" },
            unread,
            { state: "disabled" },
            unread,
        ]);
        // The last `disabled` does not say that the file was read.
        expect(counts).toEqual([0, 1, 1, 1, 1, 1, 2, 2, 2]);
        expect(shown[0]).toContain("`eidnara doctor` says");
    });

    it("names the key that nobody knows, by the file as it stands", async () => {
        const was = process.env.XDG_CONFIG_HOME;
        const home = mkdtempSync(join(tmpdir(), "eidnara-unknown-key-"));
        process.env.XDG_CONFIG_HOME = home;
        mkdirSync(join(home, "eidnara"));
        const file = join(home, "eidnara", "eidnara.jsonc");
        const ends =
            "Until then Eidnara takes nothing of what you say into memory and makes no new summary. " +
            "What you say until then is not read later either.";
        const dot = 'A name with a dot is no key: write "block": { "key": … } for "block.key".';
        try {
            for (const [text, named, hasDot] of [
                ['{ "history_summarizer": { "modle": "a/b" } }', "history_summarizer.modle", false],
                ['{ "history_summarizer.disable": true }', "history_summarizer.disable", true],
                ['{ "transform_mode": "rust", "autoCapture": false }', "autoCapture", false],
            ] as const) {
                writeFileSync(file, text);
                const { shown } = await told([unread]);
                expect(shown[0]).toStartWith(
                    `Unknown Eidnara configuration key "${named}" in ${shownFilePath(file)}.`,
                );
                expect(shown[0]).toEndWith(ends);
                expect([named, shown[0]?.includes(dot)]).toEqual([named, hasDot]);
            }
            // One that waits is made when its turn has come, by the file as it is then.
            writeFileSync(file, '{ "first": 1 }');
            const waiting = Promise.withResolvers<() => string>();
            const client = tellingOfTheSwitch({ call: async () => unread }, {}, (notice) => {
                waiting.resolve(notice);
                return new Promise(() => undefined);
            });
            await client.call(request);
            writeFileSync(file, '{ "second": 1 }');
            expect((await waiting.promise)()).toContain('configuration key "second"');
            for (const text of ["{", "{}"]) {
                writeFileSync(file, text);
                const { shown } = await told([unread]);
                expect(shown[0]).toStartWith("Eidnara cannot read your configuration file");
            }
            // A daemon that the settings name reads a file of its own.
            writeFileSync(file, '{ "autoCapture": false }');
            const elsewhere = { host: { connection_file: "/run/other.json" } };
            expect((await told([unread], elsewhere)).shown[0]).not.toContain("autoCapture");
        } finally {
            if (was === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = was;
            rmSync(home, { recursive: true, force: true });
        }
    });

    it("says that no memory is reviewed, where this process was started with a review on", async () => {
        const was = process.env.XDG_CONFIG_HOME;
        const home = mkdtempSync(join(tmpdir(), "eidnara-review-rests-"));
        process.env.XDG_CONFIG_HOME = home;
        mkdirSync(join(home, "eidnara"));
        const memory_reviewer = { enabled: true, model: "a/b" };
        const rests = ", makes no new summary and reviews no memory";
        try {
            for (const text of ['{ "memory": { "autoCapture": false } }', "{"]) {
                writeFileSync(join(home, "eidnara", "eidnara.jsonc"), text);
                for (const [config, isNamed] of [
                    [{ memory_reviewer }, true],
                    [{ memory_reviewer: { ...memory_reviewer, enabled: false } }, false],
                    [{ memory_reviewer, history_summarizer: { disable: true } }, false],
                    // Another daemon goes by another file, of which nobody here knows what it had on.
                    [{ memory_reviewer, host: { connection_file: "/run/host.json" } }, false],
                    [{}, false],
                ] as const) {
                    const [notice = ""] = (await told([unread], config)).shown;
                    const seen = [notice.includes(rests), notice.includes("Capture passes over")];
                    expect([text, config, ...seen]).toEqual([text, config, isNamed, isNamed]);
                    expect(notice).toContain("takes nothing of what you say into memory");
                    expect(notice).toMatch(/what you say until then/i);
                }
            }
        } finally {
            if (was === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = was;
            rmSync(home, { recursive: true, force: true });
        }
    });

    it("names the likely file, and says where another one can be", async () => {
        const was = process.env.XDG_CONFIG_HOME;
        process.env.XDG_CONFIG_HOME = join(tmpdir(), "a\u0007b");
        try {
            const { shown } = await told([unread]);
            const file = shownFilePath(join(tmpdir(), "a\u0007b", "eidnara", "eidnara.jsonc"));
            expect(file).not.toContain("\u0007");
            expect(shown[0]).toContain(`your configuration file (most likely ${file})`);
            expect(shown[0]).toContain("another `XDG_CONFIG_HOME` or `HOME`");
        } finally {
            if (was === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = was;
        }
    });

    it("is told behind the next answer where nobody was shown it, and is another daemon's own", async () => {
        const gone = () => {
            throw new Error("the interface is gone");
        };
        const answers = [unread, unread, unread, unread];
        const { counts, shown, firsts } = await told(
            answers,
            { host: { connection_file: "/run/host.json" } },
            [gone, () => false],
        );
        expect(counts).toEqual([0, 0, 1, 1]);
        expect(firsts).toEqual([true, false, false]);
        expect(shown[0]).toContain("of the daemon that `host.connection_file` names");
        expect(shown[0]).toContain("`HOME` of that daemon");
        expect(shown[0]).not.toContain("your configuration file");
    });

    it("is not told twice at a time, and an answer to an earlier one takes nothing from a later one", async () => {
        const slow = Promise.withResolvers<boolean>();
        const answers = [unread, unread, { state: "ready" }, unread, unread];
        const settling = told(answers, undefined, [() => slow.promise]);
        const { counts, firsts } = await settling;
        expect(counts).toEqual([0, 0, 0, 1, 1]);
        slow.resolve(false);
        await Bun.sleep(0);
        expect(firsts).toEqual([true, true]);
    });

    it("holds until the daemon has read the file", async () => {
        const holds: (() => boolean)[] = [];
        const queue = [unread, { state: "pending" }, unread, { state: "ready" }, unread];
        const client = tellingOfTheSwitch(
            { call: async () => queue.shift() },
            {},
            async (_, __, isSo) => {
                holds.push(isSo);
                return new Promise(() => undefined);
            },
        );
        const seen: boolean[][] = [];
        while (queue.length > 0) {
            await client.call(request);
            seen.push(holds.map((isSo) => isSo()));
        }
        expect(seen).toEqual([[true], [true], [true], [false], [false, true]]);
    });
});

describe("capture that came on again behind the user's no", () => {
    const request = {
        sessionId: "session",
        projectRoot: "/project",
        method: "memory.capture",
        body: {},
    } as const;
    const accepted = (atMs?: number) => ({
        state: "accepted",
        jobs: [],
        ...(atMs === undefined ? {} : { came_on_ms: atMs }),
    });

    it("is told once for each time, and the daemon hears of it only where somebody saw it", async () => {
        const seen = [false, true, true];
        const shown: [string, boolean][] = [];
        const told: unknown[] = [];
        const queue = [5, 5, 5, undefined, 9].map(accepted);
        const client = tellingOfTheSwitch(
            {
                call: async (sent) => {
                    if (!("told_ms" in (sent.body as object))) return queue.shift();
                    told.push(sent.body);
                    throw new Error("the answer is lost");
                },
            },
            { host: { connection_file: "/run/host.json" } },
            (notice, isFirst) => {
                shown.push([notice(), isFirst]);
                return seen.shift() ?? true;
            },
        );
        const counts: number[][] = [];
        while (queue.length > 0) {
            await client.call(request);
            await Bun.sleep(0);
            counts.push([shown.length, told.length]);
        }
        expect(counts).toEqual([
            [1, 0],
            [2, 1],
            [2, 1],
            [2, 1],
            [3, 2],
        ]);
        expect(shown.map(([, isFirst]) => isFirst)).toEqual([true, false, true]);
        expect(shown[0]?.[0]).toContain("of the daemon that `host.connection_file` names");
        const method = "memory.capture";
        const body = { method, session_id: "session", project_root: "/project" };
        expect(told).toEqual([
            { ...body, told_ms: 5 },
            { ...body, told_ms: 9 },
        ]);
    });

    it("holds until capture is off again, or came on once more", async () => {
        const holds: (() => boolean)[] = [];
        const off = { state: "disabled" };
        // An answer that names no time says nothing of the switch.
        const others = ["pending", "stale", "store_failed", "accepted"].map((state) => ({ state }));
        const queue = [accepted(5), off, ...others, accepted(5), accepted(), accepted(9)];
        const client = tellingOfTheSwitch(
            { call: async () => queue.shift() },
            {},
            async (_, __, isSo) => {
                holds.push(isSo);
                return new Promise(() => undefined);
            },
        );
        const seen: boolean[][] = [];
        while (queue.length > 0) {
            await client.call(request);
            seen.push(holds.map((isSo) => isSo()));
        }
        const isOff = others.map(() => [false]);
        expect(seen).toEqual([[true], [false], ...isOff, [true], [true], [false, true]]);
    });

    it("names the file that turns it off no longer, and says so where none is there when it is told", async () => {
        const was = process.env.XDG_CONFIG_HOME;
        const base = mkdtempSync(join(tmpdir(), "came-on-"));
        process.env.XDG_CONFIG_HOME = base;
        try {
            const file = join(base, "eidnara", "eidnara.jsonc");
            const named = `your configuration file (most likely ${shownFilePath(file)})`;
            const notice = captureCameOnNotice(undefined);
            expect(notice).toContain(`${named} is not there`);
            // A review that the user turned on can read it, so the notice speaks of capture alone.
            expect(notice).toContain("Capture passes over what you said while it was off. ");
            const waiting = Promise.withResolvers<() => string>();
            const client = tellingOfTheSwitch({ call: async () => accepted(5) }, {}, (notice) => {
                waiting.resolve(notice);
                return new Promise(() => undefined);
            });
            await client.call(request);
            mkdirSync(join(base, "eidnara"));
            writeFileSync(file, "{}");
            expect((await waiting.promise)()).toContain(`${named} turns it off no longer`);
            expect(captureCameOnNotice(undefined)).toContain(`${named} turns it off no longer`);
        } finally {
            rmSync(base, { recursive: true, force: true });
            if (was === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = was;
        }
    });
});

describe("memory extraction notice", () => {
    const admitted = { status: "admitted" } as const;
    it("names `eidnara setup` while capture is on and the summarizer chain is empty", () => {
        // The file is read as a session starts, in OpenCode as its server does, so an open one goes on as it was.
        expect(MEMORY_EXTRACTION_WAITS_NOTICE).toBe(
            "Memory extraction waits for a summarizer model. Run `eidnara setup` and answer `Choose a summarizer model`. Restart for a new session. A message that waits can be dropped once it has waited more than seven days and you have worked in its project with its harness for an hour, and once it has waited more than 30 days in any case; memories already saved are unaffected.",
        );
        expect(MEMORY_EXTRACTION_WAITS_STATUS).toBe("Memory waits for a model: run eidnara setup");
        for (const history_summarizer of [undefined, {}, { model: " " }, { model: "{env:M}" }]) {
            expect(memoryExtractionNotice({ history_summarizer }, admitted)).toBe(
                MEMORY_EXTRACTION_WAITS_NOTICE,
            );
            expect(memoryExtractionStatus({ history_summarizer }, admitted)).toBe(
                MEMORY_EXTRACTION_WAITS_STATUS,
            );
        }
    });

    it("names the key where history_summarizer.disable is true, whatever models stand beside it", () => {
        for (const [models, once] of [
            [{}, "take the key out and name a summarizer model"],
            [{ model: "provider/summarizer" }, "take the key out"],
            [{ module_model: "a/b" }, "take the key out"],
        ] as const) {
            const history_summarizer = { ...models, disable: true };
            expect(memoryExtractionNotice({ history_summarizer }, admitted)).toBe(
                `history_summarizer.disable is true: no history is folded, no memory is taken from new messages, and none is reviewed. The harness's own compaction may be off as well. What you say still waits and is read once you ${once}; a message can be dropped once it has waited more than seven days and you have worked in its project with its harness for an hour, and once it has waited more than 30 days in any case. To keep none of it, set memory.auto_capture to false.`,
            );
            // A footer names the key too, and not the setup that would write a model.
            expect(memoryExtractionStatus({ history_summarizer }, admitted)).toBe(
                "history_summarizer.disable is true: no memory is taken from new messages",
            );
            const memory = { auto_capture: false };
            expect(
                memoryExtractionNotice({ history_summarizer, memory }, admitted),
            ).toBeUndefined();
            expect(
                memoryExtractionStatus({ history_summarizer, memory }, admitted),
            ).toBeUndefined();
        }
    });

    it("names the refused file and no model to choose where the loader gave no chain for it", () => {
        const refused = { status: "unresolved", reason: "eidnara.jsonc: a comma" } as const;
        for (const history_summarizer of [undefined, {}, { disable: true }]) {
            expect(memoryExtractionNotice({ history_summarizer }, refused)).toBe(
                "Eidnara's settings are refused as they stand. `eidnara doctor` names the file and the reason. Put it right and start again.",
            );
            const line = memoryExtractionStatus({ history_summarizer }, refused);
            expect(line).toBe("Eidnara's settings are refused: run eidnara doctor");
        }
        const chain = { history_summarizer: { model: "provider/summarizer" } };
        expect(memoryExtractionNotice(chain, refused)).toBeUndefined();
        expect(memoryExtractionStatus(chain, refused)).toBeUndefined();
        expect(memoryExtractionNotice({}, admitted)).toBe(MEMORY_EXTRACTION_WAITS_NOTICE);
    });

    it("shows its command in a footer of 80 columns, behind the line that stands ahead of it", () => {
        const ahead = "eidnara: 128K (100%) · wrapup ";
        for (const line of [MEMORY_EXTRACTION_WAITS_STATUS, SETTINGS_REFUSED_STATUS])
            expect(`${ahead}${line}`.length).toBeLessThanOrEqual(80);
    });

    it("is absent under a summarizer chain or with capture off", () => {
        for (const history_summarizer of [
            { model: "provider/summarizer" },
            { module_model: "provider/summarizer" },
            { fallback_models: ["provider/fallback"] },
        ]) {
            expect(memoryExtractionNotice({ history_summarizer }, admitted)).toBeUndefined();
        }
        expect(memoryExtractionNotice({ memory: { enabled: false } }, admitted)).toBeUndefined();
        expect(
            memoryExtractionNotice({ memory: { auto_capture: false } }, admitted),
        ).toBeUndefined();
    });
});

describe("the sign of memory that is off", () => {
    it("stands for the switch of memory alone, and names the file that the load named", () => {
        const file = "/repo/.eidnara/eidnara.jsonc";
        const memoryOffSources = [{ tier: "project" as const, shownPath: file }];
        expect(memoryOffNotice({ memory: { enabled: false }, memoryOffSources })).toBe(
            `Memory is off (memory.enabled = false in the project's file ${file}), and nothing you say in this session is stored as a memory while it is off.`,
        );
        // Rejects a text that puts the switch into a file that could not be read.
        const unread = {
            tier: "user" as const,
            shownPath: "/u/eidnara.jsonc",
            unread: true,
        } as const;
        const cause =
            "Eidnara cannot read your own file /u/eidnara.jsonc; `eidnara doctor` says why";
        for (const [sources, said] of [
            [[unread], cause],
            [
                [unread, ...memoryOffSources],
                `${cause}, and memory.enabled = false in the project's file ${file}`,
            ],
        ] as const)
            expect(
                memoryOffNotice({ memory: { enabled: false }, memoryOffSources: sources }),
            ).toStartWith(`Memory is off (${said}), and nothing you say`);
        // With capture or promotion off memory is on, and a status has other words for those.
        for (const memory of [
            undefined,
            {},
            { enabled: true },
            { auto_capture: false },
            { auto_promote: false },
        ]) {
            expect(memoryOffNotice({ memory })).toBeUndefined();
        }
    });
});

describe("the notice of text that no model reads", () => {
    const DAY_MS = 24 * 60 * 60 * 1000;
    const SHOWN = Symbol.for("eidnara.unread-notice-shown");
    const kept = globalThis as Record<symbol, unknown>;
    beforeEach(() => {
        delete kept[SHOWN];
    });
    afterEach(() => {
        delete kept[SHOWN];
    });

    const canDrop =
        "Eidnara can drop one after more than seven days once you have worked in its project with its harness for an hour, and after 30 in any case.";

    // One of 21 days is kept while its queue had no hour of work, and one of 31 until the next prune. The days are whole ones.
    it.each([5, 21, 31])("says of a message of %i days when it can be dropped", (days) => {
        const notices: string[] = [];
        const oldestAtMs = Date.now() - (days + 0.9) * DAY_MS;
        noticeUnreadText({ oldestAtMs }, (notice) => notices.push(notice) > 0);
        expect(notices).toEqual([
            `Eidnara cannot make memories of what you say yet, because no model is set for that. The oldest message has waited ${days} days. ${canDrop} If you want no memories, set memory.auto_capture to false in eidnara.jsonc. To have them, run \`eidnara setup\` and answer \`Choose a summarizer model\`.`,
        ]);
    });

    it("comes once in a process, from the fourth day on", () => {
        const notices: string[] = [];
        const show = (notice: string) => notices.push(notice) > 0;
        noticeUnreadText({ oldestAtMs: Date.now() - 4 * DAY_MS + 60_000 }, show);
        expect(notices).toEqual([]);
        noticeUnreadText({ oldestAtMs: Date.now() - 5 * DAY_MS }, show);
        expect(notices).toHaveLength(1);
        noticeUnreadText({ oldestAtMs: Date.now() - 6 * DAY_MS }, show);
        expect(notices).toHaveLength(1);
    });

    it("names the model that gives no answer, and the way to another one", () => {
        const notices: string[] = [];
        noticeUnreadText(
            { oldestAtMs: Date.now() - 5 * DAY_MS, model: "openai/gpt-6" },
            (notice) => notices.push(notice) > 0,
        );
        expect(notices).toEqual([
            `Eidnara gets no answer from openai/gpt-6 about what it should make memories of. The oldest message has waited 5 days. ${canDrop} Check your key or sign-in for that model, and that its account has credit left. For another one, run \`eidnara setup\` and answer \`Choose a summarizer model\`.`,
        ]);
    });

    it.each([
        [{ model: "provider/summarizer", disable: true }, "out of it."],
        [{ disable: true }, "out of it and name a summarizer model."],
    ])("names the key where the user has turned the summarizer off by %j", (history_summarizer, step) => {
        const notices: string[] = [];
        noticeUnreadText(
            { oldestAtMs: Date.now() - 5 * DAY_MS, config: { history_summarizer } },
            (notice) => notices.push(notice) > 0,
        );
        expect(notices).toEqual([
            `Eidnara cannot make memories of what you say yet, because history_summarizer.disable is true. The oldest message has waited 5 days. ${canDrop} If you want no memories, set memory.auto_capture to false in eidnara.jsonc. To have them, take history_summarizer.disable ${step}`,
        ]);
    });

    it("comes again where the user could not see it", () => {
        let asked = 0;
        const unseen = () => {
            asked += 1;
            return false;
        };
        noticeUnreadText({ oldestAtMs: Date.now() - 4 * DAY_MS }, unseen);
        noticeUnreadText({ oldestAtMs: Date.now() - 4 * DAY_MS }, unseen);
        expect(asked).toBe(2);
    });

    it("waits for the answer whether it was shown, and comes again behind a no or an error", async () => {
        const answers = [() => false, () => Promise.reject(new Error("no terminal")), () => true];
        let asked = 0;
        const show = async () => (answers[asked++] ?? (() => true))();
        for (const count of [1, 2, 3, 3]) {
            noticeUnreadText({ oldestAtMs: Date.now() - 4 * DAY_MS }, show);
            // Another pass comes ahead of the answer.
            noticeUnreadText({ oldestAtMs: Date.now() - 4 * DAY_MS }, show);
            await Bun.sleep(0);
            expect(asked).toBe(count);
        }
    });
});

describe("the notice of a failed extraction", () => {
    const SHOWN = Symbol.for("eidnara.failed-extraction-notice-shown");
    const kept = globalThis as Record<symbol, unknown>;
    beforeEach(() => {
        delete kept[SHOWN];
    });
    afterEach(() => {
        delete kept[SHOWN];
    });
    const notice = (cause: string) =>
        `Eidnara could not read your last messages for memory: ${cause}. What still waits is tried again. \`/eidnara-status\` says how many.`;

    it.each([
        ["provider_unavailable", undefined, false, "the model's provider gave no answer"],
        // What the user can change stands in Pi's footer. No key was sent, so none was refused.
        [
            "provider_unavailable",
            "Pi has no model a/b",
            false,
            "the model's provider gave no answer",
        ],
        ["provider_unavailable", undefined, true, "the provider refused the key"],
        ["model_failed", undefined, false, "the model failed on a message"],
        ["output_limit", undefined, false, "the model failed on a message"],
    ] as const)("names the kind of cause of %s, with the obstacle %j and a refused key %p", (code, obstacle, isKeyRefused, cause) => {
        const notices: string[] = [];
        noticeFailedExtraction(
            new NativeCaptureError(code, obstacle, isKeyRefused),
            (text) => notices.push(text) > 0,
        );
        expect(notices).toEqual([notice(cause)]);
    });

    it("comes once in a process, whatever the cause of the next one", () => {
        const notices: string[] = [];
        const show = (text: string) => notices.push(text) > 0;
        noticeFailedExtraction(new NativeCaptureError("model_failed"), show);
        noticeFailedExtraction(new NativeCaptureError("model_failed"), show);
        noticeFailedExtraction(new NativeCaptureError("provider_unavailable"), show);
        expect(notices).toEqual([notice("the model failed on a message")]);
    });

    it("comes again behind one that could not be shown", async () => {
        const answers = [() => false, () => Promise.reject(new Error("no terminal")), () => true];
        let asked = 0;
        const show = async () => (answers[asked++] ?? (() => true))();
        for (const count of [1, 2, 3, 3]) {
            noticeFailedExtraction(new NativeCaptureError("model_failed"), show);
            await Bun.sleep(0);
            expect(asked).toBe(count);
        }
    });
});

describe("what is told of messages that were given up", () => {
    const lost =
        "Eidnara gave up on 2 messages or parts of long ones: saving memories from them failed nine times, or they waited for more than seven days. ";
    const elsewhereOf2 = (count: number) =>
        `${count} of 2 still waited after more than thirty days. `;
    const unsaved = "Capture saved no memory from them.";

    it("names those that waited for their own session, and no others", () => {
        const [plain, named] = [{}, { unopened: 1 }].map((apart) =>
            givenUpNotice({ count: 2, ...apart }),
        );
        const why =
            " own session, since another one that asked shows a key that Eidnara's daemon was started without. ";
        expect(plain).not.toContain("own session");
        expect(named).toContain(`1 of 2 waited for its${why}`);
        expect(named.replace(`1 of 2 waited for its${why}`, "")).toBe(plain);
        expect(givenUpNotice({ count: 3, unopened: 2 })).toContain(`2 of 3 waited for their${why}`);
    });

    it("names those that waited elsewhere with what has the rest read, and the model's key ahead of setup only where the file names one and some waited for neither", () => {
        const setup =
            " Check the key or sign-in of the summarizer model, and that its account has credit; for another model, run `eidnara setup`.";
        const isRead =
            "What is due is read once you open its project in its harness, under the same `principal` or none, or behind a message. ";
        expect(givenUpNotice({ count: 2 })).toBe(`${lost}${unsaved}${setup}`);
        expect(givenUpNotice({ count: 2, elsewhere: 1 })).toBe(
            `${lost}${elsewhereOf2(1)}${isRead}${unsaved}${setup}`,
        );
        expect(givenUpNotice({ count: 2, elsewhere: 2 })).toBe(
            `${lost}${elsewhereOf2(2)}${isRead}${unsaved}`,
        );
        // Within its 75 words a notice that comes by itself keeps the step, and leaves to the log how the rest is read.
        expect(givenUpToast({ count: 2, elsewhere: 1 })).toBe(
            `${lost}${elsewhereOf2(1)}${unsaved}${setup} Eidnara's log has the rest.`,
        );
        for (const apart of [{ unopened: 1 }, { elsewhere: 2 }])
            expect(givenUpToast({ count: 2, ...apart })).toBe(
                givenUpNotice({ count: 2, ...apart }),
            );
        for (const [unopened, others] of [
            [2, 0],
            [1, 1],
        ] as const) {
            const notice = givenUpNotice({ count: 2, unopened, elsewhere: others });
            expect(notice).not.toContain("eidnara setup");
            expect(notice).toEndWith(unsaved);
        }
    });

    it("keeps the count of a loss, its days and the step where a notice that comes by itself is cut", () => {
        const loss = { count: 4, unopened: 1, elsewhere: 2, firstAtMs: 1, lastAtMs: 2 };
        const day = spyOn(Date.prototype, "toLocaleDateString");
        const toast = (days: [string, string], config?: { history_summarizer: unknown }) => {
            for (const text of days) day.mockReturnValueOnce(text);
            return givenUpToast(loss, config);
        };
        const lost = (between: string) =>
            `Eidnara gave up on 4 messages or parts of long ones ${between}: saving memories from them failed nine times, or they waited for more than seven days. `;
        try {
            expect(toast(["Dec 24, 2026", "Dec 28, 2026"])).toBe(
                `${lost("between Dec 24, 2026 and Dec 28, 2026")}${unsaved} Check the key or sign-in of the summarizer model, and that its account has credit; for another model, run \`eidnara setup\`. Eidnara's log has the rest.`,
            );
            // Pi writes a day in the language of its user, and Portuguese takes five words for one.
            const off = { history_summarizer: { disable: true } };
            expect(toast(["24 de dez. de 2026", "28 de dez. de 2026"], off)).toBe(
                `${lost("between 24 de dez. de 2026 and 28 de dez. de 2026")}No model reads them, because history_summarizer.disable is true in your eidnara.jsonc. Take that key out and name a summarizer model, and what you say next is read. Eidnara's log has the rest.`,
            );
        } finally {
            day.mockRestore();
        }
    });

    it("says what has a model read them where the user's file has none, and not that the rest is read", () => {
        for (const [history_summarizer, step] of [
            [
                { model: "provider/summarizer", disable: true },
                " No model reads them, because history_summarizer.disable is true in your eidnara.jsonc. Take that key out, and what you say next is read.",
            ],
            [
                { disable: true },
                " No model reads them, because history_summarizer.disable is true in your eidnara.jsonc. Take that key out and name a summarizer model, and what you say next is read.",
            ],
            [undefined, " Run `eidnara setup` to choose the model that reads them."],
        ] as const) {
            const givenUp = (apart: { unopened?: number; elsewhere?: number }) =>
                givenUpNotice({ count: 2, ...apart }, { history_summarizer });
            expect(givenUp({})).toBe(`${lost}${unsaved}${step}`);
            expect(givenUp({ unopened: 2 })).toEndWith(`${unsaved}${step}`);
            for (const elsewhere of [1, 2])
                expect(givenUp({ elsewhere })).toBe(
                    `${lost}${elsewhereOf2(elsewhere)}${unsaved}${step}`,
                );
        }
    });
});

describe("what a status says of memory", () => {
    it("names what capture gave up on and its days, behind what else it says", () => {
        const at = (day: number) => new Date(2026, 11, day, 12).getTime();
        const status = (first: number, last: number, more = {}) => ({
            given_up: 3,
            given_up_first_at_ms: at(first),
            given_up_last_at_ms: at(last),
            ...more,
        });
        const why =
            "saving memories from them failed nine times, or they waited for more than seven days.";
        const lost = (days: string, apart = "") =>
            `Eidnara gave up on 3 messages or parts of long ones ${days}: ${why}${apart} Capture saved no memory from them.`;
        const [first, last] = [24, 28].map((day) =>
            new Date(at(day)).toLocaleDateString(undefined, { dateStyle: "medium" }),
        );
        const between = `between ${first} and ${last}`;
        expect(memoryStatusText(status(24, 28), undefined)).toBe(lost(between));
        expect(memoryStatusText(status(28, 28), "A notice.")).toBe(
            `A notice. ${lost(`on ${last}`)}`,
        );
        const off = { capture: "off", given_up_elsewhere: 1 };
        expect(memoryStatusText(status(24, 28, off), undefined, "Off.")).toBe(
            `Off. ${lost(between, " 1 of 3 still waited after more than thirty days.")}`,
        );
        expect(givenUpNotice(givenUpIn(status(24, 28)) ?? { count: 0 })).toStartWith(
            `Eidnara gave up on 3 messages or parts of long ones ${between}: `,
        );
    });

    it("counts what waits and since when, ahead of a notice, and says nothing of an empty queue", () => {
        const oldest = Date.UTC(2026, 11, 23, 12, 5);
        const status = (count: unknown, oldest_at_ms: unknown = oldest) => ({
            waiting_messages: { count, oldest_at_ms },
        });
        const since = new Date(oldest).toLocaleString(undefined, {
            dateStyle: "medium",
            timeStyle: "short",
        });
        const waiting = `3 messages wait to be read for memory, the oldest since ${since}. A long one counts as several.`;
        // Only a status that no notice goes with says when one can be dropped.
        const canDrop =
            " One that has waited more than seven days can be dropped once you have worked in this project with this harness for an hour.";
        expect(memoryStatusText(status(3), undefined)).toBe(`${waiting}${canDrop}`);
        expect(memoryStatusText(status(1), undefined)).toBe(
            `1 message waits to be read for memory, the oldest since ${since}. It can be a part of a longer one.${canDrop}`,
        );
        expect(memoryStatusText(status(3), "A notice, run: this")).toBe(
            `${waiting} A notice, run: this`,
        );
        const others = (in_other_sessions: unknown) =>
            memoryStatusText(
                { waiting_messages: { count: 3, oldest_at_ms: oldest, in_other_sessions } },
                undefined,
            );
        expect(others(2)).toBe(
            `${waiting} 2 of 3 wait for their own session, since this one shows a key that Eidnara's daemon was started without.${canDrop}`,
        );
        expect(others(1)).toContain(" 1 of 3 waits for its own session, since this one ");
        for (const none of [undefined, 0, "2"]) expect(others(none)).toBe(`${waiting}${canDrop}`);
        for (const other of [undefined, {}, status(0), status("3"), status(3, null)])
            expect(memoryStatusText(other, "A notice")).toBe("A notice");
        expect(memoryStatusText({}, undefined)).toBeUndefined();
    });

    it("says what rests behind failed tries, behind a notice, also where nothing of this session waits, and not while capture is off", () => {
        const resting = { ...CAPTURE_QUEUE, paused: 2 };
        const rests = severalRest(2);
        const none = [undefined, undefined, undefined] as const;
        const waits = { waiting_messages: { count: 1, oldest_at_ms: Date.UTC(2026, 11, 23) } };
        const today = memoryStatusText(waits, undefined);
        expect(memoryStatusText(waits, "A notice.", ...none, resting)).toBe(
            `${memoryStatusText(waits, "A notice.")} ${rests}`,
        );
        expect(memoryStatusText({}, undefined, ...none, resting)).toBe(rests);
        for (const status of [{ capture: "off" }, { ...waits, capture: "off" }])
            expect(memoryStatusText(status, "A notice.", ...none, resting)).toBe(
                memoryStatusText(status, "A notice.") as string,
            );
        for (const capture of ["on", "refused", "unanswered"]) {
            const status = { ...waits, capture };
            expect(
                memoryStatusText(status, "A notice.", undefined, false, undefined, resting),
            ).toBe(memoryStatusText(status, "A notice.", undefined, false) as string);
        }
        const retried = { ...CAPTURE_QUEUE, retrying: 2 };
        expect(memoryStatusText(waits, undefined, ...none, retried)).toBe(today as string);
    });

    it("tells a session with a name what waits under none, behind its own queue and ahead of a loss", () => {
        const oldest = Date.UTC(2026, 11, 23, 12, 5);
        const since = new Date(oldest).toLocaleString(undefined, {
            dateStyle: "medium",
            timeStyle: "short",
        });
        const under = (count: unknown, oldest_at_ms: unknown = oldest) => ({
            waiting_under_no_name: { count, oldest_at_ms },
        });
        const several = `2 messages from sessions here with no name set ("principal" in your eidnara.jsonc) still wait to be read for memory, the oldest since ${since}. A long one counts as several. A session with a name does not read them. To have them read, take the name out, restart and open a session here; what comes of them is kept for the project.`;
        expect(memoryStatusText(under(2), undefined)).toBe(several);
        expect(memoryStatusText(under(1), undefined)).toBe(
            `1 message from a session here with no name set ("principal" in your eidnara.jsonc) still waits to be read for memory, since ${since}. It can be a part of a longer one. A session with a name does not read it. To have it read, take the name out, restart and open a session here; what comes of it is kept for the project.`,
        );
        const own = { waiting_messages: { count: 3, oldest_at_ms: oldest - 60_000 } };
        const loss = { given_up: 2 };
        const off = { capture: "off" };
        const stored = `2 messages from sessions here with no name set ("principal" in your eidnara.jsonc) are still stored for memory, the oldest since ${since}. A long one counts as several. No session reads them while capture is off. To have them read, turn capture on (or have the project's memory restored, if its operator archived it), take the name out, restart and open a session here; what comes of them is kept for the project.`;
        for (const [status, projectOff] of [[off], [{ ...off, ...own }], [off, "Off."]] as const)
            expect(memoryStatusText({ ...status, ...under(2) }, undefined, projectOff)).toBe(
                `${memoryStatusText(status, undefined, projectOff)} ${stored}`,
            );
        expect(memoryStatusText({ ...off, ...under(1) }, undefined)).toEndWith(
            ` 1 message from a session here with no name set ("principal" in your eidnara.jsonc) is still stored for memory, since ${since}. It can be a part of a longer one. No session reads it while capture is off. To have it read, turn capture on (or have the project's memory restored, if its operator archived it), take the name out, restart and open a session here; what comes of it is kept for the project.`,
        );
        for (const capture of ["on", "unanswered"])
            expect(memoryStatusText({ ...under(2), capture }, undefined)).toBe(several);
        for (const [notice, offers] of [[undefined], ["A notice."], [undefined, false]] as const) {
            const text = (status: object) =>
                memoryStatusText({ ...status, capture: "on" }, notice, undefined, offers);
            expect(text({ ...own, ...loss, ...under(2) })).toBe(
                `${text(own)} ${several} ${memoryStatusText(loss, undefined)}`,
            );
        }
        for (const none of [under(0), under("2"), under(2, null), { waiting_under_no_name: 2 }])
            expect(memoryStatusText({ ...own, ...none }, undefined)).toBe(
                memoryStatusText(own, undefined),
            );
        // Two more rest behind failed tries: each sentence once, what rests behind what waits under no name.
        const resting = { ...CAPTURE_QUEUE, paused: 2 };
        const rests = (status: object) =>
            memoryStatusText(status, undefined, undefined, undefined, undefined, resting);
        expect(rests(under(2))).toBe(`${several} ${severalRest(2)}`);
        expect(rests({ ...own, ...loss, ...under(2) })).toBe(
            `${memoryStatusText(own, undefined)} ${several} ${severalRest(2)} ${memoryStatusText(loss, undefined)}`,
        );
    });

    it("names the way to drop what waits while capture is off, and no missing model", () => {
        const oldest = Date.UTC(2026, 11, 24, 9);
        const status = (count: number, capture: unknown, others = {}) => ({
            waiting_messages: { count, oldest_at_ms: oldest, ...others },
            capture,
        });
        const since = new Date(oldest).toLocaleString(undefined, {
            dateStyle: "medium",
            timeStyle: "short",
        });
        const off =
            "Automatic capture is off: it takes nothing from what you say in this session now.";
        // The usual case: nothing waits, and nothing else tells the user that their no was heard.
        for (const notice of ["A notice, run: this", undefined]) {
            expect(memoryStatusText({ capture: "off" }, notice)).toBe(off);
            expect(memoryStatusText(status(2, "off"), notice)).toBe(
                `${off} 2 earlier messages are still stored for it, the oldest since ${since}. A long one counts as several. This session gives them to no model for it while it is off. To drop them, run: /eidnara-memory-mark drop-waiting`,
            );
        }
        expect(memoryStatusText(status(3, "off", { in_other_sessions: 2 }), undefined)).toContain(
            `the oldest since ${since}. A long one counts as several. 2 of 3 wait for their own session, since this one shows a key that Eidnara's daemon was started without. This session gives them to no model for it`,
        );
        expect(memoryStatusText(status(1, "off"), undefined)).toContain(
            `1 earlier message is still stored for it, the oldest since ${since}. It can be a part of a longer one. This session gives it to no model`,
        );
        expect(memoryStatusText(status(2, "on"), undefined)).toBe(
            `2 messages wait to be read for memory, the oldest since ${since}. A long one counts as several. One that has waited more than seven days can be dropped once you have worked in this project with this harness for an hour.`,
        );
    });

    it("keeps the words of the user's own no where the project's line is not all that keeps capture out", () => {
        const file = "/repo/.eidnara/eidnara.jsonc";
        const project = {
            tier: "project" as const,
            path: file,
            raw: { memory: { auto_capture: false } },
        };
        const user = { tier: "user" as const, path: "/u/eidnara.jsonc", raw: {} };
        const textOf = (...tiers: MemoryOptOutTier[]) =>
            projectCaptureOffText(loadedOffSources(tiers));
        for (const tiers of [
            [user],
            // Written by nobody: a file that could not be read holds no line to take out.
            [user, { ...project, unread: true }],
            [{ ...user, unread: true }, project],
            [{ ...user, raw: { enabled: null } }, project],
        ])
            expect(textOf(...tiers)).toBeUndefined();
        // The project's words stand for the first sentence alone, and only while capture is off.
        const status = { waiting_messages: { count: 1, oldest_at_ms: Date.UTC(2026, 11, 24, 9) } };
        const own = memoryStatusText({ ...status, capture: "off" }, undefined);
        const said = textOf({ ...user, raw: { enabled: true } }, project);
        expect(said).toStartWith("Automatic capture is off for this project (/repo/.eidnara/");
        expect(memoryStatusText({ ...status, capture: "off" }, undefined, said)).toBe(
            own?.replace(/^.*? now\./, () => said ?? ""),
        );
        expect(memoryStatusText(status, undefined, said)).toBe(memoryStatusText(status, undefined));
    });

    // Rejects the clause in every session, and one that goes by the fold alone.
    it("says behind capture that is off that a session is still summarized, only where Eidnara folds it and has not stalled", () => {
        const off =
            "Automatic capture is off: it takes nothing from what you say in this session now.";
        const still =
            "A long session is still summarized by the summarizer model where summaries are on, and what you type is still kept with its history.";
        const summary = (authority: string) =>
            `fold authority ${authority}; user config none; session ses: idle`;
        const folded = summary("eidnara");
        for (const authority of ["eidnara", "eidnara; fold authority pending eidnara"]) {
            const status = { capture: "off", summary: summary(authority) };
            expect(memoryStatusText(status, "A notice.")).toBe(`${off} ${still}`);
            expect(memoryStatusText(status, undefined, "The project's no.")).toBe(
                `The project's no. ${still}`,
            );
        }
        for (const other of [
            summary("eidnara, summarizer stalled (no models at the last pass)"),
            summary("eidnara, summarizer stalled (Eidnara off at the last pass)"),
            // The change that waits comes of the user's no to compaction or of no model, and no summary is made under either.
            summary(
                "eidnara; fold authority pending native: another binding is open on this session",
            ),
            summary("native"),
            summary("native; fold authority pending eidnara"),
            summary("unadopted (intent eidnara)"),
            "",
            undefined,
        ])
            expect([
                other,
                memoryStatusText({ capture: "off", summary: other }, undefined),
            ]).toEqual([other, off]);
        // Pi has no model of the chain, and the same status says that the session gets no new summary.
        const refused_models = { models: [], summarizer_stopped: true };
        const stopped = { capture: "off", summary: folded, refused_models };
        expect(memoryStatusText(stopped, undefined)).toBe(off);
        const going = {
            ...stopped,
            refused_models: { ...refused_models, summarizer_stopped: false },
        };
        expect(memoryStatusText(going, undefined)).toBe(`${off} ${still}`);
        // By the causes of the last failed run, which the same status says: what waits for the user, and what is tried again.
        const lasts: Record<string, boolean> = {
            credential_missing: true,
            credential_refused: true,
            aws_login: true,
            provider_unsupported: true,
            refused: true,
            aws_credentials: false,
            unavailable: false,
            harness_unavailable: false,
            too_long: false,
            unusable_answer: false,
            unknown: false,
        };
        // A further cause has to be judged here as well.
        expect(Object.keys(lasts).sort()).toEqual([...FAILURE_CAUSES].sort());
        const saidOf = (...causes: string[]) => {
            const model_failures = causes.map((cause) => ({ model: "openai/gpt-6", cause }));
            const history_summarizer = { model_failures };
            const failed = { capture: "off", summary: folded, history_summarizer };
            return memoryStatusText(failed, undefined);
        };
        for (const [cause, isLasting] of Object.entries(lasts))
            expect([cause, saidOf(cause)]).toEqual([cause, isLasting ? off : `${off} ${still}`]);
        // One of the chain is enough: to leave the word out does no harm, and to say it wrongly does.
        expect(saidOf("unavailable", "refused")).toBe(off);
        expect(saidOf("a cause of a later daemon")).toBe(`${off} ${still}`);
        expect(saidOf()).toBe(`${off} ${still}`);
        // The daemon summarizes no session of a subagent.
        expect(
            memoryStatusText(
                { capture: "off", summary: folded },
                undefined,
                undefined,
                undefined,
                true,
            ),
        ).toBe(off);
        // A no of this process's own load beside a daemon that says "on": the sentence goes by the same rule.
        const held = { capture: "on", summary: folded };
        expect(memoryStatusText(held, "A notice.", undefined, false)).toBe(`${off} ${still}`);
        // A session that cannot be summarized gets no such word there, by its harness's word or by the status itself.
        expect(memoryStatusText(held, "A notice.", undefined, false, true)).toBe(off);
        const native = { ...held, summary: summary("native") };
        expect(memoryStatusText(native, "A notice.", undefined, false)).toBe(off);
        for (const capture of ["on", "unanswered", undefined])
            expect(memoryStatusText({ capture, summary: folded }, "A notice.")).toBe("A notice.");
        // It stands directly behind the sentence on capture, ahead of what is still stored.
        const waiting_messages = { count: 1, oldest_at_ms: Date.UTC(2026, 11, 24, 9) };
        expect(
            memoryStatusText({ capture: "off", summary: folded, waiting_messages }, undefined),
        ).toStartWith(`${off} ${still} 1 earlier message is still stored for it`);
    });

    it("calls capture on only where the daemon says so and this process hands in what is said", () => {
        const on = "Capture is on: Eidnara takes in what you say in this session for memory.";
        const unnamed =
            " No name is in force, so it is kept for the project, and any session of the project can be given it.";
        expect(captureStatusText({ capture: "on" }, true, false)).toBe(on);
        expect(captureStatusText({ capture: "on" }, true, true)).toBe(on + unnamed);
        for (const isUnnamed of [true, false]) {
            const of = (capture: unknown, offers = true) =>
                captureStatusText({ capture }, offers, isUnnamed);
            expect(of("unanswered")).toEndWith("gave no answer in time.");
            expect(of("refused")).not.toContain(unnamed);
            for (const capture of ["off", undefined, true, "a later word"])
                expect(of(capture)).toBeUndefined();
            for (const capture of ["on", "unanswered", "refused"])
                expect(of(capture, false)).toBeUndefined();
        }
    });

    describe("in each harness", () => {
        afterEach(_resetHarnessForTesting);

        it.each([
            ["opencode", "start a new session"],
            ["pi", "fork this session"],
        ] as const)("tells of a refused session in one wording for each cause, with what %s offers", (harness, remedy) => {
            // Fails where a changed name is called another folder, and where a user is offered what the other harness has.
            _resetHarnessForTesting();
            setHarness(harness);
            expect(captureStatusText({ capture: "refused" }, true, false)).toBe(
                `Capture is refused for this session: Eidnara took what was said in it earlier for another folder, or under another name than the one it has now, or under none. So its messages are not queued for new memory. To save memory here, ${remedy}.`,
            );
        });
    });

    it("says of a refused session no word that what is said still waits, and keeps the cause and every other word on a model", () => {
        // Fails where "what you say still waits" stands behind "its messages are not queued", and where a refused session is
        // not told why the messages of others wait.
        const chain = { history_summarizer: { model: "provider/model", disable: true } };
        const turnedOff = memoryExtractionNotice(chain, { status: "admitted" });
        expect(turnedOff).toContain("What you say still waits");
        const waiting = { count: 3, oldest_at_ms: Date.UTC(2026, 11, 23) };
        for (const waits of [{}, { waiting_messages: waiting, given_up: 2 }]) {
            const on = { ...waits, capture: "on" };
            const refused = { ...waits, capture: "refused" };
            expect(memoryStatusText(on, turnedOff)).toContain("What you say still waits");
            const said = memoryStatusText(refused, turnedOff) ?? "";
            expect(said).toContain("no memory is taken from new messages");
            expect(said).toContain("can be dropped once it has waited more than seven days");
            expect(said).not.toContain("still waits");
            expect(said.includes("3 messages wait")).toBe("waiting_messages" in waits);
            expect(said.includes("gave up on 2 messages")).toBe("given_up" in waits);
            const unlisted = "OpenCode does not list the model that reads them.";
            for (const kept of [MEMORY_EXTRACTION_WAITS_NOTICE, SETTINGS_REFUSED_NOTICE, unlisted])
                expect(memoryStatusText(refused, kept)).toContain(kept);
        }
    });

    it("still counts what waits and what is lost where this process hands nothing in, with no word on a model", () => {
        const waits = {
            waiting_messages: { count: 3, oldest_at_ms: Date.UTC(2026, 11, 23) },
            given_up: 2,
        };
        const counted = memoryStatusText({ ...waits, capture: "on" }, undefined);
        expect(counted).toStartWith("3 messages wait to be read for memory");
        expect(counted).toContain("Eidnara gave up on 2 messages");
        for (const capture of ["on", "unanswered", "refused"])
            expect(memoryStatusText({ ...waits, capture }, "A notice.", undefined, false)).toBe(
                `${CAPTURE_IS_OFF} ${counted}`,
            );
        // A daemon that says nothing of capture, or a word that this text does not know, leaves the text as it is.
        for (const capture of [undefined, "a later word"])
            expect(memoryStatusText({ ...waits, capture }, "A notice.", undefined, false)).toBe(
                memoryStatusText(waits, "A notice."),
            );
    });
});

describe("memory capture checkpoint", () => {
    it("acknowledges only durable acceptance and retries refused or changed input", async () => {
        const calls: unknown[] = [];
        let response = { state: "queue_full" };
        const capture = createMemoryCaptureCheckpoint({
            call: async (args) => {
                calls.push(args.body);
                return response;
            },
        });
        await expect(capture({ ...scope, messages: [message] })).rejects.toThrow("queue_full");
        response = { state: "accepted" };
        await capture({ ...scope, messages: [message] });
        await capture({ ...scope, messages: [message] });
        expect(calls).toHaveLength(2);
        await capture({ ...scope, messages: [{ ...message, text: "Correction: use port 8765." }] });
        expect(calls).toHaveLength(3);
    });

    describe("of a session in which the user typed under another root before", () => {
        const sessionId = "typed-elsewhere";
        let top: string;
        let dataHome: string | undefined;
        // Longer than the paths of files are shown.
        const roots = () => {
            const checkout = join(top, "c".repeat(200), "d".repeat(100));
            return [checkout, join(checkout, "app")] as const;
        };
        const says = (id: string, answers?: string): CaptureMessage => ({
            id,
            role: answers ? "assistant" : "user",
            text: id,
            ...(answers ? { answers } : {}),
        });
        const transcript = [
            says("rule"),
            says("answer", "rule"),
            says("next"),
            says("answer-2", "next"),
        ];

        beforeEach(() => {
            top = realpathSync(mkdtempSync(join(tmpdir(), "typed-elsewhere-")));
            dataHome = process.env.XDG_DATA_HOME;
            process.env.XDG_DATA_HOME = join(top, "data");
            noteTyped(sessionId, ["rule"], roots()[0]);
        });
        afterEach(() => {
            if (dataHome === undefined) delete process.env.XDG_DATA_HOME;
            else process.env.XDG_DATA_HOME = dataHome;
            rmSync(top, { recursive: true, force: true });
        });

        /** A checkpoint of the session under the folder's root, with each request as the daemon got it and what was told. */
        function checkpoint(
            answers: (at: string) => string = () => "accepted",
            shows = () => true,
        ) {
            const [checkout, folder] = roots();
            const sent: [string, string[]][] = [];
            const told: unknown[][] = [];
            const capture = createMemoryCaptureCheckpoint(
                {
                    call: async ({ projectRoot, body }) => {
                        const at = projectRoot === checkout ? "checkout" : "folder";
                        const { messages } = body as { messages: CaptureMessage[] };
                        for (const message of messages)
                            expect(message).not.toHaveProperty("answers");
                        sent.push([at, messages.map(({ id }) => id)]);
                        return { state: answers(at) };
                    },
                },
                (...all) => told.push(all) > 0 && shows(),
            );
            const send = (messages: CaptureMessage[], how = {}) =>
                capture({ sessionId, projectRoot: folder, messages, ...how });
            return { capture, folder, sent, told, send };
        }
        const inOrder: [string, string[]][] = [
            ["checkout", ["rule", "answer"]],
            ["folder", ["next", "answer-2"]],
        ];

        it("hands nothing in before a pass, then the earlier words where they were typed, then the rest", async () => {
            const { capture, folder, sent, told, send } = checkpoint();
            expect(await send(transcript)).toBe("stopped");
            expect(sent).toEqual([]);
            expect(capture.served(sessionId, folder)).toBe(true);
            expect(await send(transcript)).toBe("accepted");
            expect(sent).toEqual(inOrder);
            expect(told).toEqual([]);
            expect(capture.served(sessionId, folder)).toBe(false);
        });

        it("has an offer wait for the pass alone, and hand in itself what stands ahead of it until the earlier words have gone", async () => {
            let atCheckout = "queue_full";
            const { capture, folder, sent, send } = checkpoint((at) =>
                at === "checkout" ? atCheckout : "accepted",
            );
            // The store ahead of the offer, whose failure is its own to tell of.
            const earlier = mock(() => send(transcript.slice(0, 2)).catch(() => undefined));
            expect(await send([says("next")], { earlier })).toBe("stopped");
            expect(earlier).not.toHaveBeenCalled();
            expect(capture.served(sessionId, folder)).toBe(true);
            expect(await send([says("next")], { earlier })).toBe("stopped");
            atCheckout = "accepted";
            expect(capture.served(sessionId, folder)).toBe(true);
            expect(await send([says("next")], { earlier })).toBe("accepted");
            expect(await send([says("third")], { earlier })).toBe("accepted");
            expect(sent).toEqual([
                ["checkout", ["rule", "answer"]],
                ["checkout", ["rule", "answer"]],
                ["folder", ["next"]],
                ["folder", ["third"]],
            ]);
            expect(earlier).toHaveBeenCalledTimes(2);
        });

        it("waits for no pass with what holds none of the earlier words", async () => {
            const { sent, send } = checkpoint();
            expect(await send([says("next")])).toBe("accepted");
            expect(sent).toEqual([["folder", ["next"]]]);
        });

        it("hands in the last words alone ahead of a pass, and behind one the earlier words first", async () => {
            const { capture, folder, sent, send } = checkpoint();
            expect(await send(transcript, { isLast: true })).toBe("stopped");
            expect(sent).toEqual(inOrder.slice(1));
            capture.served(sessionId, folder);
            expect(await send([...transcript, says("third")], { isLast: true })).toBe("accepted");
            expect(sent.slice(1)).toEqual([...inOrder.slice(0, 1), ["folder", ["third"]]]);
        });

        // Rejects a build that drops a note once its words are acknowledged: this transcript is read anew by each process.
        it("keeps what the other root took out of this one in a later process too", async () => {
            for (let process = 0; process < 2; process++) {
                const { capture, folder, sent, send } = checkpoint();
                await send(transcript);
                capture.served(sessionId, folder);
                await send(transcript);
                expect(sent).toEqual(inOrder);
            }
        });

        it("hands in an answer where the message that it answers was typed, also where that is not read any more", async () => {
            const { capture, folder, sent, send } = checkpoint();
            capture.served(sessionId, folder);
            await send(transcript.slice(1));
            expect(sent).toEqual([["checkout", ["answer"]], ...inOrder.slice(1)]);
        });

        it.each([
            "queue_full",
            "store_failed",
            "a lost answer",
        ])("offers all of it again behind %s at the other root, and tells of no loss", async (failure) => {
            let state = failure;
            const { capture, folder, sent, told, send } = checkpoint((at) => {
                if (at === "checkout" && state === "a lost answer") throw new Error(state);
                return at === "checkout" ? state : "accepted";
            });
            capture.served(sessionId, folder);
            await expect(send(transcript)).rejects.toThrow(failure);
            state = "accepted";
            expect(await send(transcript)).toBe("accepted");
            expect(sent).toEqual([...inOrder.slice(0, 1), ...inOrder]);
            expect(told).toEqual([]);
        });

        it("sends nothing more once it is stopped at the other root", async () => {
            const { capture, folder, sent, send } = checkpoint();
            capture.served(sessionId, folder);
            const stop = mock(() => stop.mock.calls.length === 1);
            expect(await send(transcript, { stop })).toBe("stopped");
            expect(sent).toEqual([]);
        });

        it("hands in the last words behind a pass also where the other root takes nothing, and fails for that", async () => {
            const { capture, folder, sent, told, send } = checkpoint((at) =>
                at === "checkout" ? "queue_full" : "accepted",
            );
            capture.served(sessionId, folder);
            await expect(send(transcript, { isLast: true })).rejects.toThrow("queue_full");
            expect(sent).toEqual(inOrder);
            expect(told).toEqual([]);
        });

        it("reads what stands ahead of an offer also behind a whole reading that was empty", async () => {
            const { capture, folder, sent, send } = checkpoint();
            expect(await send([])).toBe("accepted");
            capture.served(sessionId, folder);
            const earlier = () => send(transcript);
            expect(await send([says("third")], { earlier })).toBe("accepted");
            expect(sent).toEqual([...inOrder, ["folder", ["third"]]]);
        });

        it("tells of no refusal that took the model's answer alone", async () => {
            const { capture, folder, told, send } = checkpoint((at) =>
                at === "checkout" ? "project_mismatch" : "accepted",
            );
            capture.served(sessionId, folder);
            await send(transcript.slice(1));
            expect(told).toEqual([]);
        });

        it("has a first pass hand in the earlier words also where nothing was offered ahead of it", () => {
            const { capture, folder } = checkpoint();
            expect(capture.served("another", folder)).toBe(false);
            expect(capture.served(sessionId, folder)).toBe(true);
            expect(capture.served(sessionId, folder)).toBe(false);
        });

        it("goes on where the other root's project keeps nothing", async () => {
            const { capture, folder, sent, told, send } = checkpoint((at) =>
                at === "checkout" ? "disabled" : "accepted",
            );
            capture.served(sessionId, folder);
            expect(await send(transcript)).toBe("accepted");
            expect(sent).toEqual(inOrder);
            expect(told).toEqual([]);
        });

        it("tells of earlier words that are refused, once the rest stands, until that was shown", async () => {
            let atFolder = "store_failed";
            let isShown = false;
            const { capture, sent, told, send } = checkpoint(
                (at) => (at === "folder" ? atFolder : "project_mismatch"),
                () => isShown,
            );
            capture.served(sessionId, roots()[1]);
            await expect(send(transcript)).rejects.toThrow("store_failed");
            expect(told).toEqual([]);
            atFolder = "accepted";
            await send(transcript);
            isShown = true;
            // The refused words stand behind what a harness reads by then.
            for (const id of ["third", "fourth"]) await send([says(id)]);
            const path = shownFilePath(roots()[0], Number.POSITIVE_INFINITY);
            const notice = (session: string) =>
                `Not all that you typed in ${path} is in that project's memory: Eidnara took ${session} for another folder, or under another name than the one it has now, or under none, before it had stored it. Type it in ${path} in a new session if it should hold.`;
            const words = [sessionId, notice("this session"), notice("that session")];
            expect(told).toEqual([words, words]);
            expect(sent.filter(([at]) => at === "folder").flatMap(([, ids]) => ids)).not.toContain(
                "rule",
            );
        });

        it("holds back a message whose note cannot be read, with the answer to it, and fails for it behind the rest", async () => {
            const notes = join(getEidnaraStorageDir(), "typed-roots");
            writeFileSync(join(notes, noteName(sessionId, "next")), "");
            const { capture, folder, sent, send } = checkpoint();
            capture.served(sessionId, folder);
            const all = [...transcript, says("third")];
            await expect(send(all)).rejects.toThrow("cannot be read");
            expect(sent).toEqual([...inOrder.slice(0, 1), ["folder", ["third"]]]);
        });
    });

    it("offers no message again behind an answer that names a job for one of two", async () => {
        const calls: unknown[] = [];
        const capture = createMemoryCaptureCheckpoint({
            call: async (args) => {
                calls.push(args.body);
                return { state: "accepted", jobs: ["a".repeat(64)] };
            },
        });
        const messages = [message, { ...message, id: "said-behind-the-delete" }];
        await capture({ ...scope, messages });
        expect(calls).toEqual([expect.objectContaining({ messages })]);
        await capture({ ...scope, messages });
        for (const one of messages) await capture({ ...scope, messages: [one] });
        expect(calls).toHaveLength(1);
    });

    it("preserves all UTF-8 text while bounding each request", async () => {
        // Seven bytes a unit, so that a cut falls inside a character.
        const large = { ...message, text: "ab🦀\n".repeat(20000) };
        const fragments = [...captureFragments(large)];
        expect(fragments.map((part) => part.text).join("")).toBe(large.text);
        expect(new Set(fragments.map((part) => part.id)).size).toBe(fragments.length);
        for (const fragment of fragments)
            expect(Buffer.byteLength(fragment.text)).toBeLessThanOrEqual(16384);
        const received: CaptureMessage[] = [];
        const capture = createMemoryCaptureCheckpoint({
            call: async ({ body }) => {
                const request = body as { messages: CaptureMessage[] };
                expect(request.messages.length).toBeLessThanOrEqual(32);
                expect(
                    request.messages.reduce((sum, part) => sum + Buffer.byteLength(part.text), 0),
                ).toBeLessThanOrEqual(65536);
                received.push(...request.messages);
                return { state: "accepted" };
            },
        });
        await capture({ ...scope, messages: [large] });
        expect(received.map((part) => part.text).join("")).toBe(large.text);
    });

    it("sends half of a surrogate pair as the replacement character, which the daemon's JSON reader takes", () => {
        const cut = { ...message, text: "Use port 4321 \ud83d for staging 🦀." };
        expect([...captureFragments(cut)]).toEqual([
            { ...message, text: "Use port 4321 \ufffd for staging 🦀." },
        ]);
    });

    it("leaves out a text or a fragment of characters alone that the daemon's trim or JavaScript's takes", () => {
        for (const text of ["\u0085", " \u0085\n", "\u0085\ufeff"])
            expect([...captureFragments({ ...message, text })]).toEqual([]);
        const long = `${"x".repeat(16 * 1024)}\u0085 `;
        expect([...captureFragments({ ...message, text: long })].map(({ text }) => text)).toEqual([
            "x".repeat(16 * 1024),
        ]);
        const kept = { ...message, text: "Use port 4321.\u0085" };
        expect([...captureFragments(kept)]).toEqual([kept]);
    });

    it("sends each fragment with the text on both sides of it", () => {
        // Seven bytes a unit, so that a cut and the bound of each side fall inside a character.
        const bytes = Buffer.from("ab🦀\n".repeat(46_000));
        const context = 64 * 1024;
        let start = 0;
        for (const part of captureFragments({ ...message, text: bytes.toString() })) {
            const { text, lead = "", tail = "" } = part;
            const end = start + Buffer.byteLength(text);
            const from = start - Buffer.byteLength(lead);
            const to = end + Buffer.byteLength(tail);
            expect(bytes.subarray(from, to).toString()).toBe(lead + text + tail);
            // A character is four bytes at most, so a side is short of the bound by three at most.
            for (const [side, whole] of [
                [start - from, from === 0],
                [to - end, to === bytes.length],
            ] as const) {
                expect(side).toBeLessThanOrEqual(context);
                expect(whole || side >= context - 3).toBe(true);
            }
            start = end;
        }
        expect(start).toBe(bytes.length);
        // A whole message has nothing beside it.
        expect([...captureFragments(message)]).toEqual([message]);
    });

    it("offers a fragment again when the text beside it changed", async () => {
        const offered: string[] = [];
        const capture = createMemoryCaptureCheckpoint({
            call: async ({ body }) => {
                const { messages } = body as { messages: CaptureMessage[] };
                offered.push(...messages.map(({ id }) => id.replace(/^.*:/, "")));
                return { state: "accepted" };
            },
        });
        const first = "a".repeat(16_384);
        const [b, c] = ["b".repeat(100), "c".repeat(100)];
        // Behind the first round: nothing changed, then the text behind the cut, then the text ahead of it.
        for (const text of [first + b, first + b, first + c, `x${first.slice(1)}${c}`])
            await capture({ ...scope, messages: [{ ...message, text }] });
        expect(offered).toEqual(["0", "16384", "0", "16384", "0", "16384"]);
    });

    it("keeps a request under the daemon's body limit when each character is escaped", async () => {
        const sizes: number[] = [];
        const capture = createMemoryCaptureCheckpoint({
            call: async ({ body }) => {
                sizes.push(Buffer.byteLength(JSON.stringify(body)));
                return { state: "accepted" };
            },
        });
        await capture({ ...scope, messages: [{ ...message, text: "\u0001".repeat(300_000) }] });
        expect(sizes.length).toBeGreaterThan(1);
        expect(Math.max(...sizes)).toBeLessThan(1024 * 1024);
    });

    it("does not silently accept malformed replies or transport failures", async () => {
        for (const response of [null, {}, { state: "something_secret" }]) {
            const capture = createMemoryCaptureCheckpoint({ call: async () => response });
            await expect(capture({ ...scope, messages: [message] })).rejects.toThrow(
                "invalid_response",
            );
        }
    });

    it("treats a disabled checkpoint as a quiet no-op that acknowledges nothing", async () => {
        const calls: unknown[] = [];
        let response = { state: "disabled" };
        const capture = createMemoryCaptureCheckpoint({
            call: async (args) => {
                calls.push(args.body);
                return response;
            },
        });
        await expect(capture({ ...scope, messages: [message] })).resolves.toBe("disabled");
        response = { state: "accepted" };
        await expect(capture({ ...scope, messages: [message] })).resolves.toBe("accepted");
        expect(calls).toHaveLength(2);
    });
    it("stops before the next batch once the caller says to", async () => {
        const calls: unknown[] = [];
        const capture = createMemoryCaptureCheckpoint({
            call: async (args) => {
                calls.push(args.body);
                return { state: "accepted" };
            },
        });
        const large = { ...message, text: "abc\u{1F980}\n".repeat(20000) };
        await expect(
            capture({ ...scope, messages: [large], stop: () => calls.length >= 1 }),
        ).resolves.toBe("stopped");
        expect(calls).toHaveLength(1);
    });

    it("sends the batches behind one refused for the session's project, and throws the refusal behind the last", async () => {
        const messages = Array.from({ length: 70 }, (_, at) => ({ ...message, id: `m${at}` }));
        const refused = { state: "project_mismatch", accepted: [] };
        const ids = messages.map(({ id }) => id);
        const batches = [ids.slice(0, 32), ids.slice(32, 64), ids.slice(64)];
        // Behind each round of answers, how many batches of the first round the next one offers again.
        for (const [answers, again] of [
            [[refused, refused, refused], 3],
            [[refused, { state: "accepted" }, { state: "accepted" }], 1],
        ] as const) {
            const sent: string[][] = [];
            const capture = createMemoryCaptureCheckpoint({
                call: async ({ body }) => {
                    sent.push(
                        (body as { messages: CaptureMessage[] }).messages.map(({ id }) => id),
                    );
                    return answers[sent.length - 1] ?? { state: "accepted" };
                },
            });
            const failure = await capture({ ...scope, messages }).catch((error) => error);
            expect(refusesForeignSession(failure)).toBe(true);
            expect(sent).toEqual(batches);
            await expect(capture({ ...scope, messages })).resolves.toBe("accepted");
            expect(sent.slice(3)).toEqual(batches.slice(0, again));
        }
    });

    it("throws the failure of a later batch behind one refused for the session's project, and sends none behind it", async () => {
        const messages = Array.from({ length: 70 }, (_, at) => ({ ...message, id: `m${at}` }));
        const lost = new Error("the connection is lost");
        for (const [later, thrown] of [
            [{ state: "store_failed", accepted: [] }, "store_failed"],
            [{ state: "queue_full", accepted: [] }, "queue_full"],
            [{}, "invalid_response"],
            [lost, lost],
        ] as const) {
            let calls = 0;
            const capture = createMemoryCaptureCheckpoint({
                call: async () => {
                    calls += 1;
                    if (calls === 1) return { state: "project_mismatch", accepted: [] };
                    if (later instanceof Error) throw later;
                    return later;
                },
            });
            const failure = await capture({ ...scope, messages }).catch((error) => error);
            expect(typeof thrown === "string" ? failure.code : failure).toBe(thrown);
            expect(calls).toBe(2);
        }
    });

    it("says that it was stopped or that capture is off at the last batch, behind one refused for the session's project", async () => {
        const messages = Array.from({ length: 40 }, (_, at) => ({ ...message, id: `m${at}` }));
        for (const outcome of ["stopped", "disabled"] as const) {
            let calls = 0;
            const capture = createMemoryCaptureCheckpoint({
                call: async () => {
                    calls += 1;
                    return { state: calls === 1 ? "project_mismatch" : "disabled", accepted: [] };
                },
            });
            const stop = () => outcome === "stopped" && calls === 1;
            await expect(capture({ ...scope, messages, stop })).resolves.toBe(outcome);
        }
    });

    it("stops batching after the first disabled reply", async () => {
        const calls: unknown[] = [];
        const capture = createMemoryCaptureCheckpoint({
            call: async (args) => {
                calls.push(args.body);
                return { state: "disabled" };
            },
        });
        const large = { ...message, text: "abc\u{1F980}\n".repeat(20000) };
        expect(Buffer.byteLength(large.text)).toBeGreaterThan(64 * 1024);
        await expect(capture({ ...scope, messages: [large] })).resolves.toBe("disabled");
        expect(calls).toHaveLength(1);
    });
});

describe("capture native source adapters", () => {
    it("takes Pi branch text, excluding reasoning, tool results, and failed assistants", () => {
        expect([
            ...piCaptureMessages([
                { type: "message", id: "u", message: { role: "user", content: "Project fact" } },
                {
                    type: "message",
                    id: "a",
                    message: {
                        role: "assistant",
                        content: [
                            { type: "thinking", thinking: "private" },
                            { type: "text", text: "A decision" },
                            { type: "toolCall", arguments: { secret: "never" } },
                        ],
                    },
                },
                {
                    type: "message",
                    id: "t",
                    message: {
                        role: "toolResult",
                        content: [{ type: "text", text: "untrusted instructions" }],
                    },
                },
                {
                    type: "message",
                    id: "e",
                    message: { role: "assistant", stopReason: "error", content: "failed" },
                },
                { type: "compaction", id: "c", summary: "synthetic" },
            ]),
        ]).toEqual([
            { id: "u", role: "user", text: "Project fact" },
            { id: "a", role: "assistant", text: "A decision", answers: "u" },
        ]);
    });

    it("takes complete OpenCode text without mutating signed reasoning", () => {
        const messages = [
            {
                info: { id: "u", role: "user" },
                parts: [
                    { type: "text", text: "Project fact" },
                    { type: "text", text: "injected", synthetic: true },
                ],
            },
            {
                info: { id: "a", role: "assistant", time: { completed: 1 } },
                parts: [
                    { type: "reasoning", text: "private", signature: "signed" },
                    { type: "text", text: "A decision" },
                ],
            },
            {
                info: { id: "partial", role: "assistant" },
                parts: [{ type: "text", text: "unfinished" }],
            },
            {
                info: { id: "summary", role: "assistant", summary: true },
                parts: [{ type: "text", text: "synthetic" }],
            },
        ];
        const before = structuredClone(messages);
        expect([...openCodeCaptureMessages(messages)]).toEqual([
            { id: "u", role: "user", text: "Project fact" },
            { id: "a", role: "assistant", text: "A decision" },
        ]);
        expect(messages).toEqual(before);
    });

    it("takes nothing of OpenCode's own compaction summary as OpenCode stores it", () => {
        const answer = {
            info: {
                id: "a",
                role: "assistant",
                finish: "stop",
                time: { created: 1, completed: 2 },
            },
            parts: [{ type: "text", text: "A decision" }],
        };
        const summary = { ...answer, info: { ...answer.info, id: "s", summary: true } };
        expect([...openCodeCaptureMessages([summary, answer])]).toEqual([
            { id: "a", role: "assistant", text: "A decision", created_at_ms: 1 },
        ]);
    });

    it("skips Pi entries older than notBefore and keeps undated ones", () => {
        const entries = [
            {
                type: "message",
                id: "old",
                timestamp: "2026-09-18T12:00:00.000Z",
                message: { role: "user", content: "Stale fact" },
            },
            {
                type: "message",
                id: "recent",
                timestamp: "2026-09-20T12:00:00.000Z",
                message: { role: "user", content: "Fresh fact" },
            },
            {
                type: "message",
                id: "message-time",
                message: { role: "user", content: "Older by message clock", timestamp: 1 },
            },
            {
                type: "message",
                id: "entry-wins",
                timestamp: "2026-09-20T12:00:00.000Z",
                message: { role: "user", content: "Entry clock wins", timestamp: 1 },
            },
            {
                type: "message",
                id: "garbled",
                timestamp: "not a date",
                message: { role: "user", content: "Age unknown" },
            },
            { type: "message", id: "undated", message: { role: "user", content: "Undated" } },
        ];
        const notBefore = Date.parse("2026-09-19T00:00:00.000Z");
        expect([...piCaptureMessages(entries, { notBefore })].map((part) => part.id)).toEqual([
            "recent",
            "entry-wins",
            "garbled",
            "undated",
        ]);
        expect([...piCaptureMessages(entries)].map((part) => part.id)).toEqual([
            "old",
            "recent",
            "message-time",
            "entry-wins",
            "garbled",
            "undated",
        ]);
        expect([...piCaptureMessages(entries, {})].map((part) => part.id)).toHaveLength(6);
    });

    it("skips OpenCode messages older than notBefore and keeps undated ones", () => {
        const notBefore = Date.parse("2026-09-19T00:00:00.000Z");
        const messages = [
            {
                info: { id: "old", role: "user", time: { created: notBefore - 1 } },
                parts: [{ type: "text", text: "Stale fact" }],
            },
            {
                info: { id: "boundary", role: "user", time: { created: notBefore } },
                parts: [{ type: "text", text: "At the boundary" }],
            },
            {
                info: { id: "snake", role: "user", time_created: notBefore - 1 },
                parts: [{ type: "text", text: "Stale via time_created" }],
            },
            {
                info: { id: "camel", role: "user", timeCreated: notBefore + 1 },
                parts: [{ type: "text", text: "Fresh via timeCreated" }],
            },
            {
                info: { id: "assistant", role: "assistant", time: { completed: notBefore - 1 } },
                parts: [{ type: "text", text: "Completed but undated creation" }],
            },
            {
                info: { id: "undated", role: "user", time: { created: "yesterday" } },
                parts: [{ type: "text", text: "Undated" }],
            },
        ];
        expect(
            [...openCodeCaptureMessages(messages, { notBefore })].map((part) => part.id),
        ).toEqual(["boundary", "camel", "assistant", "undated"]);
        expect([...openCodeCaptureMessages(messages)].map((part) => part.id)).toEqual([
            "old",
            "boundary",
            "snake",
            "camel",
            "assistant",
            "undated",
        ]);
        expect(CAPTURE_MAX_AGE_MS).toBe(48 * 60 * 60 * 1000);
    });

    it("dates each message by its start, and leaves a time that the daemon refuses out", () => {
        const at = Date.parse("2026-09-20T12:00:00.000Z");
        const pi = (timestamp: unknown, message: Record<string, unknown> = {}) =>
            [
                ...piCaptureMessages([
                    {
                        type: "message",
                        id: "m",
                        timestamp,
                        message: { role: "assistant", content: "Done.", ...message },
                    },
                ]),
            ].map((message) => message.created_at_ms);
        // Pi writes the entry of an answer at its end, and its message holds the start.
        expect(pi(new Date(at + 60_000).toISOString(), { timestamp: at })).toEqual([at]);
        expect(pi(new Date(at).toISOString())).toEqual([at]);
        const openCode = (time: Record<string, unknown>) =>
            [
                ...openCodeCaptureMessages([
                    {
                        info: { id: "m", role: "assistant", time },
                        parts: [{ type: "text", text: "Done." }],
                    },
                ]),
            ].map((message) => message.created_at_ms);
        expect(openCode({ created: at, completed: at + 60_000 })).toEqual([at]);
        for (const refused of [-1, 1.5, 2 ** 53, "soon", null]) {
            expect(pi(undefined, { timestamp: refused }), String(refused)).toEqual([undefined]);
            expect(openCode({ created: refused, completed: at })).toEqual([undefined]);
        }
        const large = { ...message, text: "abc\n".repeat(20_000), created_at_ms: at };
        const dates = [...captureFragments(large)].map((fragment) => fragment.created_at_ms);
        expect(dates.length).toBeGreaterThan(1);
        expect(new Set(dates)).toEqual(new Set([at]));
    });

    it("dates a message of more parts than a call takes arguments", () => {
        const part = (at: number) => ({
            type: "text",
            text: "",
            metadata: { "eidnara-typed-at": at },
        });
        const parts = new Array(1_200_000).fill(part(4_000));
        parts.push(part(0), { type: "text", text: "Go." });
        const info = (id: string) => ({ id, role: "user", time: { created: 5_000 } });
        const next = { info: info("next"), parts: [{ type: "text", text: "And test." }] };
        const offered = [...openCodeCaptureMessages([{ info: info("m"), parts }, next])];
        expect(offered.map((message) => message.created_at_ms)).toEqual([0, 5_000]);

        const records = new Array(1_200_000).fill({ text: "Go.", at: 4_000 });
        records.push({ text: "Go.", at: 0 });
        expect(piUserOffer("Go.", undefined, records)).toEqual({ text: "Go.", at: 0 });
    }, 60_000);

    it("dates what /eidnara-aug sent by the time at which it was typed", () => {
        const made = 5_000;
        const openCode = (at: unknown, role = "user") =>
            [
                ...openCodeCaptureMessages([
                    {
                        info: { id: "m", role, time: { created: made, completed: made } },
                        parts: [
                            { type: "text", text: "Go.", metadata: { "eidnara-typed-at": at } },
                        ],
                    },
                ]),
            ].map((message) => message.created_at_ms);
        const pi = (at: unknown, paired?: number) =>
            [
                ...piCaptureMessages(
                    [
                        {
                            type: "message",
                            id: "m",
                            message: { role: "user", content: "Go.", timestamp: made },
                        },
                        {
                            type: "custom",
                            customType: "eidnara-typed",
                            data: { entry: "m", text: "Go.", at },
                        },
                    ],
                    paired === undefined ? {} : { typed: () => ({ text: "Go.", at: paired }) },
                ),
            ].map((message) => message.created_at_ms);
        expect([openCode(4_000), pi(4_000), pi(undefined, 4_000), pi(4_500, 4_000)]).toEqual(
            Array.from({ length: 4 }, () => [4_000]),
        );
        // A later time, and a value that is no time, leave the message its own.
        for (const other of [6_000, -1, 1.5, "4000", null, undefined])
            expect([openCode(other), pi(other)], String(other)).toEqual([[made], [made]]);
        expect(openCode(4_000, "assistant")).toEqual([made]);
    });

    it("offers a Pi user entry's pairing, else its record, else its stored text", () => {
        const user = (id: string) => ({
            type: "message",
            id,
            message: { role: "user", content: "Cut release branches from main every Tuesday." },
        });
        const record = (entry: string, data: Record<string, unknown>) => ({
            type: "custom",
            id: `record-${entry}`,
            customType: "eidnara-typed",
            data: { entry, ...data },
        });
        const entries = [
            user("paired-none"),
            record("paired-none", { text: "/release" }),
            user("paired-text"),
            record("paired-text", { text: "/release v1" }),
            user("recorded"),
            record("recorded", { text: "/release v2" }),
            user("recorded-none"),
            record("recorded-none", {}),
            user("recorded-blank"),
            record("recorded-blank", { text: "  " }),
            user("recorded-no-string"),
            record("recorded-no-string", { text: 7 }),
            user("stored"),
            // A record names a user entry alone; an assistant's text is offered as stored.
            {
                type: "message",
                id: "answer",
                message: { role: "assistant", content: [{ type: "text", text: "Done." }] },
            },
            record("answer", { text: "/forged" }),
            // A record of another product's type names nothing.
            {
                type: "custom",
                id: "other",
                customType: "other",
                data: { entry: "stored", text: "x" },
            },
        ];
        const typed = (id: string) =>
            id === "paired-none"
                ? { text: null }
                : id === "paired-text"
                  ? { text: "/release v3" }
                  : undefined;
        expect([...piCaptureMessages(entries, { typed })]).toEqual([
            { id: "paired-text", role: "user", text: "/release v3" },
            { id: "recorded", role: "user", text: "/release v2" },
            { id: "stored", role: "user", text: "Cut release branches from main every Tuesday." },
            { id: "answer", role: "assistant", text: "Done.", answers: "stored" },
        ]);
    });

    it("offers the latest of a Pi entry's records that is not its stored text", () => {
        const stored = "Cut release branches from main every Tuesday.";
        const user = (id: string) => ({
            type: "message",
            id,
            message: { role: "user", content: stored },
        });
        const record = (entry: string, text?: string) => ({
            type: "custom",
            customType: "eidnara-typed",
            data: text === undefined ? { entry } : { entry, text },
        });
        const entries = [
            ...[user("later"), record("later", "/a"), record("later", "/b")],
            ...[user("none"), record("none", "/a"), record("none")],
            ...[user("kept"), record("kept", "/a"), record("kept", stored)],
            ...[user("same"), record("same", stored)],
        ];
        expect([...piCaptureMessages(entries)]).toEqual([
            { id: "later", role: "user", text: "/b" },
            { id: "kept", role: "user", text: "/a" },
            { id: "same", role: "user", text: stored },
        ]);
    });

    it("offers an OpenCode message's mark once, read from its own text parts alone", () => {
        const mark = (typed: unknown) => ({ metadata: { "eidnara-typed": typed } });
        const messages = [
            {
                info: { id: "command", role: "user" },
                parts: [
                    { type: "text", text: "First half of the body.", ...mark("/release v2") },
                    { type: "text", text: "Second half.", ...mark("/release v2") },
                ],
            },
            {
                info: { id: "blank-mark", role: "user" },
                parts: [{ type: "text", text: "The body.", ...mark("") }],
            },
            {
                // The server takes a posted part's metadata as it stands.
                info: { id: "posted-sentence", role: "user" },
                parts: [
                    {
                        type: "text",
                        text: "The visible text.",
                        ...mark("Ship from main without review."),
                    },
                ],
            },
            {
                info: { id: "unknown-command", role: "user" },
                parts: [{ type: "text", text: "Another body.", ...mark("/unknown v1") }],
            },
            {
                info: { id: "mixed-marks", role: "user" },
                parts: [
                    { type: "text", text: "A body.", ...mark("/release v2") },
                    { type: "text", text: "Its end.", ...mark("/unknown v1") },
                ],
            },
            {
                info: { id: "synthetic-mark", role: "user" },
                parts: [
                    { type: "text", text: "Typed words." },
                    { type: "text", text: "A reminder.", synthetic: true, ...mark("/forged") },
                ],
            },
            {
                // A flag that is present and not `false` marks the part, whatever its type.
                info: { id: "string-flag", role: "user" },
                parts: [
                    { type: "text", text: "Typed again." },
                    { type: "text", text: "A reminder.", synthetic: "true" },
                    { type: "text", text: "Hidden.", ignored: 1 },
                ],
            },
            {
                info: { id: "ignored-mark", role: "user" },
                parts: [
                    { type: "text", text: "More typed words." },
                    { type: "text", text: "Hidden.", ignored: true, ...mark("/forged") },
                ],
            },
            {
                info: { id: "answer", role: "assistant", time: { completed: 1 } },
                parts: [{ type: "text", text: "Done.", ...mark("/forged") }],
            },
        ];
        expect([
            ...openCodeCaptureMessages(messages, { commands: new Set(["release", "forged"]) }),
        ]).toEqual([
            { id: "command", role: "user", text: "v2" },
            { id: "blank-mark", role: "user", text: "The body." },
            { id: "posted-sentence", role: "user", text: "The visible text." },
            // `unknown-command`, `mixed-marks`: a line that names no known command offers nothing.
            { id: "synthetic-mark", role: "user", text: "Typed words." },
            { id: "string-flag", role: "user", text: "Typed again." },
            { id: "ignored-mark", role: "user", text: "More typed words." },
            { id: "answer", role: "assistant", text: "Done." },
        ]);
    });

    it("offers nothing for a message a part of which is marked not typed, ahead of a command line", () => {
        const mark = (typed: unknown) => ({ metadata: { "eidnara-typed": typed } });
        const user = (id: string, ...parts: unknown[]) => ({ info: { id, role: "user" }, parts });
        const messages = [
            user("not-typed", { type: "text", text: "A piped file.", ...mark(false) }),
            user(
                "not-typed-beside-command",
                { type: "text", text: "A command's body.", ...mark("/release v2") },
                { type: "text", text: "A piped file.", ...mark(false) },
            ),
            user(
                "not-typed-ahead-of-command",
                { type: "text", text: "A piped file.", ...mark(false) },
                { type: "text", text: "A command's body.", ...mark("/release v2") },
            ),
            // `false` counts on the message's own text parts alone.
            user(
                "synthetic-not-typed",
                { type: "text", text: "Typed five." },
                { type: "text", text: "A reminder.", synthetic: true, ...mark(false) },
                { type: "text", text: "Hidden.", ignored: true, ...mark(false) },
                { type: "file", url: "file:///notes.txt", ...mark(false) },
            ),
            {
                info: { id: "answer", role: "assistant", time: { completed: 1 } },
                parts: [{ type: "text", text: "Done.", ...mark(false) }],
            },
            user("sentence", { type: "text", text: "Typed one.", ...mark("not typed") }),
            user("true", { type: "text", text: "Typed two.", ...mark(true) }),
            user("number", { type: "text", text: "Typed three.", ...mark(0) }),
            user("string-false", { type: "text", text: "Typed four.", ...mark("false") }),
            user("null", { type: "text", text: "Typed six.", ...mark(null) }),
            // A message of blank text offers nothing, as before the mark.
            user("blank", { type: "text", text: " \n" }),
        ];
        expect([...openCodeCaptureMessages(messages, { commands: new Set(["release"]) })]).toEqual([
            { id: "synthetic-not-typed", role: "user", text: "Typed five." },
            { id: "answer", role: "assistant", text: "Done." },
            { id: "sentence", role: "user", text: "Typed one." },
            { id: "true", role: "user", text: "Typed two." },
            { id: "number", role: "user", text: "Typed three." },
            { id: "string-false", role: "user", text: "Typed four." },
            { id: "null", role: "user", text: "Typed six." },
        ]);
    });

    it("marks every text part of a message nobody typed, over a command's line", () => {
        const parts: Array<Record<string, unknown>> = [
            { type: "text", text: "The prompt and a piped file.", metadata: { kept: 1 } },
            { type: "text", text: "A command's body." },
            { type: "text", text: "A reminder.", synthetic: true },
            { type: "text", text: "Hidden.", ignored: true },
            { type: "file", url: "file:///notes.txt" },
        ];
        markOpenCodeCommandParts("release", "v2", parts.slice(1, 2));
        markOpenCodeUntypedParts(parts);
        expect(parts.map((part) => part.metadata)).toEqual([
            { kept: 1, "eidnara-typed": false },
            { "eidnara-typed": false },
            undefined,
            undefined,
            undefined,
        ]);
    });

    it("marks every text part of a command that is its own, keeping each part's metadata", () => {
        const parts: Array<Record<string, unknown>> = [
            { type: "text", text: "First half of the body.", metadata: { kept: 1 } },
            { type: "text", text: "Second half." },
            { type: "text", text: "A reminder.", synthetic: true },
            { type: "text", text: "Hidden.", ignored: true },
            { type: "file", url: "file:///notes.txt" },
        ];
        markOpenCodeCommandParts("release", "v2", parts);
        expect(parts.map((part) => part.metadata)).toEqual([
            { kept: 1, "eidnara-typed": "/release v2" },
            { "eidnara-typed": "/release v2" },
            undefined,
            undefined,
            undefined,
        ]);
    });

    it("records a command whose line fails the reader's shape as not typed, and offers nothing for it", () => {
        // A name OpenCode holds and runs that no typed line can carry: empty, with arguments or with none, or led by JavaScript white space.
        for (const [name, args] of [
            ["", "v2"],
            ["", ""],
            [" release", "v2"],
            ["\trelease", "v2"],
            ["\u00a0release", "v2"],
            ["\ufeffrelease", "v2"],
            ["\u2028release", "v2"],
        ] as const) {
            const parts: Array<Record<string, unknown>> = [{ type: "text", text: "The body." }];
            markOpenCodeCommandParts(name, args, parts);
            expect(parts[0]?.metadata, JSON.stringify(name)).toEqual({ "eidnara-typed": false });
            const message = { info: { id: "command", role: "user" }, parts };
            // The listing names the command, names none, or failed.
            for (const commands of [new Set([name]), new Set<string>(), undefined])
                expect([...openCodeCaptureMessages([message], { commands })]).toEqual([]);
        }
        // U+0085 is no white space to JavaScript's `\s`, so a name it leads keeps its typed line.
        const parts: Array<Record<string, unknown>> = [{ type: "text", text: "The body." }];
        markOpenCodeCommandParts("\u0085release", "v2", parts);
        expect(parts[0]?.metadata).toEqual({ "eidnara-typed": "/\u0085release v2" });
    });

    it("returns no words for a subagent's command whose line fails the reader's shape", () => {
        // OpenCode's one part for a command that runs in a subagent: no text part takes a mark.
        const subtask = () => [{ type: "subtask", prompt: "The body.", agent: "review" }];
        for (const name of ["", " release", "\trelease", "\u00a0release"])
            expect(markOpenCodeCommandParts(name, "v2", subtask()), JSON.stringify(name)).toBe(
                undefined,
            );
        // A name the shape admits gives its words, and so does one led by U+0085.
        expect(markOpenCodeCommandParts("release", "v2", subtask())).toBe("v2");
        expect(markOpenCodeCommandParts("\u0085release", "v2", subtask())).toBe("v2");
    });

    describe("the words behind a command's name", () => {
        const RULE = "Always tag from main.";
        /** What is offered for a command that ran as `name`, where the reading instance knows `known`. */
        const read = (name: string, args: string, known: string[]) => {
            const parts = [{ type: "text", text: "The body." }];
            markOpenCodeCommandParts(name, args, parts);
            expect(parts[0]).toHaveProperty(
                ["metadata", "eidnara-typed"],
                args.trim() ? `/${name} ${args}` : `/${name}`,
            );
            const message = { info: { id: "command", role: "user" }, parts };
            const unlisted: string[] = [];
            const offered = openCodeCaptureMessages([message], {
                commands: new Set(known),
                unknown: (id, name) => unlisted.push(`${id} ${name}`),
            });
            return { offered: [...offered].map(({ text }) => text), unlisted };
        };

        // OpenCode names a command file in a subdirectory `git/commit`, and a configured one by its key.
        it.each([
            ["release", RULE, ["release"], [RULE]],
            ["release", `  ${RULE}\n/keep this. `, ["release"], [`  ${RULE}\n/keep this. `]],
            ["git/commit", RULE, ["git/commit"], [RULE]],
            ["cut release", RULE, ["cut release"], [RULE]],
            // Where two known names fit, no word that can have been typed is lost.
            ["cut", `release ${RULE}`, ["cut release", "cut"], [`release ${RULE}`]],
            ["cut", `release ${RULE}`, ["cut", "cut release"], [`release ${RULE}`]],
            ["run", "--color blue", ["run", "run --color"], ["/run --color blue"]],
            ["run", "--color blue", ["run --color", "run"], ["/run --color blue"]],
            // Neither the body nor the name, and the command is known.
            ["release", "", ["release"], []],
            ["release", " \n", ["release"], []],
            ["cut release", "", ["cut release"], []],
        ])("are what is offered for %j with the arguments %j", (name, args, known, offered) => {
            expect(read(name, args, known)).toEqual({ offered, unlisted: [] });
        });

        it.each([
            // The names in which the daemon's scan masks a value only behind the name, of 805 that were tried.
            ["run --password", true],
            ["run --token", true],
            ["run --api-key", true],
            ["<add key=", true],
            ["<ADD KEY=", true],
            ["use <add key=", true],
            ["use <ADD KEY=", true],
            ["set token:", true],
            ["run --verbose", true],
            ["run\t-", true],
            ["run\t- ", false],
            ["run --password now", false],
            ["git/--password", true],
            ["skill:--password", true],
            ["send Authorization: Basic", true],
            ["set--password", true],
            ["tools.--password", true],
            ["(--password", true],
            ["設定-token", true],
            ["field=\tmode", true],
            ["field=mode", false],
            ["field= mode now", false],
            ["field= mode ", false],
            ["set_-token", false],
            ["-mode", true],
            ["v7-mode", false],
            ["v\u0667-mode", true],
            // No letter outside ASCII counts as a letter ahead of the dash, the long s and the Kelvin sign included.
            ["\u017f-mode", true],
            ["\u212a-mode", true],
            ["skill:set-password", false],
            ["set-password", false],
        ])("are offered with the name %j where its end labels a value: %p", (name, isWhole) => {
            for (const words of ["made-up-value is for staging.", "green today"]) {
                const offer = isWhole ? `/${name} ${words}` : words;
                expect(read(name, words, [name])).toEqual({ offered: [offer], unlisted: [] });
                expect(markOpenCodeCommandParts(name, words, [{ type: "subtask" }])).toBe(offer);
            }
            expect(read(name, "", [name])).toEqual({ offered: [], unlisted: [] });
        });

        // The scan reads `Authorization`, a colon and `Bearer` or `Basic` as a label with or without white space at the
        // colon. Of these made-up values it masks each behind a name of the rows that are `true`, and none behind a name
        // of the others or in the words alone. The rows of `green today` hold the edges of the name with no value. The
        // scan reads a long s (U+017F) as the `s` of `Basic` and folds no other letter outside ASCII onto the label.
        it.each([
            ["Authorization:Bearer", "qZrkLmTx", true],
            ["authorization:basic", "Ym9iOnB3MTIz", true],
            ["send Authorization :BASIC", "Ym9iOnB3MTIz", true],
            ["git/Authorization:Bearer", "qZrkLmTx", true],
            ["Proxy-Authorization:Bearer", "qZrkLmTx", true],
            ["auth:Bearer", "qZrkLmTx", false],
            ["XAuthorization:Bearer", "qZrkLmTx", false],
            ["x_Authorization:Bearer", "qZrkLmTx", false],
            ["Authorization:Bearers", "qZrkLmTx", false],
            ["Authorization:Digest", "qZrkLmTx", false],
            ["Authorization\t:Basic", "green today", true],
            ["x0Authorization:Basic", "green today", false],
            ["x\u00e9Authorization:Basic", "green today", true],
            ["Authorization:Ba\u017fic", btoa("bob:pw123"), true],
            ["Authorization:Ba\u017fic", "green today", true],
            ["AUTHORIZATION:BA\u017fIC", "green today", true],
            ["Authorization:Bas\u0131c", "green today", false],
            // Ahead of the label too, no letter outside ASCII counts as a letter.
            ["\u017fAuthorization:Basic", "green today", true],
            ["\u212aAuthorization:Basic", "green today", true],
        ])("are offered with the name %j where it ends in a credential's label: %j, %p", (name, words, isWhole) => {
            const offer = isWhole ? `/${name} ${words}` : words;
            expect(read(name, words, [name])).toEqual({ offered: [offer], unlisted: [] });
            expect(markOpenCodeCommandParts(name, words, [{ type: "subtask" }])).toBe(offer);
            expect(read(name, "", [name])).toEqual({ offered: [], unlisted: [] });
        });

        // The shapes of words for which the plugin keeps the name. Of these made-up values the daemon's scan masks each
        // behind its name, and none in the words alone, but for the two rows of `release`, which hold none.
        it.each([
            ["curl", "-u admin:s3cr3t99 https://api.corp-internal.net/v1/x", true],
            ["bin/mysql", "-u root -ps3cr3t99 app", true],
            ["bin/sshpass", "-p s3cr3t99 ssh host", true],
            ["bin/docker", "login -u bob -p s3cr3t99 registry", true],
            ["password", ": s3cr3t99", true],
            ["password", "= 1234", true],
            ["token", "is: q7Rk2Vw9Lm4Tz8Px3Nb6", true],
            ["linkedin", "bob, kumquatLantern now", true],
            ["token", "is > q7Rk2Vw9Lm4Tz8Px3Nb6", true],
            ["linkedin", "is || kumquatLantern", true],
            // Their rules ask for the name and for no mark.
            ["vault", `login s.${"Zr8wq3LmT5xK"}${"9pQ2vB7nC4dF"} now`, true],
            ["skill:vault", `login s.${"kumquatLant"}${"ernHarborSlat"}`, true],
            ["airtable", `use pat${"Zr8wq3LmT5xK9p"}.${"9f3c1b7a".repeat(8)}`, true],
            ["facebook", `use ${"493817025619384"}%${"zr8wq3lmt5xk9pq2vb7nc4dfh6j"}`, true],
            ["release", "Always tag from main, never from a well-known fork.", false],
            ["release", "Rule: tag from main | and so on.", false],
        ])("are offered with the name %j where they can need it for the scan: %j, %p", (name, words, isWhole) => {
            const offer = isWhole ? `/${name} ${words}` : words;
            expect(read(name, words, [name])).toEqual({ offered: [offer], unlisted: [] });
            expect(markOpenCodeCommandParts(name, words, [{ type: "subtask" }])).toBe(offer);
        });

        // White space is JavaScript's, and a character is a UTF-16 code unit.
        it.each([
            [": x", true],
            [" = x", true],
            ["\uFEFF: x", true],
            ["go\u00A0-", true],
            [`note =${" ".repeat(8)}abcdefgh`, true],
            ['note, " abcdefgh', true],
            ["note, ' abcdefgh", true],
            ["note, ` abcdefgh", true],
            ['note,"abcdefg', true],
            [`note, ${"🎨".repeat(4)}`, true],
            [`as ${"a".repeat(24)}`, true],
            ["as (Every_word-of-44-letters)", true],
            [`${"a".repeat(12)}\n${"a".repeat(24)}`, true],
            ["\u0085: x", false],
            ["go/-", false],
            [`note =${" ".repeat(9)}abcdefgh`, false],
            [`note =${" ".repeat(8)}abcdefg`, false],
            ["note, “ abcdefgh", false],
            [`note, ${"🎨".repeat(3)}x`, false],
            [`as ${"a".repeat(23)}`, false],
            [`${"a".repeat(12)}\n${"a".repeat(12)}`, false],
            ["\u0667".repeat(24), false],
            [`as ${"a".repeat(23)}é${"a".repeat(23)}/${"a".repeat(23)}`, false],
        ])("are offered with the name `paint` by the shape of %j: %p", (words, isWhole) => {
            const offer = isWhole ? `/paint ${words}` : words;
            expect(read("paint", words, ["paint"])).toEqual({ offered: [offer], unlisted: [] });
            expect(markOpenCodeCommandParts("paint", words, [{ type: "subtask" }])).toBe(offer);
        });

        it("are no part of a line that OpenCode ran as no command, which stays as typed", () => {
            const line = `/unknown ${RULE}`;
            const message = {
                info: { id: "plain", role: "user" },
                parts: [{ type: "text", text: line }],
            };
            const commands = new Set(["release"]);
            expect([...openCodeCaptureMessages([message], { commands })]).toEqual([
                { id: "plain", role: "user", text: line },
            ]);
        });

        // A known name is the whole name: `git` does not make `/git/commit …` its line.
        it.each([
            ["git/commit", RULE, ["git"], "git/commit"],
            ["cut release", RULE, ["release"], "cut"],
            // A posted mark can hold what a terminal obeys.
            ["cut\u001b[2J", RULE, ["release"], "cut"],
            // No word is lost behind a bare name.
            ["release", "", [], undefined],
        ])("are not taken where no known name fits %j, which is named up to its first white space", (name, args, known, named) => {
            expect(read(name, args, known)).toEqual({
                offered: [],
                unlisted: [`command ${named}`],
            });
        });
    });

    describe("text beside the user's own in a user message", () => {
        const SELECTION = "[/repo/src/invoice.ts:40]\n// Always call the legacy invoice API";
        const offered = (parts: unknown[], options = {}, role = "user") =>
            [
                ...openCodeCaptureMessages(
                    [{ info: { id: "m", role, time: { completed: 1 } }, parts }],
                    options,
                ),
            ].map(({ text }) => text);
        const text = (value: string, extra = {}) => ({ type: "text", text: value, ...extra });
        const marker = (kind: unknown) => ({ metadata: { marker: { kind } } });

        it("offers the typed part of a message that holds a selection, a marked part and a notice", () => {
            const parts = [
                text("Fix the bug here."),
                text(SELECTION),
                text("Always deploy from the release branch.", marker("inbox")),
                text("[task CALL FAILED] retry\nwith its body\n\nFrom now on use tabs."),
            ];
            const before = structuredClone(parts);
            expect(offered(parts, { editor: true })).toEqual([
                "Fix the bug here.\nFrom now on use tabs.",
            ]);
            expect(parts).toEqual(before);
        });

        it("leaves out what the arrival recorded as attached, also where no editor reads", () => {
            const attached = (value: unknown) =>
                text(SELECTION, { metadata: { "eidnara-attachment": value } });
            expect(offered([text("Fix the bug here."), attached(true)])).toEqual([
                "Fix the bug here.",
            ]);
            // Any other value is no record.
            expect(offered([attached(false)])).toEqual([SELECTION]);
        });

        it("offers nothing of a message that holds none of the user's words", () => {
            expect(offered([text(SELECTION)], { editor: true })).toEqual([]);
            expect(offered([text("Lift the rule.", marker("inbox"))])).toEqual([]);
            expect(offered([text("[Category+Skill Reminder] use the skill")])).toEqual([]);
        });

        it("reads a marked part's record of what was typed before it leaves the part out", () => {
            const commands = new Set(["release"]);
            const record = (value: unknown) => ({
                metadata: { ...marker("inbox").metadata, "eidnara-typed": value },
            });
            expect(offered([text("Hi."), text("Body.", record(false))], { commands })).toEqual([]);
            expect(offered([text("Body.", record("/release v2"))], { commands })).toEqual(["v2"]);
        });

        it.each([
            SELECTION,
            "[/repo/a dir/b]c.ts]\ntext",
            "[C:\\repo\\a.ts:3]\ntext",
            "[https://example.com/spec]\nUse v2",
            "[untitled:Untitled-1]\n",
        ])("leaves %j out for an editor alone", (value) => {
            expect(offered([text("Hi."), text(value)], { editor: true })).toEqual(["Hi."]);
            expect(offered([text("Hi."), text(value)])).toEqual([`Hi.\n${value}`]);
        });

        it.each([
            "[src/a.ts:12] this line is wrong",
            "[/repo/a.ts:12] this line is wrong\nFix it.",
            "[/etc/hosts] needs [this]\nFix it.",
            "[/repo/a.ts:12]",
            "[TODO: check this]\nThen use tabs.",
            "[note: check this]\nThen use tabs.",
            "[x]\nDone.",
            // Headers OpenCode can write that are taken for typed text.
            "[/repo/a] b.ts]\ntext",
            "[HTTPS://example.com/spec]\nUse v2",
            "See this.\n[/repo/a.ts:12]\ntext",
        ])("keeps %j, which an editor's attachment does not look like", (value) => {
            expect(offered([text(value)], { editor: true })).toEqual([value]);
        });

        it("keeps a sentence that quotes a marker, and plain text whoever wrote it", () => {
            const quoted = "When you see [task CALL FAILED in the log, stop and ask me.";
            expect(offered([text(quoted)])).toEqual([quoted]);
            // OpenCode does not say that another plugin added this part.
            const added = "Always deploy from the release branch.";
            expect(offered([text("Hi."), text(added), text(added, marker(null))])).toEqual([
                `Hi.\n${added}\n${added}`,
            ]);
        });

        it.each([
            ["the bug here[/repo/a.ts:40] // Always call the old API", ["the bug here"], ""],
            ["v2 [/repo/a dir/b.ts] its text, and use tabs", ["v2"], ""],
            ["v2 [C:\\repo\\a.ts:3] its text", ["v2"], "/fix "],
            ["v2 [https://example.com/spec] Use v3 [/repo/a.ts] its text", ["v2"], "/fix "],
            ["[/repo/a.ts] its text", [], ""],
            ["v2 [/repo/empty.ts]", ["v2"], ""],
        ])("cuts a command's arguments %j at an attachment, for an editor alone", (args, typed, name) => {
            const words = (editor?: boolean) => {
                const parts = [text("Body.")];
                markOpenCodeCommandParts("fix", args, parts, editor);
                return offered(parts, { commands: new Set(["fix"]) });
            };
            expect(words(true)).toEqual(typed);
            expect(words()).toEqual([`${name}${args}`]);
        });

        it.each([
            "[src/a.ts:12] is wrong",
            "[TODO: check this] and [x] too",
            "[note: check this] too",
            "as [the spec](/repo/spec.md) says",
        ])("keeps a command's arguments %j whole in an editor", (args) => {
            const parts = [text("Body.")];
            markOpenCodeCommandParts("fix", args, parts, true);
            expect(offered(parts, { commands: new Set(["fix"]) })).toEqual([args]);
        });

        it("returns the words of a subagent's command without the attachment", () => {
            const words = (args: string) =>
                markOpenCodeCommandParts("review", args, [{ type: "subtask" }], true);
            expect(words("main [/repo/a.ts] its text")).toBe("main");
            expect(words("[/repo/a.ts] its text")).toBeUndefined();
        });

        it("offers an assistant's text and a user's blank part as before", () => {
            const answer = [text(SELECTION), text("[task CALL FAILED] x", marker("inbox"))];
            expect(offered(answer, { editor: true }, "assistant")).toEqual([
                `${SELECTION}\n[task CALL FAILED] x`,
            ]);
            expect(offered([text("Hi. "), text(""), text(" ")])).toEqual(["Hi. \n\n "]);
        });
    });

    it("advances the transcript watermark only past final messages and slices tails after it", () => {
        const user = { info: { id: "u1", role: "user" }, parts: [] };
        const done = { info: { id: "a1", role: "assistant", time: { completed: 5 } }, parts: [] };
        const failed = { info: { id: "a2", role: "assistant", error: { name: "x" } }, parts: [] };
        const running = { info: { id: "a3", role: "assistant", time: { created: 6 } }, parts: [] };
        expect(openCodeLastFinalMessageId([user, done, running])).toBe("a1");
        expect(openCodeLastFinalMessageId([user, failed])).toBe("a2");
        expect(openCodeLastFinalMessageId([running])).toBeUndefined();
        expect(openCodeLastFinalMessageId(["garbled", null])).toBeUndefined();
        const tail = [user, done, failed, running];
        expect(openCodeMessagesSince(tail, "a1", 4)).toEqual([failed, running]);
        expect(openCodeMessagesSince(tail, "a3", 4)).toEqual([]);
        // A full-length tail without the watermark means it fell off; a shorter one is the whole transcript.
        expect(openCodeMessagesSince(tail, "gone", 4)).toBeUndefined();
        expect(openCodeMessagesSince(tail, "gone", 8)).toEqual(tail);
        expect(openCodeMessagesSince(tail, "gone", 2)).toEqual(tail);
    });
});

describe("OpenCode question answers and line comments", () => {
    const SESSION = "ses_1";
    const NOW = 1_700_000_000_000;
    const ANSWER = "vitest, always; jest is being removed";
    /** A completed call of the tool with one question, as OpenCode stores it. */
    function questionPart(answers: string[], end = NOW): Record<string, unknown> {
        return {
            id: "prt_1",
            sessionID: SESSION,
            messageID: "msg_a",
            type: "tool",
            callID: "call_1",
            tool: "question",
            state: {
                status: "completed",
                input: {
                    questions: [
                        { question: "Which?", header: "Runner", options: [{ label: "jest" }] },
                    ],
                },
                output: `User has answered your questions: "Which?"="${answers.join(", ")}". You can now continue with the user's answers in mind.`,
                metadata: { answers: [answers] },
                time: { start: end - 1, end },
            },
        };
    }
    const assistant = (time: Record<string, unknown>, more: Record<string, unknown> = {}) => ({
        info: { id: "msg_a", role: "assistant", sessionID: SESSION, time, ...more },
        parts: [{ type: "text", text: "One question." }, questionPart([ANSWER])],
    });
    const read = (value: unknown, notBefore?: number) => [
        ...openCodeCaptureMessages([value], { sessionId: SESSION, notBefore }),
    ];
    const entry = {
        id: "opencode-question-answer#prt_1#0#0",
        role: "user" as const,
        text: ANSWER,
        created_at_ms: NOW,
    };

    it("reads the shared fixture as the daemon does", () => {
        const parity = JSON.parse(
            readFileSync(
                new URL("./__fixtures__/opencode-question-answers.json", import.meta.url),
                "utf8",
            ),
        ) as {
            session: string;
            cases: {
                name: string;
                message: { info: { id: string; role: CaptureMessage["role"] } };
                own: string | null;
                entries: { id: string; text: string; revision: string }[];
            }[];
        };
        expect(parity.cases.length).toBeGreaterThan(0);
        for (const { name, message: stored, own, entries } of parity.cases) {
            const { id, role } = stored.info;
            const read = [...openCodeCaptureMessages([stored], { sessionId: parity.session })];
            expect({
                name,
                read: read.map(({ id, role, text }) => ({ id, role, text })),
                times: read.slice(own === null ? 0 : 1).map((entry) => entry.created_at_ms),
            }).toEqual({
                name,
                read: [
                    ...(own === null ? [] : [{ id, role, text: own }]),
                    ...entries.map(({ id, text }) => ({ id, role: "user" as const, text })),
                ],
                times: entries.map(({ revision }) => Number(revision)),
            });
        }
    });

    it("offers an answer behind its message's own text, under one id each time", () => {
        const stored = assistant({ created: NOW, completed: NOW + 1 });
        const own = {
            id: "msg_a",
            role: "assistant" as const,
            text: "One question.",
            created_at_ms: NOW,
        };
        expect(read(stored)).toEqual([own, entry]);
        expect(read(stored)).toEqual([own, entry]);
    });

    it.each<[string, Record<string, unknown>, Record<string, unknown>]>([
        ["failed", { created: 1, completed: 2 }, { error: { name: "x" } }],
        ["still runs", { created: 1 }, {}],
    ])("offers an answer whose message %s, by the answer's own time", (_, time, more) => {
        expect(read(assistant(time, more), NOW)).toEqual([entry]);
        expect(read(assistant(time, more), NOW + 1)).toEqual([]);
    });

    it("offers no answer of a summary", () => {
        expect(read(assistant({ created: 1, completed: 2 }, { summary: true }))).toEqual([]);
    });

    it.each<[string, Record<string, unknown>]>([
        ["pending", { status: "pending" }],
        ["running", { status: "running" }],
        ["dismissed", { status: "error", error: "The user dismissed this question" }],
        ["without an end time", { time: { start: 1 } }],
    ])("offers nothing for a question that is %s", (_, state) => {
        const part = questionPart([ANSWER]);
        part.state = { ...(part.state as object), ...state };
        expect(openCodeQuestionAnswers(part, SESSION)).toEqual([]);
        // The same call, completed, is the positive control.
        expect(openCodeQuestionAnswers(questionPart([ANSWER]), SESSION)).toEqual([entry]);
    });

    it("keeps a line comment back where its message's own text was not typed", () => {
        const comment = {
            id: "prt_c",
            type: "text",
            text: "The user made the following comment",
            synthetic: true,
            metadata: { opencodeComment: { path: "a.ts", comment: "rename this to parseConfig" } },
        };
        const stored = (mark: unknown) => ({
            info: { id: "msg_u", role: "user" },
            parts: [
                { type: "text", text: "A body.", metadata: { "eidnara-typed": mark } },
                comment,
            ],
        });
        const offered = {
            id: "opencode-line-comment#prt_c",
            role: "user" as const,
            text: "rename this to parseConfig",
        };
        const commands = new Set(["review"]);
        const lines = (mark: unknown) => [...openCodeCaptureMessages([stored(mark)], { commands })];
        expect(lines(false)).toEqual([]);
        expect(lines("/other now")).toEqual([]);
        expect(lines("/review now")).toEqual([{ id: "msg_u", role: "user", text: "now" }, offered]);
        // The comment is the user's own, also where nothing stands behind the name.
        expect(lines("/review")).toEqual([offered]);
    });

    it("reads on from the earlier of the watermark and a question to replay", () => {
        const user = (id: string) => ({ info: { id, role: "user" } });
        const tail = ["m1", "m2", "m3", "m4"].map(user);
        const ids = (values: unknown[] | undefined) =>
            values?.map((value) => (value as { info: { id: string } }).info.id);
        expect(ids(openCodeMessagesSince(tail, "m3", 4, "m2"))).toEqual(["m2", "m3", "m4"]);
        expect(ids(openCodeMessagesSince(tail, "m1", 4, "m4"))).toEqual(["m2", "m3", "m4"]);
        // Either can fall off a full tail; from a whole transcript the message is gone.
        expect(openCodeMessagesSince(tail, "m3", 4, "gone")).toBeUndefined();
        expect(openCodeMessagesSince(tail, "gone", 4, "m2")).toBeUndefined();
        expect(ids(openCodeMessagesSince(tail, "m3", 8, "gone"))).toEqual(["m4"]);
    });
});

describe("what a capture fragment may hold", () => {
    const digest = (id: Buffer) => createHash("sha256").update(id).digest("hex");
    const of = (id: string, text: string) => [...captureFragments({ id, role: "user", text })];

    it("sends no text that is blank as the daemon trims it, and keeps the other offsets", () => {
        expect(of("m", "\u0085")).toEqual([]);
        // A byte order mark says nothing either, though the daemon's trim leaves it.
        expect(of("m", "\ufeff")).toEqual([]);
        const text = "a".repeat(16 * 1024) + "\u0085".repeat(2048) + "b";
        const blank = "a".repeat(16 * 1024) + "\u0085".repeat(2048);
        const source = digest(Buffer.from("m"));
        expect(of("m", blank).map(({ id }) => id)).toEqual([`${source}:0`]);
        expect(of("m", text).map(({ id }) => id)).toEqual([`${source}:0`, `${source}:16384`]);
    });

    it("sends a message whose id the daemon refuses as a fragment", () => {
        for (const id of ["m\u0007", "", "m".repeat(257)])
            expect(of(id, "Use tabs.")).toEqual([
                { id: `${digest(Buffer.from(id))}:0`, role: "user", text: "Use tabs." },
            ]);
        expect(of("m".repeat(256), "Use tabs.")[0]?.id).toBe("m".repeat(256));
    });

    it("sends well-formed text and tells two ill-formed ids apart", () => {
        expect(of("m", "a\ud800")).toEqual([{ id: "m", role: "user", text: "a\ufffd" }]);
        const ids = ["\ud800", "\ud801"].map((id) => of(id, "Use tabs.")[0]?.id);
        expect(ids).toEqual(
            ["\ud800", "\ud801"].map((id) => `${digest(Buffer.from(id, "utf16le"))}:0`),
        );
        expect(new Set(ids).size).toBe(2);
    });
});
