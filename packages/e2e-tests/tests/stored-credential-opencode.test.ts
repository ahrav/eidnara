import { afterAll, describe, expect, it } from "bun:test";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import {
    movedAddresses,
    openCodeAddressSource,
    statedAddresses,
} from "../../opencode-plugin/src/shared/provider-address";
import { createIsolatedEnv, spawnOpencode } from "../src/opencode-runner/spawn";
import { rustPrereqs } from "../src/rust-scenario-support";

const made = (...parts: string[]): string => ["made", "up", ...parts].join("-");
const KEY = made("envkey");
const STORED = { openai: { type: "api", key: made("stored") } };
const token = (claims: object): string =>
    ["e30", Buffer.from(JSON.stringify(claims)).toString("base64url"), "none"].join(".");
const LOGIN = {
    openai: {
        type: "oauth",
        refresh: made("refresh"),
        access: token({ "https://api.openai.com/auth": { chatgpt_account_id: "a" } }),
        expires: Date.now() + 86_400_000,
        accountId: "a",
    },
};
const openai = (options: object) => ({ provider: { openai: { options } } });

describe.skipIf(!rustPrereqs.ok)(
    "what is stated for the pinned OpenCode whatever its credential",
    () => {
        const roots: string[] = [];
        afterAll(() => {
            for (const root of roots) rmSync(root, { recursive: true, force: true });
        });

        it.each([
            ["the environment's key alone", {}, {}],
            ["a stored key beside it", STORED, {}],
            ["a ChatGPT login beside it", LOGIN, {}],
            [
                "a ChatGPT login beneath a configured key",
                LOGIN,
                openai({ apiKey: "{env:OPENAI_API_KEY}" }),
            ],
            [
                "a header with a credential beside it",
                {},
                openai({ headers: { Authorization: "{env:MADE_UP_API_KEY}" } }),
            ],
        ])(
            "%s",
            async (_what, stored, config) => {
                const env = createIsolatedEnv();
                roots.push(env.configDir, env.dataDir, env.cacheDir, env.workdir);
                mkdirSync(join(env.dataDir, "opencode"), { recursive: true });
                const auth = join(env.dataDir, "opencode", "auth.json");
                writeFileSync(auth, JSON.stringify(stored), { mode: 0o600 });
                const pluginEntry = join(env.workdir, "nothing.js");
                writeFileSync(pluginEntry, "export default async () => ({});\n");
                const opencode = await spawnOpencode({
                    mockProviderURL: "http://127.0.0.1:9",
                    existingEnv: env,
                    provisionHost: false,
                    pluginEntry,
                    openCodeConfigExtra: config,
                    extraEnv: { OPENAI_API_KEY: KEY, MADE_UP_API_KEY: made("header") },
                });
                try {
                    const asked = new URL("/config/providers", opencode.url);
                    asked.searchParams.set("directory", env.workdir);
                    const { providers } = (await (await fetch(asked)).json()) as {
                        providers: { id: string }[];
                    };
                    expect(providers.map(({ id }) => id)).toContain("openai");
                    const source = openCodeAddressSource(async () => {}, { OPENAI_API_KEY: KEY });
                    source.found(providers, 1);
                    const moved = movedAddresses(env.workdir, source);
                    expect(statedAddresses(env.workdir, source, moved)).toEqual({
                        openai: "not_moved",
                    });
                } finally {
                    await opencode.kill();
                }
            },
            120_000,
        );
    },
);
