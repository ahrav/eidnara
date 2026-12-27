import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, renameSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { loadUserTierConfigDetailed } from "@eidnara/opencode/config";
import {
    MAX_CONFIG_TIER_BYTES,
    resolveEidnaraUserConfigPath,
} from "@eidnara/opencode/config/config-paths";
import { parse, stringify } from "comment-json";
import { askPastedText, describePastedText, setPastedText } from "./pasted-text";
import { log, promptIO } from "./prompts";

const MODEL = { history_summarizer: { model: "anthropic/claude-haiku-4-5" } };
const ON = { ...MODEL, memory: { pasted_text: { enabled: true } } };
const BY_THE_FILES = "Pasted blocks, by the files that doctor reads:";
const KEPT = `${BY_THE_FILES} memory.pasted_text.enabled is true, so fenced blocks of new messages can be kept for search.`;
const OFF = `${BY_THE_FILES} no new one is kept. `;
const OLD_STAYS = " One that was kept before stays.";
const SWITCHES = "memory.enabled, memory.auto_promote or memory.auto_capture is false";
const NO_REFERENCE =
    "the first summarizer model is no provider/model reference that the daemon can use";

describe("doctor's line on pasted blocks", () => {
    const saved = { XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME, SWITCH: process.env.SWITCH };
    let root: string;
    let file: string;

    beforeEach(() => {
        root = mkdtempSync(join(tmpdir(), "eidnara-pasted-text-"));
        process.env.XDG_CONFIG_HOME = root;
        process.env.SWITCH = "enabled";
        mkdirSync(join(root, "eidnara"));
        file = join(root, "eidnara", "eidnara.jsonc");
    });

    afterEach(() => {
        for (const [key, value] of Object.entries(saved)) {
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
        rmSync(root, { recursive: true, force: true });
    });

    /** The line for the user's file as it stands, which the plugin's own loader reads as well. */
    const said = (inHarness?: string) =>
        describePastedText(loadUserTierConfigDetailed(resolveEidnaraUserConfigPath()), inHarness);
    const saidOf = (config: unknown, inHarness?: string) => {
        writeFileSync(file, typeof config === "string" ? config : JSON.stringify(config));
        return said(inHarness);
    };

    it("says that they can be kept where the key is true and nothing stands in the way", () => {
        expect(saidOf(ON)).toBe(KEPT);
        const deeper = { model: "openrouter/anthropic/claude-haiku-4-5" };
        expect(saidOf({ ...ON, history_summarizer: deeper })).toBe(KEPT);
    });

    it.each([
        ["no key", MODEL],
        ["false", { ...MODEL, memory: { pasted_text: { enabled: false } } }],
        ["a value that is no boolean", { ...MODEL, memory: { pasted_text: { enabled: "true" } } }],
    ])("names the key, and says that an old one stays, with %s", (_what, config) => {
        const line = saidOf(config);
        expect(line).toStartWith(`${OFF}With memory.pasted_text.enabled: true in your user`);
        expect(line).toEndWith(OLD_STAYS);
    });

    it.each([
        ["enabled is false", { enabled: false }, {}],
        [SWITCHES, {}, { enabled: false }],
        [SWITCHES, {}, { auto_promote: false }],
        [SWITCHES, {}, { auto_capture: false }],
        ["no summarizer model is configured", { history_summarizer: {} }, {}],
        [
            "history_summarizer.disable is true",
            { history_summarizer: { model: "anthropic/claude-haiku-4-5", disable: true } },
            {},
        ],
        // The daemon asks the first model alone, so a good one behind it does not count.
        [
            NO_REFERENCE,
            {
                history_summarizer: {
                    module_model: "haiku",
                    module_fallback_models: ["anthropic/claude-haiku-4-5"],
                },
            },
            {},
        ],
    ])("names what stands in the way, with the key on and off: %s", (reason, top, memory) => {
        const pasted_text = { enabled: true };
        expect(saidOf({ ...MODEL, ...top, memory: { ...memory, pasted_text } })).toBe(
            `${BY_THE_FILES} memory.pasted_text.enabled is true, but new messages give none: ${reason}.`,
        );
        expect(saidOf({ ...MODEL, ...top, memory })).toBe(
            `${OFF}memory.pasted_text.enabled is not true in your user configuration, and new messages would give none: ${reason}.${OLD_STAYS}`,
        );
    });

    it("names what the harness puts in the way, behind the user's own switches", () => {
        expect(saidOf(ON, "a conflict")).toEndWith("but new messages give none: a conflict.");
        expect(saidOf({ ...ON, enabled: false }, "a conflict")).toEndWith(": enabled is false.");
        expect(saidOf(MODEL, "a conflict")).toContain("new messages would give none: a conflict.");
    });

    it("takes the key as it is written, as the daemon does", () => {
        // The plugin puts the variable in its place, and the later of two equal keys wins.
        const history_summarizer = JSON.stringify(MODEL.history_summarizer);
        const text = (pasted: string) =>
            `{ "history_summarizer": ${history_summarizer}, "memory": { "pasted_text": ${pasted} } }`;
        expect(saidOf(text('{ "{env:SWITCH}": true }'))).toStartWith(OFF);
        expect(saidOf(text('{ "enabled": true, "{env:SWITCH}": false }'))).toBe(KEPT);
    });

    it("reads a file behind a link, as the daemon does, and takes a link to nothing as one that does not read", () => {
        const target = join(root, "dotfiles.jsonc");
        writeFileSync(target, JSON.stringify(ON));
        symlinkSync(target, file);
        expect(said()).toBe(KEPT);
        renameSync(target, join(root, "elsewhere.jsonc"));
        expect(said()).toBe(`${BY_THE_FILES} cannot tell: the Eidnara config does not load.`);
    });

    it("names a file that no longer reads behind the look that loaded it", () => {
        writeFileSync(file, JSON.stringify(ON));
        const loaded = loadUserTierConfigDetailed(file);
        writeFileSync(file, "[");
        expect(describePastedText(loaded)).toBe(
            `${BY_THE_FILES} no new one is kept: the daemon does not read ${file}.`,
        );
    });

    it("cannot tell from a configuration that does not load", () => {
        writeFileSync(file, "[]");
        const refused = loadUserTierConfigDetailed(file);
        expect(refused.admission.status).toBe("unresolved");
        for (const loaded of [refused, undefined]) {
            expect(describePastedText(loaded)).toBe(
                `${BY_THE_FILES} cannot tell: the Eidnara config does not load.`,
            );
        }
    });
});

describe("setup's question on pasted blocks", () => {
    const PATH = "/config/eidnara.jsonc";
    const KEY = "memory.pasted_text.enabled";
    const QUESTION: [string, boolean] = ["Keep pasted blocks for later search?", false];
    const SILENT = { written: undefined, asked: [], said: "" };

    async function ask(
        config: unknown,
        options: { model?: string | null; answer?: boolean; interactive?: boolean } = {},
    ) {
        const said: string[] = [];
        const asked: Array<[string, boolean | undefined]> = [];
        const io = {
            interactive: options.interactive,
            log: { ...log, message: (message: string) => void said.push(message) },
            confirm: async (message: string, initial?: boolean) => {
                asked.push([message, initial]);
                return options.answer ?? false;
            },
        };
        const text = typeof config === "string" ? config : JSON.stringify(config);
        const document = parse(text) as unknown as Record<string, unknown>;
        const written = await askPastedText(io, { path: PATH, text, document }, options.model);
        return { written, asked, said: said.join("\n") };
    }

    it("asks with no for Enter, and hands on either answer", async () => {
        for (const answer of [true, false]) {
            const { written, asked } = await ask(MODEL, { answer, interactive: true });
            expect(asked).toEqual([QUESTION]);
            expect(written).toBe(answer);
        }
    });

    it("says ahead of the answer what is kept, how to stop, who reads it, where, and for how long", async () => {
        const { said } = await ask(MODEL);
        const facts = [
            "the fenced blocks (```) of your messages",
            "at most four blocks a message, and of each up to 1,024 bytes together with the paragraph before it",
            "A block with no paragraph before it is not kept",
            "messages that you sent already and that Eidnara has not finished with",
            "known ones are taken out first. Others can remain",
            `set ${KEY} to false in ${PATH}`,
            "none is erased. A save that is under way can still finish",
            "A message that asks not to keep a block does not stop this",
            "no block goes to the agent by itself. It gets one by a search, or by its id",
            "The list of memories shows how each one starts",
            "Where Pi ran with `--mode json`, the answer with that list stands in the session's file, and goes along when that session is shared or exported",
            "If you turn on memory review, its model can read one as well",
            "/eidnara/context. Your answer holds for all projects, in OpenCode and in Pi",
            "without an end, also when its session is deleted; Eidnara's README says what you can erase and how, under Erasing one memory.",
            "where every paste had a fence, about 8 of 10 questions",
        ];
        const places = facts.map((fact) => said.indexOf(fact));
        expect(places).not.toContain(-1);
        expect(places).toEqual([...places].sort((left, right) => left - right));
        expect(said).not.toContain("host.connection_file");
    });

    it("says of a daemon that host.connection_file names that it goes by the file of its own environment", async () => {
        const { said } = await ask({ ...MODEL, host: { connection_file: "/srv/connection.json" } });
        expect(said).toContain(
            "goes by the user file of its own environment: your answer, and a later false, count only if that is this file.",
        );
        expect(said).toContain(
            "Where: in the data directory of the daemon that host.connection_file names.",
        );
    });

    it.each([
        ["on", true],
        ["off", false],
        // The daemon takes no value but a literal `true` for a yes.
        ["off", "true"],
        ["off", null],
    ])("shows a key that is in the file as %s, and does not ask again: %j", async (state, enabled) => {
        const { written, asked, said } = await ask({
            ...MODEL,
            memory: { pasted_text: { enabled } },
        });
        expect({ written, asked }).toEqual({ written: undefined, asked: [] });
        expect(said).toStartWith(
            `Pasted blocks: ${KEY} is ${state} in ${PATH}, and setup leaves it so.`,
        );
    });

    it("asks where the file holds an empty block and not the key", async () => {
        const memory = { pasted_text: {} };
        const { written, asked } = await ask({ ...MODEL, memory }, { answer: true });
        expect({ written, asked }).toEqual({ written: true, asked: [QUESTION] });

        const config: Record<string, unknown> = { memory };
        setPastedText(config, true);
        expect(config).toEqual({ memory: { pasted_text: { enabled: true } } });
    });

    it.each([
        ["memory", '[\n    // a draft\n    "later"\n  ]'],
        ["memory", "false"],
        ["memory", "null"],
        ["memory.pasted_text", '{ "pasted_text": [\n    // a draft\n    "later"\n  ] }'],
        ["memory.pasted_text", '{ "pasted_text": true }'],
    ])("names %s where it is no object, asks nothing, and leaves it: %s", async (key, memory) => {
        const text = `{ "history_summarizer": ${JSON.stringify(MODEL.history_summarizer)}, "memory": ${memory} }`;
        const { written, asked, said } = await ask(text, { answer: true });
        expect({ written, asked }).toEqual({ written: undefined, asked: [] });
        expect(said).toBe(
            `Pasted blocks: ${key} in ${PATH} is no object, so setup does not ask about them and leaves it as it is. Correct ${key}, then run setup again.`,
        );
        // No caller of the writer replaces it either.
        for (const keep of [true, false]) {
            const config = parse(text) as unknown as Record<string, unknown>;
            setPastedText(config, keep);
            expect(stringify(config, null, 2)).toBe(stringify(parse(text), null, 2));
        }
    });

    it("says what stands in a file that the loaders refuse, and asks nothing", async () => {
        // The model that this run writes takes the place of the null, and memory stays as it is.
        const refused = (memory: string) =>
            ask(`{ "history_summarizer": null${memory} }`, {
                model: "anthropic/claude-haiku-4-5",
                answer: true,
            });
        for (const [memory, start] of [
            ["null", `Pasted blocks: memory in ${PATH} is no object`],
            [`{ "pasted_text": [] }`, `Pasted blocks: memory.pasted_text in ${PATH} is no object`],
            [`{ "pasted_text": { "enabled": true } }`, `Pasted blocks: ${KEY} is on in ${PATH}`],
        ]) {
            const { written, asked, said } = await refused(`, "memory": ${memory}`);
            expect({ written, asked }).toEqual({ written: undefined, asked: [] });
            expect(said).toStartWith(start);
        }
        expect(await refused("")).toEqual(SILENT);
    });

    it("asks nothing where the loaders refuse the file by its size", async () => {
        const padded = `${JSON.stringify(MODEL)}${" ".repeat(MAX_CONFIG_TIER_BYTES)}`;
        expect(await ask(padded)).toEqual(SILENT);
    });

    it("asks nothing where this run removes the summarizer, and still shows a key", async () => {
        expect(await ask(MODEL, { model: null })).toEqual(SILENT);
        const { asked, said } = await ask(ON, { model: null });
        expect(asked).toEqual([]);
        expect(said).toStartWith(`Pasted blocks: ${KEY} is on in ${PATH}`);
    });

    it("goes by the summarizer model that this run writes, and else by the chain of the file", async () => {
        const model = "anthropic/claude-haiku-4-5";
        expect((await ask({}, { model })).asked).toEqual([QUESTION]);
        const shadowed = { history_summarizer: { module_model: "haiku" } };
        expect((await ask(shadowed, { model })).asked).toEqual([QUESTION]);
        expect(await ask(shadowed)).toEqual(SILENT);
        expect(await ask({})).toEqual(SILENT);
    });

    it.each([
        ["Eidnara is off", { ...MODEL, enabled: false }],
        ["memory is off", { ...MODEL, memory: { enabled: false } }],
        ["promotion is off", { ...MODEL, memory: { auto_promote: false } }],
        ["capture is off", { ...MODEL, memory: { auto_capture: false } }],
        ["the file is refused", { ...MODEL, compaction: { enabled: "false" } }],
    ])("says and asks nothing where %s", async (_what, config) => {
        expect(await ask(config)).toEqual(SILENT);
    });

    it("does not ask without a terminal on standard input", async () => {
        expect(await ask(MODEL, { interactive: false, answer: true })).toEqual(SILENT);

        const own = Object.getOwnPropertyDescriptor(process.stdin, "isTTY");
        try {
            for (const [isTTY, interactive] of [
                [true, true],
                [undefined, false],
            ]) {
                Object.defineProperty(process.stdin, "isTTY", { value: isTTY, configurable: true });
                expect(promptIO.interactive).toBe(interactive);
            }
        } finally {
            if (own === undefined) Reflect.deleteProperty(process.stdin, "isTTY");
            else Object.defineProperty(process.stdin, "isTTY", own);
        }
    });

    it("writes either answer as a literal beside what the file holds, and nothing without one", () => {
        const source = `{
  // mine
  "memory": {
    // kept
    "auto_inject": { "enabled": false }
  }
}`;
        const after = (keep: boolean | undefined) => {
            const config = parse(source) as unknown as Record<string, unknown>;
            setPastedText(config, keep);
            return stringify(config, null, 2);
        };
        for (const keep of [true, false]) {
            const text = after(keep);
            expect(text).toContain("// mine");
            expect(text).toContain("// kept");
            expect(parse(text, undefined, true)).toEqual({
                memory: { auto_inject: { enabled: false }, pasted_text: { enabled: keep } },
            });
        }
        expect(after(undefined)).toBe(stringify(parse(source), null, 2));
    });
});
