import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
import { execFileSync } from "node:child_process";
import {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    renameSync,
    rmSync,
    statSync,
    symlinkSync,
    utimesSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import { leaveLink } from "../testing/linked-directory";
import { _resetHarnessForTesting, setHarness } from "./harness";
import * as cache from "./models-dev-cache";
import { type ModelLimits, resolveLimit, setOutputReserveConfig } from "./models-dev-cache";
import { movedAddresses, openCodeAddressSource, statedAddresses } from "./provider-address";
import { formatWindowDerivationLine, setWindowOverlayPath } from "./window-geometry";

const HERE = "/work/here";
/** The limits of the one plugin instance that a test speaks for. */
let limits = cache.createModelLimits(HERE);
/** As a restart does: the next read starts from what the directory saved. */
const restart = (directory = HERE, readTimeoutMs?: number): void => {
    limits = cache.createModelLimits(directory, readTimeoutMs);
};
const ofInstance =
    <A extends unknown[], R>(read: (limits: ModelLimits, ...args: A) => R) =>
    (...args: A): R =>
        read(limits, ...args);
const getSdkContextLimit = ofInstance(cache.getSdkContextLimit);
const getSdkInputLimit = ofInstance(cache.getSdkInputLimit);
const getSdkWindowGeometry = ofInstance(cache.getSdkWindowGeometry);
const getSdkWindowUnderFloor = ofInstance(cache.getSdkWindowUnderFloor);
const modelSupportsVision = ofInstance(cache.modelSupportsVision);
const refreshModelLimitsAfterAuthOnce = ofInstance(cache.refreshModelLimitsAfterAuthOnce);
const refreshModelLimitsFromApi = ofInstance(cache.refreshModelLimitsFromApi);

/**
 * Model context limits resolve from OpenCode's SDK only (`config.providers()`),
 * The cache bounds limits to [16k, 3M] and persists last-known-good values for cold start.
 * The cache does not read OpenCode's `models.json` file.
 */
describe("output-token reservation", () => {
    beforeEach(() => setOutputReserveConfig(undefined));

    test("keeps a pre-carved OpenAI catalog input limit unchanged", () => {
        expect(
            resolveLimit(
                { context: 1_050_000, input: 922_000, output: 128_000 },
                "openai",
                "gpt-5.4",
            ),
        ).toBe(922_000);
    });

    test("input equal to context falls through to shared-window reservation", () => {
        expect(
            resolveLimit(
                { context: 372_000, input: 372_000, output: 64_000 },
                "openai",
                "literal-config",
            ),
        ).toBe(308_000);
    });

    test("reserves output for Anthropic shared windows", () => {
        expect(resolveLimit({ context: 1_000_000, output: 64_000 }, "anthropic", "claude")).toBe(
            936_000,
        );
    });

    test("makes the reporter's 95% send safe under the shared provider wall", () => {
        const usable = resolveLimit(
            { context: 122_880, output: 16_384 },
            "openai-compatible",
            "reporter-model",
        );
        expect(usable).toBe(106_496);
        expect((usable ?? 0) * 0.95 + 16_384).toBeLessThanOrEqual(131_072);
    });

    test("caps absurd catalog output at 25% of context", () => {
        expect(
            resolveLimit({ context: 100_000, output: 60_000 }, "anthropic", "absurd-output"),
        ).toBe(75_000);
    });

    test("keeps proven separate-quota Gemini windows unchanged", () => {
        expect(
            resolveLimit({ context: 1_048_576, output: 65_536 }, "google", "gemini-2.5-pro"),
        ).toBe(1_048_576);
        expect(
            resolveLimit(
                { context: 1_048_576, output: 65_536 },
                "google-antigravity",
                "gemini-2.5-pro",
            ),
        ).toBe(1_048_576);
    });

    test("output_reserve accepts both harness provider spellings with canonical precedence", () => {
        const limit = { context: 100_000, output: 20_000 };
        expect(
            resolveLimit(limit, "openai-codex", "gpt-5.6-sol", {
                default: 0,
                "openai-codex/gpt-5.6-sol": 8_000,
            }),
        ).toBe(92_000);
        expect(
            resolveLimit(limit, "openai-codex", "gpt-5.6-sol", {
                default: 0,
                "openai-codex/gpt-5.6-sol": 8_000,
                "openai/gpt-5.6-sol": 4_000,
            }),
        ).toBe(96_000);
    });

    test("output_reserve overrides shared and separate quota defaults", () => {
        expect(resolveLimit({ context: 100_000, output: 20_000 }, "anthropic", "claude", 0)).toBe(
            100_000,
        );
        const perModelReserve = { default: 4_000, "google/gemini": 8_000 };
        expect(
            resolveLimit({ context: 100_000, output: 20_000 }, "google", "gemini", perModelReserve),
        ).toBe(92_000);
        expect(
            resolveLimit(
                { context: 100_000, output: 20_000 },
                "google-antigravity",
                "gemini",
                perModelReserve,
            ),
        ).toBe(92_000);
    });

    test("clamps reservation to both the 50% and 1024-token usable floors", () => {
        expect(resolveLimit({ context: 100_000 }, "custom", "tiny", 90_000)).toBe(50_000);
        expect(resolveLimit({ context: 1_200 }, "custom", "micro", 1_000)).toBe(1_024);
    });
});

describe("models-dev-cache (SDK-only)", () => {
    let tempDir: string;
    let originalXdgData: string | undefined;

    function makeClient(providers: Array<unknown>) {
        return { config: { providers: async () => ({ data: { providers } }) } };
    }

    beforeEach(() => {
        tempDir = mkdtempSync(join(tmpdir(), "eidnara-models-dev-"));
        // Use a temp data dir so tests never touch the real `~/.local/share/eidnara/context` cache.
        originalXdgData = process.env.XDG_DATA_HOME;
        process.env.XDG_DATA_HOME = tempDir;
        setOutputReserveConfig(undefined);
        restart();
    });

    afterEach(() => {
        if (originalXdgData === undefined) delete process.env.XDG_DATA_HOME;
        else process.env.XDG_DATA_HOME = originalXdgData;
        try {
            rmSync(tempDir, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
        } catch {
            /* Cache cleanup ignores `EBUSY` errors on Windows. */
        }
    });

    test("honors the reporter's default output_reserve on the SDK geometry path", async () => {
        await refreshModelLimitsFromApi(
            makeClient([
                {
                    id: "openai-codex",
                    models: {
                        "gpt-5.6-sol": {
                            limit: { context: 400_000, input: 272_000, output: 128_000 },
                        },
                    },
                },
            ]),
        );
        setOutputReserveConfig({ default: 16_384 });

        const geometry = getSdkWindowGeometry("openai-codex", "gpt-5.6-sol");
        expect(geometry?.usableSoft).toBe(272_000 - 16_384);
        expect(geometry?.derivation).toMatchObject({
            window: 272_000,
            reserve: 16_384,
            reserveSource: "output_config",
        });
    });

    test("resolves from the SDK and prefers limit.input over limit.context", async () => {
        // GitHub Copilot and Codex report `input` as the maximum prompt and `context` as the total window.
        // Pressure math uses the input cap.
        // github-copilot and codex use the same shape, so a 400k-context / 272k-input model resolves to 272k.
        await refreshModelLimitsFromApi(
            makeClient([
                {
                    id: "github-copilot",
                    models: {
                        "gpt-5.3-codex": { limit: { context: 400000, input: 272000 } },
                        "legacy-only-context": { limit: { context: 100000 } },
                    },
                },
            ]),
        );

        expect(getSdkContextLimit("github-copilot", "gpt-5.3-codex")).toBe(272000);
        expect(getSdkInputLimit("github-copilot", "gpt-5.3-codex")).toBe(272000);
        expect(getSdkContextLimit("github-copilot", "legacy-only-context")).toBe(100000);
        expect(getSdkInputLimit("github-copilot", "legacy-only-context")).toBeUndefined();
        expect(getSdkContextLimit("unknown", "unknown")).toBeUndefined();
    });

    test("an input-only SDK limit with an output cap is served as the pre-carved prompt cap", async () => {
        await refreshModelLimitsFromApi(
            makeClient([
                {
                    id: "openai",
                    models: { "gpt-5.5": { limit: { input: 272_000, output: 128_000 } } },
                },
            ]),
        );
        expect(resolveLimit({ input: 272_000, output: 128_000 }, "openai", "gpt-5.5")).toBe(
            272_000,
        );
        expect(getSdkContextLimit("openai", "gpt-5.5")).toBe(272_000);
        expect(getSdkContextLimit("openai", "gpt-5.5", undefined, { reservation: "none" })).toBe(
            272_000,
        );

        restart();
        expect(getSdkContextLimit("openai", "gpt-5.5")).toBe(272_000);
    });

    test("derived experimental.modes inherit the effective (input) limit", async () => {
        await refreshModelLimitsFromApi(
            makeClient([
                {
                    id: "openai",
                    models: {
                        "gpt-5.4": {
                            limit: { context: 1050000, input: 922000 },
                            experimental: { modes: { fast: {}, mini: {} } },
                        },
                    },
                },
            ]),
        );
        expect(getSdkContextLimit("openai", "gpt-5.4")).toBe(922000);
        expect(getSdkContextLimit("openai", "gpt-5.4-fast")).toBe(922000);
        expect(getSdkContextLimit("openai", "gpt-5.4-mini")).toBe(922000);
    });

    test("narrows raw context with detected wire truth before reserving output", async () => {
        await refreshModelLimitsFromApi(
            makeClient([
                {
                    id: "anthropic",
                    models: {
                        claude: { limit: { context: 200_000, output: 20_000 } },
                    },
                },
            ]),
        );

        expect(
            getSdkContextLimit("anthropic", "claude", 120_000, {
                detectedLimitProvenance: "combined",
            }),
        ).toBe(100_000);
        // A provider-reported prompt ceiling is pre-carved, so the resolver must not subtract the 20K output allowance again.
        // The resolver must not subtract the 20K output allowance from a provider-reported pre-carved prompt ceiling.
        expect(
            getSdkContextLimit("anthropic", "claude", 120_000, {
                detectedLimitProvenance: "prompt_only",
            }),
        ).toBe(120_000);
    });

    test("matches a tagged ollama model against its tag-less SDK entry", async () => {
        await refreshModelLimitsFromApi(
            makeClient([
                {
                    id: "ollama-cloud",
                    models: {
                        "deepseek-v4-pro": { limit: { context: 1048576 } },
                        "gemma3:27b": { limit: { context: 131072 } },
                    },
                },
            ]),
        );
        // Tagged invocation falls back to the tag-less entry.
        expect(getSdkContextLimit("ollama-cloud", "deepseek-v4-pro:cloud")).toBe(1048576);
        // Exact tagged matches take precedence over tag-less fallback.
        expect(getSdkContextLimit("ollama-cloud", "gemma3:27b")).toBe(131072);
        // Unknown tagged model with no tag-less base stays undefined.
        expect(getSdkContextLimit("ollama-cloud", "nonexistent:cloud")).toBeUndefined();
    });

    test("input and context limits resolve from the same cache entry", async () => {
        await refreshModelLimitsFromApi(
            makeClient([
                {
                    id: "ollama-cloud",
                    models: {
                        gemma3: { limit: { context: 400_000, input: 300_000 } },
                        "gemma3:27b": { limit: { context: 131_072 } },
                        "ns:model": { limit: { context: 200_000, input: 150_000 } },
                    },
                },
            ]),
        );
        // An exact tagged entry without an input cap must not borrow the base entry's cap.
        expect(getSdkContextLimit("ollama-cloud", "gemma3:27b")).toBe(131_072);
        expect(getSdkInputLimit("ollama-cloud", "gemma3:27b")).toBeUndefined();
        // A tag after a namespaced id strips only the last segment on both accessors.
        expect(getSdkContextLimit("ollama-cloud", "ns:model:tag")).toBe(150_000);
        expect(getSdkInputLimit("ollama-cloud", "ns:model:tag")).toBe(150_000);
    });

    describe("sanity bounds [16k, 3M]", () => {
        test.each([
            ["an implausibly small limit (torn-read garbage)", 6748],
            ["a below-floor num_ctx default", 8192],
            ["the largest limit below the floor", 15_999],
            ["an impossibly large limit (> 3M)", 5_000_000],
        ])("rejects %s", async (_title, context) => {
            await refreshModelLimitsFromApi(
                makeClient([{ id: "p", models: { m: { limit: { context } } } }]),
            );
            expect(getSdkContextLimit("p", "m")).toBeUndefined();
        });

        test("accepts values exactly on the bounds", async () => {
            await refreshModelLimitsFromApi(
                makeClient([
                    {
                        id: "p",
                        models: {
                            lo: { limit: { context: 16000 } },
                            hi: { limit: { context: 3000000 } },
                        },
                    },
                ]),
            );
            expect(getSdkContextLimit("p", "lo")).toBe(16000);
            expect(getSdkContextLimit("p", "hi")).toBe(3000000);
        });

        const under = (modelID: string) => getSdkWindowUnderFloor({ providerID: "p", modelID });

        test("a window under the floor takes the place of the saved one, and is not saved", async () => {
            const answers = (context: number) =>
                refreshModelLimitsFromApi(
                    makeClient([
                        {
                            id: "p",
                            models: {
                                m: { limit: { context }, experimental: { modes: { fast: {} } } },
                            },
                        },
                    ]),
                );
            await answers(32_000);
            restart();
            expect(getSdkContextLimit("p", "m")).toBe(32_000);
            await answers(12_000);
            for (const model of ["m", "m-fast"])
                expect([getSdkContextLimit("p", model), under(model)]).toEqual([undefined, 12_000]);
            restart();
            expect([getSdkContextLimit("p", "m"), under("m")]).toEqual([undefined, undefined]);
            expect(existsSync(cache.savedLimitsPath(HERE))).toBe(false);
        });

        test("a directory with windows under the floor alone takes no other one's place among the saved", async () => {
            const save = async (directory: string, context: number) => {
                restart(directory);
                await refreshModelLimitsFromApi(
                    makeClient([{ id: "p", models: { m: { limit: { context } } } }]),
                );
            };
            for (let n = 0; n < cache.MAX_SAVED_DIRECTORIES; n++) await save(`/work/${n}`, 32_000);
            const folder = dirname(cache.savedLimitsPath(HERE));
            const saved = readdirSync(folder).sort();
            await save("/work/small", 12_000);
            expect(under("m")).toBe(12_000);
            expect(readdirSync(folder).sort()).toEqual(saved);
        });

        test("an answer with a figure under the floor and no limit leaves the limit of a model that it says nothing of", async () => {
            const both = (context: number) => ({ limit: { context } });
            await refreshModelLimitsFromApi(
                makeClient([{ id: "p", models: { a: both(200_000), b: both(32_000) } }]),
            );
            let calls = 0;
            const degraded = (models: Record<string, object>) => ({
                config: {
                    providers: async () => {
                        calls++;
                        return { data: { providers: [{ id: "p", models }] } };
                    },
                },
            });
            // Nothing has read the saved limits ahead of the answer.
            restart();
            const once = { retries: 1, retryDelayMs: 1 };
            await refreshModelLimitsFromApi(degraded({ a: {}, b: both(12_000) }), once);
            expect(calls).toBe(2);
            for (const start of ["warm", "cold"]) {
                if (start === "cold") restart();
                expect([start, getSdkContextLimit("p", "a"), getSdkContextLimit("p", "b")]).toEqual(
                    [start, 200_000, undefined],
                );
                expect(under("b")).toBe(start === "warm" ? 12_000 : undefined);
            }
            // Each answer with usage asks again as long as that is so.
            for (const count of [3, 4]) {
                await refreshModelLimitsAfterAuthOnce(degraded({ a: {}, b: both(12_000) }));
                expect(calls).toBe(count);
            }
            // With a figure for each model it is a whole answer.
            await refreshModelLimitsFromApi(degraded({ a: both(8_192), b: both(12_000) }), once);
            expect([calls, getSdkContextLimit("p", "a"), under("a")]).toEqual([
                5,
                undefined,
                8_192,
            ]);
        });

        test("such an answer leaves the modes of that model, and the figure of a tag under the floor", async () => {
            const models = {
                m: { limit: { context: 200_000 }, experimental: { modes: { fast: {} } } },
                "m:tag": { limit: { context: 12_000 } },
                b: { limit: { context: 32_000 } },
            };
            await refreshModelLimitsFromApi(makeClient([{ id: "p", models }]));
            const degraded = { m: {}, "m:tag": {}, b: { limit: { context: 8_192 } } };
            await refreshModelLimitsFromApi(makeClient([{ id: "p", models: degraded }]));
            const read = Object.fromEntries(
                ["m", "m-fast", "m:tag", "b"].map((model) => [
                    model,
                    getSdkContextLimit("p", model) ?? under(model),
                ]),
            );
            expect(read).toEqual({ m: 200_000, "m-fast": 200_000, "m:tag": 12_000, b: 8_192 });
        });

        test("an answer with no limit in it leaves the limit of a model or a provider that it does not name", async () => {
            const row = (context: number) => ({ limit: { context } });
            const cloud = { id: "cloud", models: { x: row(200_000) } };
            await refreshModelLimitsFromApi(
                makeClient([cloud, { id: "p", models: { b: row(32_000), c: row(64_000) } }]),
            );
            // OpenCode starts with the local provider alone, and nothing has read the saved limits yet.
            restart();
            let calls = 0;
            const providers = async () => {
                calls++;
                return { data: { providers: [{ id: "p", models: { b: row(12_000) } }] } };
            };
            const again = { retries: 1, retryDelayMs: 1 };
            await refreshModelLimitsFromApi({ config: { providers } }, again);
            for (const start of ["warm", "cold"]) {
                if (start === "cold") restart();
                const limitsNow = [
                    getSdkContextLimit("cloud", "x"),
                    getSdkContextLimit("p", "c"),
                    getSdkContextLimit("p", "b"),
                ];
                expect([start, ...limitsNow]).toEqual([start, 200_000, 64_000, undefined]);
            }
            // The user can have taken them out, so the list is not asked for again.
            expect(calls).toBe(1);
        });

        test("no limit that a refusal states is read for a model under the floor", async () => {
            const models = {
                m: { limit: { context: 12_000 } },
                capped: { limit: { context: 12_000, input: 8_000 } },
            };
            await refreshModelLimitsFromApi(makeClient([{ id: "p", models }]));
            for (const reservation of ["default", "none"] as const)
                for (const detectedLimitProvenance of ["combined", "prompt_only"] as const) {
                    const read = (model: string) =>
                        getSdkContextLimit("p", model, 9_000, {
                            reservation,
                            detectedLimitProvenance,
                        });
                    expect([read("m"), read("capped")]).toEqual([undefined, 8_000]);
                }
        });

        test("a window that the overlay states is not read for a model under the floor", async () => {
            const path = join(process.env.XDG_DATA_HOME as string, "overlay.json");
            const enforced = {
                value: { kind: "stated", value: 32_000 },
                grade: "measured",
                units: "provider",
                boundary: "Observed",
                source_ref: "made up",
                observed_at: "2026-12-29",
            };
            const facts = { "window.enforced": enforced };
            const cells = ["m", "large"].map((model_id) => ({ provider_id: "p", model_id, facts }));
            writeFileSync(
                path,
                JSON.stringify({
                    schema: "fusiform-window-overlay/v1",
                    generated_at: "2026-12-29",
                    minted_provider_ids: [],
                    cells,
                }),
            );
            setWindowOverlayPath(path);
            try {
                const models = {
                    m: { limit: { context: 12_000 } },
                    large: { limit: { context: 200_000 } },
                };
                await refreshModelLimitsFromApi(makeClient([{ id: "p", models }]));
                expect(getSdkWindowGeometry("p", "large")?.usableSoft).toBe(32_000);
                expect([getSdkWindowGeometry("p", "m"), under("m")]).toEqual([undefined, 12_000]);
            } finally {
                setWindowOverlayPath(undefined);
            }
        });
    });

    describe("persisted cache (cold start)", () => {
        test("seeds from the persisted file after a clear (restart simulation)", async () => {
            await refreshModelLimitsFromApi(
                makeClient([{ id: "openai", models: { "gpt-5.5": { limit: { input: 272000 } } } }]),
            );
            expect(getSdkContextLimit("openai", "gpt-5.5")).toBe(272000);
            expect(getSdkInputLimit("openai", "gpt-5.5")).toBe(272000);

            // With no in-memory cache, the next lookup seeds from `XDG_DATA_HOME`.
            // The cache file remains under `XDG_DATA_HOME`; the next lookup seeds from disk.
            restart();
            expect(limits.table).toBeNull();
            expect(getSdkContextLimit("openai", "gpt-5.5")).toBe(272000);
            expect(limits.table).not.toBeNull();
        });

        const saveFor = async (directory: string, context: number) => {
            restart(directory);
            await refreshModelLimitsFromApi(
                makeClient([{ id: "local", models: { m: { limit: { context } } } }]),
            );
        };

        test("no table is saved, read or dropped behind a link in the place of the folder", async () => {
            const saved = cache.savedLimitsPath("/work/linked-folder");
            await saveFor("/work/linked-folder", 32_000);
            const moved = join(tempDir, "disk");
            renameSync(dirname(saved), moved);
            leaveLink(dirname(saved), moved);
            // The name that a save here gives the file that it writes first.
            const first = `${basename(saved)}.${process.pid}.tmp`;
            writeFileSync(join(moved, first), "hers");
            restart("/work/linked-folder");
            expect(getSdkContextLimit("local", "m")).toBeUndefined();
            await saveFor("/work/linked-folder", 64_000);
            expect(readdirSync(moved).sort()).toEqual([basename(saved), first]);
            rmSync(dirname(saved));
            renameSync(moved, dirname(saved));
            restart("/work/linked-folder");
            expect(getSdkContextLimit("local", "m")).toBe(32_000);
        });

        test("a directory starts with the limits it saved itself and never with another's", async () => {
            await saveFor("/work/a", 32_000);
            await saveFor("/work/b", 64_000);
            restart("/work/a");
            expect(getSdkContextLimit("local", "m")).toBe(32_000);
            restart("/work/b");
            expect(getSdkContextLimit("local", "m")).toBe(64_000);
            restart("/work/c");
            expect(getSdkContextLimit("local", "m")).toBeUndefined();
        });

        test.each([
            ["beside the window", { context: 32_000, input: 8_000, output: 8_000 }],
            ["alone", { input: 8_000, output: 8_000 }],
        ])("a prompt cap below the floor for a window counts %s, before and behind a restart", async (_where, limit) => {
            await refreshModelLimitsFromApi(
                makeClient([{ id: "local", models: { m: { limit } } }]),
            );
            for (const start of ["warm", "cold"]) {
                if (start === "cold") restart();
                const geometry = getSdkWindowGeometry("local", "m");
                const unreserved = getSdkContextLimit("local", "m", undefined, {
                    reservation: "none",
                });
                expect({
                    start,
                    soft: geometry?.usableSoft,
                    hard: geometry?.usableHard,
                    unreserved,
                    input: getSdkInputLimit("local", "m"),
                }).toEqual({
                    start,
                    soft: 8_000,
                    hard: 8_000,
                    unreserved: 8_000,
                    input: 8_000,
                });
            }
        });

        test("a prompt cap that no provider has is ignored, and the window alone decides", async () => {
            for (const input of [0, -16_000, Number.NaN, 16_000.5, 1_023, 5_000_000]) {
                const limit = { context: 32_000, input, output: 8_000 };
                await refreshModelLimitsFromApi(
                    makeClient([{ id: "local", models: { m: { limit } } }]),
                );
                expect([input, getSdkContextLimit("local", "m")]).toEqual([input, 24_000]);
                expect(getSdkInputLimit("local", "m")).toBeUndefined();
            }
        });

        test("keeps the file it has just written where the clock of the others ran ahead", async () => {
            const ahead = Date.now() / 1000 + 86_400;
            for (let n = 0; n < cache.MAX_SAVED_DIRECTORIES; n++) {
                await saveFor(`/work/${n}`, 32_000);
                utimesSync(cache.savedLimitsPath(`/work/${n}`), ahead + n, ahead + n);
            }
            await saveFor("/work/new", 64_000);
            restart("/work/new");
            expect(getSdkContextLimit("local", "m")).toBe(64_000);
            const folder = dirname(cache.savedLimitsPath("/work/new"));
            expect(readdirSync(folder)).toHaveLength(cache.MAX_SAVED_DIRECTORIES);
        });

        test("a saved file that is a link or too large counts as none, and OpenCode's answer replaces it", async () => {
            const saved = cache.savedLimitsPath(HERE);
            const row = JSON.stringify({ "local/m": { limit: 32_000, contextLimit: 32_000 } });
            const elsewhere = join(tempDir, "elsewhere.json");
            mkdirSync(dirname(saved), { recursive: true });
            writeFileSync(elsewhere, row);
            for (const put of [
                () => symlinkSync(elsewhere, saved),
                () => writeFileSync(saved, row.padEnd(16 * 1024 * 1024 + 1)),
            ]) {
                rmSync(saved, { force: true });
                put();
                restart();
                expect(getSdkContextLimit("local", "m")).toBeUndefined();
                await saveFor(HERE, 64_000);
                restart();
                expect(getSdkContextLimit("local", "m")).toBe(64_000);
            }
            expect(readFileSync(elsewhere, "utf8")).toBe(row);
        });

        test.skipIf(process.platform === "win32")(
            "a pipe in place of the saved file does not hold the lookup",
            () => {
                const saved = cache.savedLimitsPath(HERE);
                mkdirSync(dirname(saved), { recursive: true });
                execFileSync("mkfifo", [saved]);
                const module = join(import.meta.dir, "models-dev-cache.ts");
                const script = `const cache = await import(${JSON.stringify(module)});
                    const limits = cache.createModelLimits(${JSON.stringify(HERE)});
                    console.log(String(cache.getSdkInputLimit(limits, "local", "m")));`;
                // In this process a read that blocks would stop the test and not fail it.
                const child = Bun.spawnSync({
                    cmd: [process.execPath, "-e", script],
                    env: { ...process.env, XDG_DATA_HOME: tempDir },
                    stdout: "pipe",
                    stderr: "pipe",
                    timeout: 4_000,
                });
                expect(child.stdout.toString().trim()).toBe("undefined");
            },
        );

        test("keeps the limits of the directories that were refreshed last", async () => {
            const paths: string[] = [];
            // Neither a file with another beginning, nor one that another process is writing, nor a link counts or goes.
            const linked = cache.savedLimitsPath("/work/linked");
            const others = [
                "backup-0123456789abcdef.json",
                `${basename(cache.savedLimitsPath("/work/x"))}.1.tmp`,
            ].map((name) => join(dirname(linked), name));
            mkdirSync(dirname(linked), { recursive: true });
            for (const path of others) {
                writeFileSync(path, "{}");
                utimesSync(path, 0, 0);
            }
            symlinkSync(others[0] as string, linked);
            others.push(linked);
            for (let n = 0; n <= cache.MAX_SAVED_DIRECTORIES; n++) {
                const path = cache.savedLimitsPath(`/work/${n}`);
                paths.push(path);
                await saveFor(`/work/${n}`, 32_000);
                utimesSync(path, n, n);
            }
            const gone = [...others, ...paths].filter((path) => !existsSync(path));
            expect(gone).toEqual(paths.slice(0, 1));
        });

        test("does not persist or seed insane values", async () => {
            await refreshModelLimitsFromApi(
                makeClient([
                    {
                        id: "p",
                        models: {
                            good: { limit: { context: 200000 } },
                            bad: { limit: { context: 6748 } },
                        },
                    },
                ]),
            );
            restart();
            expect(getSdkContextLimit("p", "good")).toBe(200000);
            expect(getSdkContextLimit("p", "bad")).toBeUndefined();
        });

        test.skipIf(process.platform === "win32")(
            "a stale temp file with loose permissions does not leak onto the cache file",
            async () => {
                const target = cache.savedLimitsPath(HERE);
                const tmp = `${target}.${process.pid}.tmp`;
                mkdirSync(dirname(target), { recursive: true });
                writeFileSync(tmp, "{}", { mode: 0o644 });
                chmodSync(tmp, 0o644);

                await refreshModelLimitsFromApi(
                    makeClient([{ id: "p", models: { m: { limit: { context: 200000 } } } }]),
                );

                expect(statSync(target).mode & 0o777).toBe(0o600);
                expect(existsSync(tmp)).toBe(false);
            },
        );

        test("a failed rename leaves no temp file behind", async () => {
            const target = cache.savedLimitsPath(HERE);
            const tmp = `${target}.${process.pid}.tmp`;
            // A non-empty directory at the target path makes `renameSync` throw.
            mkdirSync(join(target, "occupied"), { recursive: true });

            await refreshModelLimitsFromApi(
                makeClient([{ id: "p", models: { m: { limit: { context: 200000 } } } }]),
            );

            expect(existsSync(tmp)).toBe(false);
            expect(getSdkContextLimit("p", "m")).toBe(200000);
        });
    });

    describe("after-auth re-warm (once per instance)", () => {
        // Startup warming can cache pre-auth limits; the first authenticated usage event refreshes and persists the auth-resolved cap once.
        // Startup warming can cache pre-auth limits; the first authenticated usage event refreshes and persists the auth-resolved cap once.
        // Startup warming can cache pre-auth limits; the first authenticated usage event refreshes and persists the auth-resolved cap once.
        // Startup warming can cache pre-auth limits; the first authenticated usage event refreshes and persists the auth-resolved cap once.
        function makeCountingClient(input: number) {
            let calls = 0;
            return {
                client: {
                    config: {
                        providers: async () => {
                            calls++;
                            return {
                                data: {
                                    providers: [
                                        {
                                            id: "openai",
                                            models: { "gpt-5.5": { limit: { input } } },
                                        },
                                    ],
                                },
                            };
                        },
                    },
                },
                calls: () => calls,
            };
        }

        test("re-warm overwrites a stale pre-auth limit and runs only once per instance", async () => {
            await refreshModelLimitsFromApi(
                makeClient([{ id: "openai", models: { "gpt-5.5": { limit: { input: 922000 } } } }]),
            );
            expect(getSdkContextLimit("openai", "gpt-5.5")).toBe(922000);

            const { client, calls } = makeCountingClient(272000);
            await refreshModelLimitsAfterAuthOnce(client);
            expect(getSdkContextLimit("openai", "gpt-5.5")).toBe(272000);
            expect(calls()).toBe(1);

            // Subsequent usage events are a no-op (latch held).
            await refreshModelLimitsAfterAuthOnce(client);
            await refreshModelLimitsAfterAuthOnce(client);
            expect(calls()).toBe(1);
        });

        test("a failed re-warm resets the latch so a later usage event retries", async () => {
            let calls = 0;
            const flaky = {
                config: {
                    providers: async () => {
                        calls++;
                        // An empty payload does not warm the cache.
                        if (calls === 1) return { data: { providers: [] } };
                        return {
                            data: {
                                providers: [
                                    {
                                        id: "openai",
                                        models: { "gpt-5.5": { limit: { input: 272000 } } },
                                    },
                                ],
                            },
                        };
                    },
                },
            };
            await refreshModelLimitsAfterAuthOnce(flaky);
            expect(getSdkContextLimit("openai", "gpt-5.5")).toBeUndefined();
            // A failure resets the latch, so the next event retries and succeeds.
            await refreshModelLimitsAfterAuthOnce(flaky);
            expect(getSdkContextLimit("openai", "gpt-5.5")).toBe(272000);
            expect(calls).toBe(2);
        });

        test("a timed-out metadata waiter leaves shared model initialization alive", async () => {
            restart(HERE, 20);
            const data = {
                data: {
                    providers: [
                        { id: "openai", models: { "gpt-5.5": { limit: { input: 272000 } } } },
                    ],
                },
            };
            let resolve = (_value: typeof data) => {};
            let reject = (_reason: Error) => {};
            const initialization = new Promise<typeof data>((yes, no) => {
                resolve = yes;
                reject = no;
            });
            const modelCaller = initialization.then(
                () => true,
                () => false,
            );
            let calls = 0;
            let signal: AbortSignal | undefined;
            const client = {
                config: {
                    providers: (options?: { signal?: AbortSignal }) => {
                        calls++;
                        signal = options?.signal;
                        signal?.addEventListener(
                            "abort",
                            () => reject(new Error("shared initialization interrupted")),
                            { once: true },
                        );
                        return initialization;
                    },
                },
            };
            await refreshModelLimitsAfterAuthOnce(client);
            expect(signal?.aborted ?? false).toBe(false);
            resolve(data);
            expect(await modelCaller).toBe(true);
            expect(getSdkContextLimit("openai", "gpt-5.5")).toBeUndefined();
            await refreshModelLimitsAfterAuthOnce(client);
            expect(calls).toBe(2);
            expect(getSdkContextLimit("openai", "gpt-5.5")).toBe(272000);
        });

        test("stops post-auth retries after two provider timeouts", async () => {
            restart(HERE, 10);
            let calls = 0;
            const client = {
                config: {
                    providers: (_options?: { signal?: AbortSignal }) => {
                        calls++;
                        return new Promise<never>(() => {});
                    },
                },
            };

            await refreshModelLimitsAfterAuthOnce(client);
            await refreshModelLimitsAfterAuthOnce(client);
            await refreshModelLimitsAfterAuthOnce(client);

            expect(calls).toBe(2);
        });
    });

    describe("startup retry", () => {
        test("retries when the provider payload is empty, then succeeds", async () => {
            let calls = 0;
            const client = {
                config: {
                    providers: async () => {
                        calls++;
                        if (calls === 1) return { data: { providers: [] } };
                        return {
                            data: {
                                providers: [
                                    { id: "p", models: { m: { limit: { context: 200000 } } } },
                                ],
                            },
                        };
                    },
                },
            };
            await refreshModelLimitsFromApi(client, { retries: 2, retryDelayMs: 1 });
            expect(calls).toBe(2);
            expect(getSdkContextLimit("p", "m")).toBe(200000);
        });

        test("stops early on first successful load (no wasted retries)", async () => {
            let calls = 0;
            const client = {
                config: {
                    providers: async () => {
                        calls++;
                        return {
                            data: {
                                providers: [
                                    { id: "p", models: { m: { limit: { context: 200000 } } } },
                                ],
                            },
                        };
                    },
                },
            };
            await refreshModelLimitsFromApi(client, { retries: 3, retryDelayMs: 1 });
            expect(calls).toBe(1);
        });
    });

    test("tolerates empty / malformed / thrown responses without populating", async () => {
        await refreshModelLimitsFromApi({
            config: { providers: async () => ({ data: undefined }) },
        });
        expect(limits.table).toBeNull();

        await refreshModelLimitsFromApi({
            config: { providers: async () => ({ data: { providers: "not an array" } }) },
        });
        expect(limits.table).toBeNull();

        await refreshModelLimitsFromApi({
            config: {
                providers: async () => {
                    throw new Error("network error");
                },
            },
        });
        expect(limits.table).toBeNull();
    });

    test("repeated refreshes replace cache state without corruption", async () => {
        const clientA = makeClient([
            {
                id: "p",
                models: {
                    m1: { limit: { context: 200000 } },
                    m2: { limit: { context: 200000 } },
                    m3: { limit: { context: 200000 } },
                },
            },
        ]);
        const clientB = makeClient([
            {
                id: "p",
                models: { m1: { limit: { context: 200000 } }, m2: { limit: { context: 200000 } } },
            },
        ]);

        await refreshModelLimitsFromApi(clientA);
        expect(limits.table?.size).toBe(3);
        await refreshModelLimitsFromApi(clientB);
        expect(limits.table?.size).toBe(2);
        await refreshModelLimitsFromApi(clientA);
        expect(limits.table?.size).toBe(3);

        expect(getSdkContextLimit("p", "m1")).toBe(200000);
        expect(getSdkContextLimit("p", "m3")).toBe(200000);
    });

    test("a payload with providers but no usable model keeps the last-known-good cache", async () => {
        await refreshModelLimitsFromApi(
            makeClient([{ id: "p", models: { m: { limit: { context: 200_000 } } } }]),
        );
        expect(limits.table?.size).toBe(1);

        let calls = 0;
        const degraded = {
            config: {
                providers: async () => {
                    calls++;
                    return { data: { providers: [{ id: "p", models: { m: {} } }] } };
                },
            },
        };
        await refreshModelLimitsFromApi(degraded, { retries: 1, retryDelayMs: 1 });
        expect(calls).toBe(2);
        expect(limits.table?.size).toBe(1);
        expect(getSdkContextLimit("p", "m")).toBe(200_000);

        // The persisted file was not overwritten with an empty map either.
        restart();
        expect(getSdkContextLimit("p", "m")).toBe(200_000);
    });

    test("a stale startup response cannot overwrite a later authenticated refresh", async () => {
        let releaseStartup: (() => void) | undefined;
        const startupClient = {
            config: {
                providers: () =>
                    new Promise<{ data: { providers: unknown[] } }>((resolve) => {
                        releaseStartup = () =>
                            resolve({
                                data: {
                                    providers: [
                                        {
                                            id: "openai",
                                            models: { "gpt-5.5": { limit: { input: 922_000 } } },
                                        },
                                    ],
                                },
                            });
                    }),
            },
        };
        const startup = refreshModelLimitsFromApi(startupClient);
        await refreshModelLimitsAfterAuthOnce(
            makeClient([{ id: "openai", models: { "gpt-5.5": { limit: { input: 272_000 } } } }]),
        );
        expect(getSdkContextLimit("openai", "gpt-5.5")).toBe(272_000);

        releaseStartup?.();
        await startup;
        expect(getSdkContextLimit("openai", "gpt-5.5")).toBe(272_000);
        // The latch stays held; the stale result did not count as a failure.
        restart();
        expect(getSdkContextLimit("openai", "gpt-5.5")).toBe(272_000);
    });

    test("an answer to one directory that comes late counts there and leaves another's limits", async () => {
        const [here, there] = [cache.createModelLimits(), cache.createModelLimits()];
        const naming = (context: number) => [
            { id: "local", models: { m: { limit: { context } } } },
        ];
        const late = Promise.withResolvers<{ data: { providers: unknown[] } }>();
        const older = cache.refreshModelLimitsFromApi(here, {
            config: { providers: () => late.promise },
        });
        await cache.refreshModelLimitsAfterAuthOnce(there, makeClient(naming(64_000)));
        late.resolve({ data: { providers: naming(32_000) } });
        await older;
        expect(cache.getSdkContextLimit(here, "local", "m")).toBe(32_000);
        expect(cache.getSdkContextLimit(there, "local", "m")).toBe(64_000);
    });

    test("an answer that comes too late for the limits still names the providers, with the number of its request", async () => {
        const slow = cache.createModelLimits(undefined, 10);
        const named: unknown[] = [];
        slow.onProviders = (providers, request) => named.push([providers, request]);
        const providers = [{ id: "local", models: { m: { limit: { context: 32_000 } } } }];
        const late = Promise.withResolvers<{ data: { providers: unknown[] } }>();
        await cache.refreshModelLimitsFromApi(slow, { config: { providers: () => late.promise } });
        expect(named).toEqual([]);
        late.resolve({ data: { providers } });
        await Bun.sleep(0);
        expect(named).toEqual([[providers, 1]]);
        // A provider can also be none any more, and the list says so. The limits go on by the last one that names any.
        await cache.refreshModelLimitsFromApi(slow, makeClient([]));
        await cache.refreshModelLimitsFromApi(slow, makeClient(providers));
        expect(named).toEqual([
            [providers, 1],
            [[], 2],
            [providers, 3],
        ]);
        cache.endModelLimits(slow);
        await cache.refreshModelLimitsFromApi(slow, makeClient(providers));
        expect(named).toHaveLength(3);
    });

    test("an empty list takes back what the address source said, and leaves the limits as they were", async () => {
        const limits = cache.createModelLimits(undefined, 1_000);
        const source = openCodeAddressSource(async () => {}, {});
        limits.onProviders = source.found;
        const stated = () => statedAddresses("/a", source, movedAddresses("/a", source));
        const api = { url: "", npm: "@ai-sdk/google" };
        const google = [
            { id: "google", options: {}, models: { m: { api, limit: { context: 32_000 } } } },
        ];
        await cache.refreshModelLimitsFromApi(limits, makeClient(google));
        expect(stated()).toEqual({ google: "not_moved" });
        const late = Promise.withResolvers<{ data: { providers: unknown[] } }>();
        const older = cache.refreshModelLimitsFromApi(limits, {
            config: { providers: () => late.promise },
        });
        await cache.refreshModelLimitsFromApi(limits, makeClient([]));
        late.resolve({ data: { providers: google } });
        await older;
        expect([source.current(), stated()]).toEqual([undefined, {}]);
        expect(cache.getSdkContextLimit(limits, "google", "m")).toBe(32_000);
        await cache.refreshModelLimitsFromApi(limits, makeClient(google));
        expect(stated()).toEqual({ google: "not_moved" });
    });

    test("no more than four reads of an instance hang at a time", async () => {
        const slow = cache.createModelLimits(undefined, 1);
        let asked = 0;
        const hanging: ((answer: unknown) => void)[] = [];
        const client = {
            config: {
                providers: () => {
                    asked += 1;
                    return new Promise<unknown>((resolve) => hanging.push(resolve));
                },
            },
        };
        for (let question = 0; question < 6; question += 1)
            await cache.refreshModelLimitsFromApi(slow, client);
        expect(asked).toBe(4);
        hanging[0]?.({ data: { providers: [] } });
        await Bun.sleep(0);
        await cache.refreshModelLimitsFromApi(slow, client);
        expect(asked).toBe(5);
    });

    test("four reads that are never answered end a minute behind the last one, and the next answer counts", async () => {
        const slow = cache.createModelLimits(undefined, 1);
        const named: number[] = [];
        slow.onProviders = (_providers, request) => named.push(request);
        // A whole number, since the sum of a broken one and a minute can lie a hair under it.
        const first = Math.ceil(performance.now());
        const clock = spyOn(performance, "now").mockReturnValue(first);
        let asked = 0;
        const client = {
            config: {
                providers: () => {
                    asked += 1;
                    return asked < 5
                        ? new Promise<unknown>(() => {})
                        : Promise.resolve({ data: { providers: [{ id: "openai", models: {} }] } });
                },
            },
        };
        try {
            for (let question = 0; question < 4; question += 1)
                await cache.refreshModelLimitsFromApi(slow, client);
            clock.mockReturnValue(first + 59_000);
            await cache.refreshModelLimitsFromApi(slow, client);
            expect([asked, named]).toEqual([4, []]);
            clock.mockReturnValue(first + 60_000);
            await cache.refreshModelLimitsFromApi(slow, client);
            expect([asked, named]).toEqual([5, [5]]);
        } finally {
            clock.mockRestore();
        }
    });

    test("a startup retry is skipped once an authenticated refresh applied during the delay", async () => {
        let calls = 0;
        const startupClient = {
            config: {
                providers: async () => {
                    calls++;
                    if (calls === 1) return { data: { providers: [] } };
                    return {
                        data: {
                            providers: [
                                {
                                    id: "openai",
                                    models: { "gpt-5.5": { limit: { input: 922_000 } } },
                                },
                            ],
                        },
                    };
                },
            },
        };
        const startup = refreshModelLimitsFromApi(startupClient, {
            retries: 2,
            retryDelayMs: 50,
        });
        await new Promise((resolve) => setTimeout(resolve, 5));
        await refreshModelLimitsAfterAuthOnce(
            makeClient([{ id: "openai", models: { "gpt-5.5": { limit: { input: 272_000 } } } }]),
        );
        await startup;
        expect(calls).toBe(1);
        expect(getSdkContextLimit("openai", "gpt-5.5")).toBe(272_000);
    });

    test("a startup retry is skipped when an authenticated refresh is still in flight", async () => {
        let startupCalls = 0;
        const startupClient = {
            config: {
                providers: async () => {
                    startupCalls++;
                    if (startupCalls === 1) return { data: { providers: [] } };
                    return {
                        data: {
                            providers: [
                                {
                                    id: "openai",
                                    models: { "gpt-5.5": { limit: { input: 922_000 } } },
                                },
                            ],
                        },
                    };
                },
            },
        };
        let releaseAuth: (() => void) | undefined;
        const authClient = {
            config: {
                providers: () =>
                    new Promise<{ data: { providers: unknown[] } }>((resolve) => {
                        releaseAuth = () =>
                            resolve({
                                data: {
                                    providers: [
                                        {
                                            id: "openai",
                                            models: { "gpt-5.5": { limit: { input: 272_000 } } },
                                        },
                                    ],
                                },
                            });
                    }),
            },
        };
        const startup = refreshModelLimitsFromApi(startupClient, {
            retries: 2,
            retryDelayMs: 50,
        });
        await new Promise((resolve) => setTimeout(resolve, 5));
        // Auth starts during the retry delay and is still pending when the delay ends.
        const auth = refreshModelLimitsAfterAuthOnce(authClient);
        await startup;
        expect(startupCalls).toBe(1);
        releaseAuth?.();
        await auth;
        expect(getSdkContextLimit("openai", "gpt-5.5")).toBe(272_000);
    });

    test("a pre-carved input cap is reported as an input cap, not an output reserve", async () => {
        await refreshModelLimitsFromApi(
            makeClient([
                {
                    id: "anthropic",
                    models: {
                        m: { limit: { context: 200_000, input: 150_000, output: 64_000 } },
                    },
                },
            ]),
        );
        const geometry = getSdkWindowGeometry("anthropic", "m");
        expect(geometry?.usableSoft).toBe(150_000);
        expect(geometry?.derivation).toMatchObject({
            window: 200_000,
            reserve: 50_000,
            reserveSource: "input_cap",
        });
        expect(formatWindowDerivationLine(0, geometry as NonNullable<typeof geometry>)).toContain(
            "50k input cap",
        );
    });

    test("an explicit catalog row beats a derived experimental mode in either order", async () => {
        const explicit = { limit: { context: 128_000 } };
        const parent = {
            limit: { context: 1_050_000, input: 922_000 },
            experimental: { modes: { fast: {} } },
        };
        for (const models of [
            { "gpt-fast": explicit, gpt: parent },
            { gpt: parent, "gpt-fast": explicit },
        ]) {
            restart();
            await refreshModelLimitsFromApi(makeClient([{ id: "openai", models }]));
            expect(
                getSdkContextLimit("openai", "gpt-fast", undefined, { reservation: "none" }),
            ).toBe(128_000);
            expect(getSdkContextLimit("openai", "gpt")).toBe(922_000);
        }
    });

    test("vision detection requires an affirmative modality, not a field name", async () => {
        await refreshModelLimitsFromApi(
            makeClient([
                {
                    id: "p",
                    models: {
                        "list-image": {
                            limit: { context: 200_000 },
                            modalities: { input: ["text", "image"], output: ["text"] },
                        },
                        "list-text": {
                            limit: { context: 200_000 },
                            modalities: { input: ["text"], output: ["text"] },
                        },
                        "cap-true": {
                            limit: { context: 200_000 },
                            capabilities: { input: { text: true, image: true } },
                        },
                        "cap-false": {
                            limit: { context: 200_000 },
                            capabilities: { vision: false, input: { image: false } },
                        },
                        "input-false": {
                            limit: { context: 200_000 },
                            input: { image: false },
                        },
                        "image-output-only": {
                            limit: { context: 200_000 },
                            modalities: { input: ["text"], output: ["text", "image"] },
                        },
                        "cap-output-only": {
                            limit: { context: 200_000 },
                            capabilities: { input: { image: false }, output: { image: true } },
                        },
                    },
                },
            ]),
        );
        expect(modelSupportsVision("p", "list-image")).toBe(true);
        expect(modelSupportsVision("p", "cap-true")).toBe(true);
        expect(modelSupportsVision("p", "list-text")).toBe(false);
        expect(modelSupportsVision("p", "cap-false")).toBe(false);
        expect(modelSupportsVision("p", "input-false")).toBe(false);
        expect(modelSupportsVision("p", "image-output-only")).toBe(false);
        expect(modelSupportsVision("p", "cap-output-only")).toBe(false);
    });

    test("an exact tagged vision entry ends the lookup even when it is false", async () => {
        await refreshModelLimitsFromApi(
            makeClient([
                {
                    id: "ollama-cloud",
                    models: {
                        m: {
                            limit: { context: 200_000 },
                            modalities: { input: ["text", "image"], output: ["text"] },
                        },
                        "m:text": {
                            limit: { context: 200_000 },
                            modalities: { input: ["text"], output: ["text"] },
                        },
                    },
                },
            ]),
        );
        expect(modelSupportsVision("ollama-cloud", "m")).toBe(true);
        expect(modelSupportsVision("ollama-cloud", "m:other")).toBe(true);
        expect(modelSupportsVision("ollama-cloud", "m:text")).toBe(false);
    });

    test("the hard limit is capped at a catalog input limit without a detection", async () => {
        await refreshModelLimitsFromApi(
            makeClient([
                {
                    id: "openai-codex",
                    models: {
                        "gpt-5.6-sol": {
                            limit: { context: 400_000, input: 272_000, output: 128_000 },
                        },
                    },
                },
            ]),
        );
        const geometry = getSdkWindowGeometry("openai-codex", "gpt-5.6-sol");
        expect(geometry?.usableSoft).toBe(272_000);
        expect(geometry?.usableHard).toBe(272_000);
    });

    test("Pi never reads the persisted cache even when a Pi cache file exists", async () => {
        restart();
        _resetHarnessForTesting();
        setHarness("pi");
        try {
            const saved = cache.savedLimitsPath(HERE);
            mkdirSync(dirname(saved), { recursive: true });
            writeFileSync(
                saved,
                JSON.stringify({
                    "p/m": { limit: 200_000, contextLimit: 200_000, inputLimit: 150_000 },
                }),
            );
            expect(getSdkContextLimit("p", "m")).toBeUndefined();
            expect(
                getSdkContextLimit("p", "m", undefined, { reservation: "none" }),
            ).toBeUndefined();
            expect(getSdkWindowGeometry("p", "m")).toBeUndefined();
            expect(getSdkInputLimit("p", "m")).toBeUndefined();
            expect(limits.table).toBeNull();
        } finally {
            _resetHarnessForTesting();
        }
    });

    test("a null persisted entry is skipped without dropping the rest of the seed", async () => {
        const saved = cache.savedLimitsPath(HERE);
        mkdirSync(dirname(saved), { recursive: true });
        writeFileSync(
            saved,
            JSON.stringify({
                "p/broken": null,
                "p/valid": { limit: 200_000, contextLimit: 200_000, outputLimit: 32_000 },
            }),
        );
        restart();
        expect(getSdkContextLimit("p", "valid")).toBe(200_000 - 32_000);
        expect(getSdkContextLimit("p", "broken")).toBeUndefined();
    });
});

describe("getSdkContextLimit prompt_only pre-carve arm", () => {
    // A `prompt_only` detected limit uses the input arm and does not subtract output reservation.
    // Combined detections narrow raw context before output reservation.
    // Combined detections narrow raw context before output reservation; routing `prompt_only` through the context arm subtracts output reservation twice.
    // Routing `prompt_only` through the context arm subtracts output reservation twice.
    beforeEach(() => restart());
    const seed = () =>
        refreshModelLimitsFromApi({
            config: {
                providers: async () => ({
                    data: {
                        providers: [
                            {
                                id: "anthropic",
                                models: {
                                    "prov-model": {
                                        limit: { context: 200000, output: 64000 },
                                    },
                                },
                            },
                        ],
                    },
                }),
            },
        });

    test("combined detection narrows raw context before reservation", async () => {
        await seed();
        expect(
            getSdkContextLimit("anthropic", "prov-model", 131072, {
                detectedLimitProvenance: "combined",
            }),
        ).toBe(131072 - 32768);
    });

    test("prompt_only with reservation none serves the prompt cap as the native denominator", async () => {
        await seed();
        // With `reservation: "none"`, the input arm returns the provider-enforced prompt cap without consulting the raw window.
        expect(
            getSdkContextLimit("anthropic", "prov-model", 167000, {
                detectedLimitProvenance: "prompt_only",
                reservation: "none",
            }),
        ).toBe(167000);
    });

    test("prompt_only geometry keeps window - reserve = usableSoft and caps the hard wall", async () => {
        await seed();
        const geometry = getSdkWindowGeometry("anthropic", "prov-model", 167_000, {
            detectedLimitProvenance: "prompt_only",
        });
        expect(geometry?.usableSoft).toBe(167_000);
        expect(geometry?.derivation.window).toBe(200_000);
        expect(geometry?.derivation.reserve).toBe(200_000 - 167_000);
        expect((geometry?.derivation.window ?? 0) - (geometry?.derivation.reserve ?? 0)).toBe(
            geometry?.usableSoft ?? -1,
        );
        expect(geometry?.usableHard).toBeLessThanOrEqual(167_000);
    });

    test("a prompt_only detection above the catalog window does not raise the usable limit", async () => {
        await seed();
        const reserved = getSdkContextLimit("anthropic", "prov-model", 500_000, {
            detectedLimitProvenance: "prompt_only",
        });
        const unreserved = getSdkContextLimit("anthropic", "prov-model", 500_000, {
            detectedLimitProvenance: "prompt_only",
            reservation: "none",
        });
        expect(reserved).toBe(200_000 - 50_000);
        expect(unreserved).toBe(200_000);
    });

    test("a prompt_only detection is bounded by a smaller catalog input cap on both arms", async () => {
        restart();
        await refreshModelLimitsFromApi({
            config: {
                providers: async () => ({
                    data: {
                        providers: [
                            {
                                id: "anthropic",
                                models: {
                                    "prov-model": {
                                        limit: { context: 200_000, input: 150_000, output: 64_000 },
                                    },
                                },
                            },
                        ],
                    },
                }),
            },
        });
        expect(
            getSdkContextLimit("anthropic", "prov-model", 167_000, {
                detectedLimitProvenance: "prompt_only",
            }),
        ).toBe(150_000);
        expect(
            getSdkContextLimit("anthropic", "prov-model", 167_000, {
                detectedLimitProvenance: "prompt_only",
                reservation: "none",
            }),
        ).toBe(150_000);
    });
});
