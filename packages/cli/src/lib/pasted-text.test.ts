import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, renameSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { loadUserTierConfigDetailed } from "@eidnara/opencode/config";
import { resolveEidnaraUserConfigPath } from "@eidnara/opencode/config/config-paths";
import { describePastedText } from "./pasted-text";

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

    it("reads a file behind a link, as the daemon does, and takes a link to nothing as no file", () => {
        const target = join(root, "dotfiles.jsonc");
        writeFileSync(target, JSON.stringify(ON));
        symlinkSync(target, file);
        expect(said()).toBe(KEPT);
        renameSync(target, join(root, "elsewhere.jsonc"));
        expect(said()).toStartWith(OFF);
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
