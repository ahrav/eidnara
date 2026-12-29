import { describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";
import hostRelease from "../../../release/host-release.json";
import {
    movedAddresses,
    openCodeAddressSource,
    statedAddresses,
} from "../../opencode-plugin/src/shared/provider-address";
import { type Gets, HELD_BACK, type HeldBack, made, SUMMARIZER } from "./held-back";

const DOCUMENT = readFileSync(
    new URL("../release-checks/what-a-user-loses.md", import.meta.url),
    "utf8",
);
const KEYS = { OPENAI_API_KEY: made("envkey") };
type Settings = Readonly<Record<string, unknown>>;

/**
 * What OpenCode lists for this user: a provider with a key that is not switched off, with what its entry says. It shows
 * the key that it goes by, and of a ChatGPT sign-in a mark in the place of one.
 */
function listOf({ config = {}, stored = {} }: HeldBack): unknown[] {
    const { disabled_providers, enabled_providers, provider } = config as {
        disabled_providers?: string[];
        enabled_providers?: string[];
        provider?: Record<string, Settings>;
    };
    const isOn = (id: string) =>
        !disabled_providers?.includes(id) && (enabled_providers?.includes(id) ?? true);
    const { options = {}, models = {} } = provider?.openai ?? {};
    const own = (stored as Record<string, { type: string; key?: string } | undefined>).openai;
    const said = JSON.stringify({
        ...(own?.type === "oauth" ? { apiKey: "a mark" } : {}),
        ...(options as object),
    });
    const openai = {
        id: "openai",
        key: own?.key ?? KEYS.OPENAI_API_KEY,
        options: JSON.parse(said.replace("{env:OPENAI_API_KEY}", KEYS.OPENAI_API_KEY)),
    };
    const api = { url: "", npm: "@ai-sdk/openai" };
    const shown = Object.keys({ listed: {}, ...(models as object) }).map((id) => [id, { api }]);
    return [
        { id: "amazon-bedrock", options: {}, models: {} },
        ...(isOn("openai") ? [{ ...openai, models: Object.fromEntries(shown) }] : []),
    ];
}

/** What the daemon does for the user by what the plugin states: `CaptureModels` and `verify_address` have the rule. */
function gets(own: HeldBack): Gets {
    const source = openCodeAddressSource(async () => {}, KEYS);
    source.configuredBy(own.config ?? {});
    source.found(listOf(own), 1);
    const stated = statedAddresses("/work", source, movedAddresses("/work", source));
    const { model, fallback_models = [] } = (own.chain ?? { model: SUMMARIZER }) as {
        model: string;
        fallback_models?: string[];
    };
    const asked = [model, ...fallback_models].map((name) => name.split("/")[0] as string);
    const summaries = asked[0] === "openai" && "openai" in stated;
    const memory = asked.every((provider) => provider in stated);
    return summaries ? (memory ? "both" : "summaries") : memory ? "memory" : "nothing";
}

describe("the users whom the daemon can hold back", () => {
    it.each(Object.entries(HELD_BACK))("get what the list says: %s", (_name, own) => {
        expect(gets(own)).toBe(own.gets);
    });

    it("are each in the document, and so is each word with which the host refuses a call", () => {
        const words = hostRelease.harness_unavailable.reasons_by_precedence.map(({ id }) => id);
        const wanted = [...Object.keys(HELD_BACK), ...words.map((word) => `\`${word}\``)];
        expect(wanted.filter((text) => !DOCUMENT.includes(text))).toEqual([]);
    });
});
