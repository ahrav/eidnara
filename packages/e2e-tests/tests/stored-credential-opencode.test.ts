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
const HEADER = made("header");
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

/** An entry of OpenCode's answer, in the members that show a credential. */
interface Shown {
    id: string;
    key?: string;
    options?: { apiKey?: string; headers?: Record<string, string> };
}

describe.skipIf(!rustPrereqs.ok)(
    "what is stated for the pinned OpenCode whatever its credential",
    () => {
        const roots: string[] = [];
        afterAll(() => {
            for (const root of roots) rmSync(root, { recursive: true, force: true });
        });

        it.each([
            // What OpenCode shows of each says that it has the credential. Of a login it shows a mark in the place of a key.
            [
                "the environment's key alone",
                {},
                {},
                ({ key, options }: Shown) => key === KEY && options?.apiKey === undefined,
            ],
            ["a stored key beside it", STORED, {}, ({ key }: Shown) => key === STORED.openai.key],
            [
                "a ChatGPT login beside it",
                LOGIN,
                {},
                ({ options }: Shown) => Boolean(options?.apiKey) && options?.apiKey !== KEY,
            ],
            [
                "a ChatGPT login beneath a configured key",
                LOGIN,
                openai({ apiKey: "{env:OPENAI_API_KEY}" }),
                ({ options }: Shown) => options?.apiKey === KEY,
            ],
            [
                "a header with a credential beside it",
                {},
                openai({ headers: { Authorization: "{env:MADE_UP_API_KEY}" } }),
                ({ options }: Shown) => options?.headers?.Authorization === HEADER,
            ],
        ] as const)(
            "%s",
            async (_what, stored, config, hasIt) => {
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
                    extraEnv: { OPENAI_API_KEY: KEY, MADE_UP_API_KEY: HEADER },
                });
                try {
                    const asked = new URL("/config/providers", opencode.url);
                    asked.searchParams.set("directory", env.workdir);
                    const { providers } = (await (await fetch(asked)).json()) as {
                        providers: Shown[];
                    };
                    const entry = providers.find(({ id }) => id === "openai");
                    expect(entry).toBeDefined();
                    expect(hasIt(entry as Shown), JSON.stringify({ ...entry, models: {} })).toBe(
                        true,
                    );
                    const source = openCodeAddressSource(async () => {}, { OPENAI_API_KEY: KEY });
                    source.found(providers, 1);
                    const moved = movedAddresses(env.workdir, source);
                    // The test's own OpenCode lists other providers as well.
                    expect(statedAddresses(env.workdir, source, moved)).toMatchObject({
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
