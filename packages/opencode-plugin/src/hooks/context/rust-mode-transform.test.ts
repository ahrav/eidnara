import { afterEach, describe, expect, it, mock, spyOn } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, renameSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import serveGolden from "../../../../../crates/daemon/testdata/codec/serve-native-golden.json";
import { BoundedSessionMap } from "../../shared/bounded-session-map";
import { HostCallError, type HostClient, RouteHandle } from "../../shared/host-client";
import { serializedJsonText } from "../../shared/host-client/serialized-json-body";
import { WIRE_DIGEST } from "../../shared/host-lifecycle/compatibility";
import * as logger from "../../shared/logger";
import { createModelLimits } from "../../shared/models-dev-cache";
import { promptSurfaceConfigIdentity } from "../../shared/prompt-surface";
import { Database } from "../../shared/sqlite";
import { closeQuietly } from "../../shared/sqlite-helpers";
import { deriveWindowGeometry } from "../../shared/window-geometry";
import { asksOfFolder, checkoutTree, folderCounts } from "../../testing/checkout-tree";
import { QUOTA_REFUSAL } from "../../testing/quota-refusal";
import * as editRecipe from "./edit-recipe";
import * as eventResolvers from "./event-resolvers";
import {
    DEFAULT_CONTEXT_LIMIT,
    resolveContextLimit,
    resolveTrustedContextLimit,
} from "./event-resolvers";
import { chargeInvocation } from "./invocation-budget";
import { answersLater, CONNECTION_BACKOFF_CODE, HostModuleTransport } from "./module-transport";
import { MODULE_PAGE_MAX_BYTES } from "./module-wire";
import {
    __rustModeTransformTest,
    createRustModeTransform,
    type RustModeModuleClient,
    type RustModeTransformDeps,
} from "./opencode-transform-adapter";
import { setRawMessageProvider } from "./read-session-chunk";
import { closeReadOnlySessionDb } from "./read-session-db";
import type { RawMessage } from "./read-session-raw";
import { folderUse } from "./session-directory";
import type { MessageLike } from "./tag-content-primitives";
import {
    defaultTransformCaptureAdmission,
    inspectReferenceableMessages,
    TransformCaptureAdmission,
} from "./transform-capture";
import { observePassLedgers, type PassLedger } from "./transform-session-client";

const unregisters: Array<() => void> = [];
const availabilityDataHomes: string[] = [];
const originalXdgDataHome = process.env.XDG_DATA_HOME;

afterEach(() => {
    closeReadOnlySessionDb();
    for (const unregister of unregisters.splice(0)) unregister();
    for (const dataHome of availabilityDataHomes.splice(0)) {
        rmSync(dataHome, { recursive: true, force: true });
    }
    if (originalXdgDataHome === undefined) delete process.env.XDG_DATA_HOME;
    else process.env.XDG_DATA_HOME = originalXdgDataHome;
    expect(defaultTransformCaptureAdmission.activePasses).toBe(0);
    expect(defaultTransformCaptureAdmission.chargedBytes).toBe(0);
});

type RawRow = {
    id: string;
    timeCreated: number;
    contributesOrdinal: true;
    hasValidInfo: true;
};

function rawRows(count: number): RawRow[] {
    return Array.from({ length: count }, (_, index) => ({
        id: `m-${index + 1}`,
        timeCreated: index + 1,
        contributesOrdinal: true,
        hasValidInfo: true,
    }));
}

function installRawRows(sessionId: string, rows: RawRow[]): void {
    unregisters.push(
        setRawMessageProvider(sessionId, {
            readMessages: () => rows as unknown as RawMessage[],
            readMessageOrdinalPage: (after, limit) =>
                rows
                    .filter(
                        (row) =>
                            !after ||
                            row.timeCreated > after.timeCreated ||
                            (row.timeCreated === after.timeCreated && row.id > after.id),
                    )
                    .slice(0, limit),
        }),
    );
}

function rowMessages(
    sessionId: string,
    rows: RawRow[],
    text = (row: RawRow) => `message ${row.id}`,
): MessageLike[] {
    return rows.map((row) => ({
        info: { id: row.id, role: "user", sessionID: sessionId },
        parts: [{ type: "text", text: text(row) }],
    }));
}

const makeMessages = (sessionId: string): MessageLike[] =>
    rowMessages(sessionId, rawRows(1), () => "hello");

function makeDeps(): RustModeTransformDeps {
    return {
        client: {
            app: { agents: async () => ({ data: [] }) },
            session: { get: async () => ({ data: { directory: "/tmp/project" } }) },
        } as never,
        contextUsageMap: new BoundedSessionMap(8),
        protectedTags: 4,
        clearReasoningAge: 50,
        cacheTtl: "5m",
        directory: "/tmp/project",
        sessionDirectoryBySession: new Map(),
        isSubagentSession: () => false,
        systemPromptHashFor: () => "",
        reduceOff: false,
    };
}

let recipeOutputCounter = 0;

/** What an answer says beside its recipe where the daemon leaves the folding to OpenCode. */
const LEFT_TO_OPENCODE = { history_summarizer: { no_fire: "native_authority" } };

/**
 * A daemon answer that inserts `output` whole, bound to the request's base revision. Tests that
 * exercise `previous` keeps build their operations by hand.
 */
/** As a daemon of this build names its list, the project and the block's rows beside a block. No list of these tests holds the entry. */
const PROJECT_NAMED = {
    taken_back_project: "0".repeat(32),
    taken_back_list: "1".repeat(32),
    taken_back_rows: [],
};

function recipeResponse(
    request: Record<string, unknown>,
    output: readonly unknown[],
    extra: Record<string, unknown> = {},
): Record<string, unknown> {
    recipeOutputCounter += 1;
    return {
        boundary: null,
        ...PROJECT_NAMED,
        ...extra,
        base_revision: request.base_revision,
        output_revision: `out-${recipeOutputCounter}`,
        operations: output.length === 0 ? [] : [{ op: "insert", values: output }],
    };
}

/** For a response resolved after the fact: binds the recipe to the most recent transform body. */
function recipeForLast(
    bodies: readonly Record<string, unknown>[],
    output: readonly unknown[],
    extra: Record<string, unknown> = {},
): Record<string, unknown> {
    const request = bodies.at(-1);
    if (!request) throw new Error("no transform body was recorded");
    return recipeResponse(request, output, extra);
}

type RecordedCall = {
    method: string;
    body: unknown;
    generationSensitive: boolean | undefined;
    signal?: AbortSignal;
    timeoutMs?: number;
};

/** The Kernel's list as a daemon leaves it that took nothing back since its making. */
const NOTHING_TAKEN_BACK = { made: "1".repeat(32), length: 16, since: [] };

/**
 * Records every call but discovery in `calls`; `transform.boundary` pages come from `pages`, an
 * empty page by default, and are recorded in `discoveries`.
 */
function recordingClient(
    respond: (body: Record<string, unknown>, index: number) => unknown,
    respondDisposition?: (method: string, body: Record<string, unknown>) => unknown,
    pages: (body: Record<string, unknown>, index: number) => unknown = () => ({ anchors: [] }),
): {
    client: RustModeModuleClient;
    bodies: Record<string, unknown>[];
    calls: RecordedCall[];
    discoveries: RecordedCall[];
} {
    const bodies: Record<string, unknown>[] = [];
    const calls: RecordedCall[] = [];
    const discoveries: RecordedCall[] = [];
    const client: RustModeModuleClient = {
        takenBack: () => NOTHING_TAKEN_BACK,
        call: async ({ method, body, generationSensitive, signal, timeoutMs }) => {
            if (method === "transform.boundary") {
                discoveries.push({ method, body, generationSensitive, signal, timeoutMs });
                return pages(body as Record<string, unknown>, discoveries.length - 1);
            }
            calls.push({ method, body, generationSensitive, signal });
            if (method !== "transform") {
                return (
                    respondDisposition?.(method, body as Record<string, unknown>) ?? {
                        ok: true,
                    }
                );
            }
            const request = body as Record<string, unknown>;
            bodies.push(request);
            return respond(request, bodies.length - 1);
        },
    };
    return { client, bodies, calls, discoveries };
}

function installAvailabilityDb(sessionId: string, firstUserTools?: Record<string, unknown>): void {
    const dataHome = mkdtempSync(join(tmpdir(), "rust-mode-availability-"));
    availabilityDataHomes.push(dataHome);
    const dbPath = join(dataHome, "opencode", "opencode.db");
    mkdirSync(dirname(dbPath), { recursive: true });
    const opencodeDb = new Database(dbPath);
    opencodeDb.exec(`
        CREATE TABLE message (
            id TEXT PRIMARY KEY,
            session_id TEXT NOT NULL,
            time_created INTEGER NOT NULL,
            time_updated INTEGER NOT NULL,
            data TEXT NOT NULL
        );
    `);
    if (firstUserTools !== undefined) {
        opencodeDb
            .prepare(
                "INSERT INTO message (id, session_id, time_created, time_updated, data) VALUES (?, ?, ?, ?, ?)",
            )
            .run(
                "availability-user",
                sessionId,
                1,
                1,
                JSON.stringify({
                    id: "availability-user",
                    role: "user",
                    tools: firstUserTools,
                }),
            );
    }
    closeQuietly(opencodeDb);
    process.env.XDG_DATA_HOME = dataHome;
}

function sessionLogs(
    spy: { mock: { calls: Array<[string, string, unknown?]> } },
    sessionId: string,
): string[] {
    return spy.mock.calls
        .filter(([loggedSession]) => loggedSession === sessionId)
        .map(([, message]) => message);
}

const bodyDefaults = {
    boundary: null,
    nativeMessages: [] as unknown[],
    passInputs: {},
    usage: {},
    modelKey: null,
    providerId: null,
    systemPromptHash: "",
    midTurn: false,
};

describe("Rust mode transform request", () => {
    it("transports S1 geometry on the transform wire and omits it when unresolved", () => {
        const geometry = __rustModeTransformTest.transformGeometryForWire(
            deriveWindowGeometry(
                "openai-codex",
                "gpt-5.6-sol",
                { context: 400_000, input: 272_000, output: 128_000 },
                { outputReserveOverride: 16_384, harness: "opencode" },
            ),
        );
        expect(geometry).toEqual({
            usable_soft: 255_616,
            usable_hard: 368_000,
            derivation:
                "s1-shared/context-output/context=272000/output=16384/mode=shared_upfront/usable-hard=368000",
        });
        const withGeometry = __rustModeTransformTest.buildTransformBody({
            ...bodyDefaults,
            sessionId: "geometry-wire",
            usage: { context_limit_tokens: 128_000 },
            geometry,
        });
        expect(withGeometry.usage).toEqual({ context_limit_tokens: 128_000 });
        expect(withGeometry.geometry).toEqual(geometry);
        const withoutGeometry = __rustModeTransformTest.buildTransformBody({
            ...bodyDefaults,
            sessionId: "plain-wire",
        });
        expect("geometry" in withoutGeometry).toBe(false);
    });

    it("sends the daemon request shape with neutral values for host-only fields", () => {
        const body = __rustModeTransformTest.buildTransformBody({
            ...bodyDefaults,
            sessionId: "shape-wire",
            nativeMessages: [{ info: { id: "m-1" } }],
            passInputs: {
                history_budget_tokens: 42_000,
                terse_text_compression_enabled: true,
                terse_text_compression_min_chars: 240,
            },
            modelKey: "anthropic/opus",
            providerId: "anthropic",
            systemPromptHash: "abc",
        });
        expect(body).toMatchObject({
            method: "transform",
            kind: "transform",
            boundary: null,
            serializer_profile: "opencode-aisdk",
            render_config: "provider:anthropic|model:anthropic/opus|system:abc",
            upgrade_state: "",
            channel2_nudge_state: "",
            emergency_recovery_armed: false,
            emergency_recovery_no_head_escape: false,
            prompt_surface_preset: "full",
            memory_enabled: true,
            history_budget_tokens: 42_000,
            terse_text_compression_enabled: true,
            terse_text_compression_min_chars: 240,
            native_messages: [{ info: { id: "m-1" } }],
        });
        // The daemon derives the CK window from `native_messages`, so the body carries none.
        for (const absent of [
            "messages",
            "serve_native",
            "pass_inputs",
            "mural",
            "detected_context_limit",
            "tail_delta",
            "full_array_fingerprint",
            "declared_trim",
            "absolute_ordinal",
        ]) {
            expect(absent in body).toBe(false);
        }
    });

    it("emits discriminating pass and stage logs from ordinary Rust transforms", async () => {
        const sessionId = `rust-log-fence-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const responses = [
            {
                decision: "HARD",
                materialize_reason: "first_render",
                served_from: "transform",
                timings: {
                    handler_total: 5,
                    total: 4,
                    native_cache_encoded_messages: 1,
                    emergency_wait: 1_234.5,
                },
            },
            {
                decision: "SOFT+",
                served_from: "cache",
                project_memory_epoch: "held",
                timings: {
                    handler_total: 3,
                    total: 2,
                    native_cache_reused_messages: 1,
                },
            },
            {
                decision: "SOFT+",
                served_from: "cache",
                project_memory_epoch: "held now",
                timings: {
                    handler_total: 3,
                    total: 2,
                    native_cache_reused_messages: 1,
                },
            },
        ];
        const { client } = recordingClient((request, index) =>
            recipeResponse(request, makeMessages(sessionId), responses[index]),
        );
        const logSpy = spyOn(logger.sessionLog, "debug");
        try {
            const transform = createRustModeTransform(makeDeps(), {
                moduleClient: client,
            });
            for (let index = 0; index < 3; index += 1) {
                const messages = makeMessages(sessionId);
                await transform.run(sessionId, { messages: [...messages] });
            }
            const logged = sessionLogs(logSpy, sessionId);
            const passLines = logged.filter((message) => message.startsWith("rust pass:"));
            expect(passLines).toHaveLength(3);
            for (const [index, epoch] of ["none", "held", "none"].entries()) {
                const fields = passLines[index]?.split(" ");
                expect(fields).toContain("applied=true");
                expect(fields).toContain(`project_memory_epoch=${epoch}`);
            }
            expect(passLines[0]).toContain("decision=HARD");
            expect(passLines[0]).toContain("served_from=transform");
            expect(passLines[0]).toContain("emergency_wait=1234.5");
            expect(passLines[1]).toContain("emergency_wait=0.0");
            expect(passLines[0]).toMatch(
                / admission=\w+ invocation_bytes=\d+ invocation_charged=\d+ /,
            );
            expect(passLines[0]).toMatch(/ history_budget=(\d+|none) elapsed=/);
            expect(passLines[0]).toMatch(
                /reason=first_render .* stages=prefix_guard:[\d.]+ prepare:[\d.]+ wire_build:[\d.]+ wire_messages:1 serialize:[\d.]+ transport:[\d.]+ transport_pages:1 transport_bytes:\d+ apply:[\d.]+ other:[\d.]+ work=scanned:\d+ charged:\d+ retained:\d+$/,
            );
            expect(passLines[1]).toContain("decision=SOFT+");
            expect(passLines[1]).toContain("served_from=cache");
            expect(logged.some((message) => message.startsWith("rust module stages:"))).toBe(true);
        } finally {
            logSpy.mockRestore();
        }
    });

    it("hands on the configured models that the daemon says Pi does not have", async () => {
        const sessionId = `rust-refused-models-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const told = { named: "openai/gpt-6", taken: "openai/gpt-6.3-astra" };
        const reports: [unknown, unknown][] = [
            [
                { models: [told], summarizer_stopped: true },
                { models: [told], summarizerStopped: true },
            ],
            [
                { models: [{ named: "openai/gpt-6" }, told, null], summarizer_stopped: false },
                { models: [told], summarizerStopped: false },
            ],
            [{ models: [], summarizer_stopped: true }, undefined],
            ["openai/gpt-6", undefined],
            [undefined, undefined],
        ];
        const { client } = recordingClient((request, index) => {
            const report = reports[index]?.[0];
            return recipeResponse(request, makeMessages(sessionId), {
                history_summarizer: {
                    fired: false,
                    ...(report === undefined ? {} : { refused_models: report }),
                },
            });
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        for (const [index, [, expected]] of reports.entries()) {
            const outcome = await transform.run(sessionId, {
                messages: [...makeMessages(sessionId)],
            });
            expect(outcome?.kind, `report ${index}`).toBe("applied");
            expect(outcome?.kind === "applied" && outcome.refusedModels, `report ${index}`).toEqual(
                expected as never,
            );
        }
    });

    it("says of an applied pass alone why the daemon did not serve its Kernel store", async () => {
        const sessionId = `rust-kernel-refused-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const memories = [
            { kind: "withheld", state: "unavailable:store_starting" },
            { kind: "withheld", state: "unavailable:store_unsupported" },
            { kind: "withheld", state: "unavailable:store_unavailable" },
            { kind: "canonical", known_as_of: 1, truncated: false, revision: 7 },
        ];
        // The daemon leaves the member out where memory is off.
        const answers = [...memories.map((project_memory) => ({ project_memory })), {}];
        const { client, calls } = recordingClient((request, index) => ({
            ...recipeResponse(request, makeMessages(sessionId), answers[index % answers.length]),
            // The second round's recipes are for another array, so none of them is applied.
            ...(index < answers.length ? {} : { base_revision: "another-array" }),
        }));
        const captureAdmission = new TransformCaptureAdmission();
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
            captureAdmission,
        });
        const pass = () => transform.run(sessionId, { messages: [...makeMessages(sessionId)] });
        const outcomes: unknown[] = [];
        for (let index = 0; index < answers.length * 2; index += 1) {
            const outcome = await pass();
            outcomes.push(outcome?.kind === "applied" ? outcome.kernelStoreRefused : outcome?.kind);
        }
        expect(outcomes).toEqual([
            ...[undefined, "store_unsupported", "store_unavailable", undefined, undefined],
            ...Array(5).fill("declined"),
        ]);
        spyOn(captureAdmission, "admit").mockReturnValue({ declined: "pass_count" });
        expect(await pass()).toBeUndefined();
        // The plugin learns it from the answers it gets anyway.
        expect(new Set(calls.map((call) => call.method))).toEqual(new Set(["transform"]));
    });

    it("hands every listener one pass ledger per pass with the daemon ledger it carried", async () => {
        const sessionId = `rust-ledger-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const daemonLedger = { admit_us: 10, total_us: 90, window_messages: 1 };
        const { client } = recordingClient((request) =>
            recipeResponse(request, makeMessages(sessionId), {
                decision: "HARD",
                timings: { handler_total: 1, total: 1, ledger: daemonLedger },
            }),
        );
        const ledgers: PassLedger[] = [];
        // A throwing listener leaves the pass and every later listener as they were.
        const unobserveThrowing = observePassLedgers(() => {
            throw new Error("listener failure");
        });
        const unobserve = observePassLedgers((ledger) => {
            if (ledger.sessionId === sessionId) ledgers.push(ledger);
        });
        try {
            const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
            await transform.run(sessionId, { messages: [...makeMessages(sessionId)] });
            expect(transform.getState(sessionId).failureCount).toBe(0);
        } finally {
            unobserve();
            unobserveThrowing();
        }
        expect(ledgers).toHaveLength(1);
        const [ledger] = ledgers as [PassLedger];
        expect(ledger.daemonLedger).toEqual(daemonLedger);
        const named =
            ledger.prefixGuardMs +
            ledger.prepareMs +
            ledger.wireBuildMs +
            ledger.serializeMs +
            ledger.transportMs +
            ledger.applyMs;
        expect(named).toBeLessThanOrEqual(ledger.elapsedMs + 1e-6);
    });

    it("sends the whole captured array on every pass with no delta or fingerprint", async () => {
        const sessionId = `rust-seed-${Date.now()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const native = [{ role: "user", parts: [{ type: "text", text: "module output" }] }];
        const { client, bodies, calls } = recordingClient((request) =>
            recipeResponse(request, native),
        );
        const deps = { ...makeDeps(), memoryEnabled: false };
        const transform = createRustModeTransform(deps, {
            moduleClient: client,
        });
        const messages = makeMessages(sessionId);
        const output = { messages: messages as unknown[] };

        await transform.run(sessionId, output);
        expect(calls.map((call) => call.method)).toEqual(["transform"]);
        const first = bodies[0]!;
        expect(first).toMatchObject({
            tool_present: true,
            todo_tool_present: true,
            cache_ttl: "5m",
            memory_enabled: false,
            auto_search_enabled: true,
            auto_search_score_threshold: 0.6,
            auto_search_min_prompt_chars: 20,
            prompt_surface_preset: "full",
            prompt_surface_model_key: null,
            prompt_surface_config_identity: promptSurfaceConfigIdentity(undefined),
            prompt_surface_tool_descriptions: {},
        });
        // The carried text is the wire contract; `output.messages` is rewritten in place after the send.
        const firstWire = JSON.parse(serializedJsonText(first)!) as Record<string, unknown>;
        expect(firstWire.native_messages).toEqual(makeMessages(sessionId));
        expect("messages" in first).toBe(false);
        expect("pass_inputs" in first).toBe(false);
        expect(output.messages).toEqual(native);

        const secondInput = makeMessages(sessionId);
        const secondOutput = { messages: secondInput as unknown[] };
        await transform.run(sessionId, secondOutput);
        expect(calls.map((call) => call.method)).toEqual(["transform", "transform"]);
        for (const body of bodies) {
            expect("tail_delta" in body).toBe(false);
            expect("full_array_fingerprint" in body).toBe(false);
            expect("messages" in body).toBe(false);
            expect(body.native_messages).toHaveLength(secondInput.length);
        }
        const secondWire = JSON.parse(serializedJsonText(bodies[1]!)!) as Record<string, unknown>;
        expect(secondWire.native_messages).toEqual(makeMessages(sessionId));
        expect(secondOutput.messages).toEqual(native);
    });

    for (const [status, reason] of [
        ["session_busy", "daemon_session_busy"],
        ["status_added_later", "daemon_status_unrecognized"],
    ]) {
        it(`declines a daemon ${status} pass without publishing or promoting`, async () => {
            const sessionId = `rust-session-${status}-${Date.now()}`;
            installAvailabilityDb(sessionId, {});
            installRawRows(sessionId, rawRows(1));
            const { client, bodies } = recordingClient(() => ({ status }));
            const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
            const messages = makeMessages(sessionId);
            const output = { messages: [...messages] as unknown[] };
            const debugSpy = spyOn(logger.sessionLog, "debug");
            try {
                await transform.run(sessionId, output);
                expect(bodies).toHaveLength(1);
                expect(output.messages).toEqual(messages);
                expect(transform.getState(sessionId).initialized).toBe(false);
                expect(transform.getState(sessionId).consecutiveFailures).toBe(0);
                expect(sessionLogs(debugSpy, sessionId)).toContain(
                    `rust session ${sessionId} pass declined: ${reason}`,
                );
            } finally {
                debugSpy.mockRestore();
            }
        });
    }

    it("sends canonical model identity with the model-routed prompt preset and overrides", async () => {
        const sessionId = `rust-prompt-surface-${Date.now()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const { client, bodies } = recordingClient((request) =>
            recipeResponse(request, makeMessages(sessionId)),
        );
        const deps = makeDeps();
        deps.promptSurface = {
            default: "full",
            models: { "openai/gpt-5.6-sol": "light" },
            guidance_override_path: "trusted-guidance.md",
            tool_descriptions: { eidnara_search: "Search the project memory index." },
        };
        deps.promptSurfaceRuntime = {
            resolveRegistration: () => ({
                preset: "full",
                descriptionFor: (_toolId, fullDescription) => fullDescription,
            }),
            resolveGuidance: () => ({
                preset: "light",
                primaryOverride: "## Eidnara\n\nTrusted user guidance.",
            }),
        };
        const transform = createRustModeTransform(deps, { moduleClient: client });
        const messages = makeMessages(sessionId);
        (messages[0]!.info as { model?: { providerID: string; modelID: string } }).model = {
            providerID: "openai-codex",
            modelID: "gpt-5.6-sol",
        };

        await transform.run(sessionId, { messages: messages as unknown[] });

        expect(bodies[0]?.render_config).toContain("model:openai/gpt-5.6-sol");
        expect(bodies[0]).toMatchObject({
            model_key: "openai/gpt-5.6-sol",
            provider_id: "openai-codex",
            prompt_surface_preset: "light",
            prompt_surface_model_key: "openai/gpt-5.6-sol",
            prompt_surface_config_identity: promptSurfaceConfigIdentity(deps.promptSurface),
            prompt_surface_tool_descriptions: {
                eidnara_search: "Search the project memory index.",
            },
            prompt_surface_guidance_override: "## Eidnara\n\nTrusted user guidance.",
        });
    });

    it.each([
        "subtask",
        "anchored",
        "lookback edge",
        "outside lookback",
        "switch",
        "tie",
        "assistant",
        "compactor",
    ] as const)("uses the model of the OpenCode invocation (%s)", async (scenario) => {
        const sessionId = `invocation-model-${scenario}`;
        installAvailabilityDb(sessionId, {});
        const parent = { providerID: "fixture-parent", modelID: "context" };
        const worker = { providerID: "fixture-worker", modelID: "context" };
        const key = (model: typeof parent) => `${model.providerID}/${model.modelID}`;
        const user = (id: string, created: number, model?: typeof parent) => ({
            info: { id, role: "user", sessionID: sessionId, time: { created }, model },
            parts: [{ type: "text", text: "Continue the review." }],
        });
        const switched = scenario === "switch" || scenario === "tie";
        const users = switched
            ? [
                  // Timestamp wins even over a higher ID; at equal time the higher ID wins.
                  user(
                      scenario === "switch" ? "m-1" : "m-2",
                      scenario === "switch" ? 30 : 20,
                      worker,
                  ),
                  user(scenario === "switch" ? "m-2" : "m-1", 20, parent),
              ]
            : [user("m-1", 20, scenario === "assistant" ? undefined : parent)];
        const intervening =
            scenario === "lookback edge" ? 63 : scenario === "outside lookback" ? 64 : 0;
        const messages = [
            ...users,
            ...Array.from({ length: intervening }, (_, index) => ({
                info: { id: `older-tool-${index}`, role: "assistant", sessionID: sessionId },
                parts: [],
            })),
            {
                info: {
                    id: "m-3",
                    role: "assistant",
                    sessionID: sessionId,
                    ...(switched ? parent : worker),
                    time: { created: 40, completed: 40 },
                    finish: "tool-calls",
                    tokens: { input: 0, output: 0 },
                },
                parts: [{ type: "text", text: "Subtask completed." }],
            },
        ];
        const anchored = scenario === "anchored" || intervening > 0;
        const { client, bodies } = recordingClient(
            (request) =>
                recipeResponse(request, [], scenario === "compactor" ? LEFT_TO_OPENCODE : {}),
            undefined,
            () => ({ anchors: anchored ? [{ mid: "m-3", sequence: 1 }] : [] }),
        );
        const deps = makeDeps();
        const limits = createModelLimits();
        limits.table = new Map([
            [key(parent), { inputLimit: 128_000 }],
            [key(worker), { inputLimit: 48_000 }],
        ]);
        deps.modelLimits = limits;
        deps.executeThresholdTokens = { [key(parent)]: 64_000, [key(worker)]: 36_000 };
        const transform = createRustModeTransform(deps, { moduleClient: client });
        if (scenario === "compactor") {
            await transform.run(sessionId, { messages: makeMessages(sessionId) });
            bodies.length = 0;
            transform.compacting(sessionId);
        }
        // Model selection must work without a live usage sample, even when the pass uses transcript usage.
        expect(deps.contextUsageMap.get(sessionId)).toBeUndefined();
        await transform.run(sessionId, { messages: [...messages] });

        const usesParent =
            scenario === "subtask" || scenario === "anchored" || scenario === "lookback edge";
        const expected = usesParent ? parent : worker;
        const window = usesParent ? 128_000 : 48_000;
        expect(bodies).toHaveLength(1);
        expect(bodies[0]).toMatchObject({
            model_key: key(expected),
            provider_id: expected.providerID,
            geometry: { usable_soft: window, usable_hard: window },
            effective_execute_threshold: usesParent ? 50 : 75,
            native_messages: anchored ? messages.slice(-1) : messages,
        });
        expect(bodies[0]?.render_config).toContain(`model:${key(expected)}`);
    });

    it("sends fail-closed tool verdicts while availability remains provisional", async () => {
        const sessionId = `rust-availability-provisional-${Date.now()}`;
        installAvailabilityDb(sessionId);
        installRawRows(sessionId, rawRows(1));
        const { client, bodies } = recordingClient((request) => recipeResponse(request, []));
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const messages: MessageLike[] = [
            {
                info: { id: "m-1", role: "assistant", sessionID: sessionId },
                parts: [{ type: "text", text: "assistant" }],
            },
        ];

        await transform.run(sessionId, { messages: messages as unknown[] });

        expect(bodies).toHaveLength(1);
        expect(bodies[0]?.tool_present).toBe(false);
        expect(bodies[0]?.todo_tool_present).toBe(false);
    });

    it("keeps the verdict provisional before the first user row persists, whatever the window's user says", async () => {
        const sessionId = `rust-eidnara-reduce-from-messages-${Date.now()}`;
        installAvailabilityDb(sessionId);
        installRawRows(sessionId, rawRows(1));
        const { client, bodies } = recordingClient((request) => recipeResponse(request, []));
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const messages = makeMessages(sessionId);
        (messages[0]!.info as { tools?: Record<string, boolean> }).tools = {
            eidnara_reduce: true,
        };

        await transform.run(sessionId, { messages: messages as unknown[] });

        expect(bodies).toHaveLength(1);
        expect(bodies[0]?.tool_present).toBe(false);
    });

    it("tells the daemon of the tool where the agent has its drops alone", async () => {
        const sessionId = `rust-edits-alone-${crypto.randomUUID()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const { client, bodies } = recordingClient((request) => recipeResponse(request, []));
        const deps = { ...makeDeps(), compactionOff: true, reduceOff: false };
        const transform = createRustModeTransform(deps, { moduleClient: client });
        await transform.run(sessionId, { messages: makeMessages(sessionId) });
        expect(bodies[0]?.tool_present).toBe(true);
    });

    it("brings a count of 0 for a session without a request, and the host's sample where there is one", async () => {
        const sessionId = `rust-usage-absent-${Date.now()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const { client, bodies } = recordingClient((request) => recipeResponse(request, []));
        const deps = makeDeps();
        const transform = createRustModeTransform(deps, { moduleClient: client });

        const first = makeMessages(sessionId);
        await transform.run(sessionId, { messages: [...first] });
        expect(bodies[0]?.usage).toEqual({
            current_total_input_tokens: 0,
            context_limit_tokens: 128_000,
        });
        expect("prev_response_cache_usage" in bodies[0]!).toBe(false);

        deps.contextUsageMap.set(sessionId, {
            usage: { percentage: 50, inputTokens: 64_000 },
            updatedAt: Date.now(),
            lastResponseTime: Date.now(),
            hasUsageTokens: true,
        });
        const second = makeMessages(sessionId);
        await transform.run(sessionId, { messages: [...second] });
        expect(bodies[1]?.usage).toEqual({
            current_total_input_tokens: 64_000,
            context_limit_tokens: 128_000,
        });
        expect("prev_response_cache_usage" in bodies[1]!).toBe(false);
    });

    /**
     * Passes over rows as OpenCode keeps them, each by a transform of its own: `sent` gives the tokens that a pass
     * brings. All are of one session, since the file of a session's database is what costs a test its time.
     */
    function countsByRows() {
        const [A, B] = ["model-a", "model-b"].map((modelID) => ({
            providerID: "eidnara-test",
            modelID,
        })) as [Record<string, string>, Record<string, string>];
        const at = (created: number) => ({ time: { created, completed: created + 1 } });
        const answer = (input: number, model = A) => ({
            ...model,
            ...at(1),
            finish: "stop",
            tokens: { input },
        });
        const named = (data: Record<string, string>) => ({
            ...A,
            ...at(1),
            error: { name: "ContextOverflowError", data },
        });
        const refused = (model = A) => ({ ...named({ message: "too long" }), ...model });
        const failed = { ...A, ...at(1), error: { name: "APIError", data: { message: "500" } } };
        const open = { ...answer(0), time: { created: 3 } };
        const summary = { ...answer(90_000), summary: true };
        let reads = 0;
        const unread = { get: () => (reads += 1), enumerable: true, configurable: true };
        const hiding = <T extends object>(row: T, key: string): T =>
            Object.defineProperty({ ...row }, key, unread);
        const anchors = [{ mid: "m-9", sequence: 1 }];
        const trusted = spyOn(eventResolvers, "resolveTrustedContextLimit");
        trusted.mockReturnValue(200_000);
        const geometry = spyOn(eventResolvers, "resolveContextWindowGeometry");
        geometry.mockReturnValue(undefined);
        const sessionId = `rust-usage-rows-${crypto.randomUUID()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const sent = async (
            rows: Record<string, unknown>[],
            {
                model = A,
                compacting = false,
                deps = makeDeps(),
                /** The window begins at the last prompt, and no row ahead of it can be captured. */
                isAhead = false,
                hidesFirst = isAhead,
            } = {},
        ) => {
            const { client, bodies } = recordingClient(
                (request) => recipeResponse(request, [], compacting ? LEFT_TO_OPENCODE : {}),
                undefined,
                () => ({ anchors: isAhead ? anchors : [] }),
            );
            const transform = createRustModeTransform(deps, { moduleClient: client });
            const user = { id: "m-1", role: "user", sessionID: sessionId };
            const messages = [
                { info: user, parts: [{ type: "text", text: "first" }] },
                ...rows.map((row, index) => ({
                    info: Object.defineProperties(
                        { id: `m-2${index}`, role: "assistant", sessionID: sessionId },
                        Object.getOwnPropertyDescriptors(row),
                    ),
                    parts: [{ type: "text", text: "a row" }],
                })),
                { info: { ...user, id: "m-9", model }, parts: [{ type: "text", text: "next" }] },
            ];
            if (compacting) {
                await transform.run(sessionId, { messages: makeMessages(sessionId) });
                bodies.length = 0;
                transform.compacting(sessionId);
            }
            if (hidesFirst) Object.defineProperty(messages, 0, unread);
            if (isAhead)
                for (const row of messages.slice(1, -1))
                    Object.defineProperty(row, "parts", unread);
            await transform.run(sessionId, { messages });
            const body = bodies.at(-1);
            // A pass that was declined sends none, and that is no answer to what a pass brings.
            expect(body).toBeDefined();
            if (isAhead) expect(body?.native_messages).toHaveLength(1);
            const usage = body?.usage as Record<string, number> | undefined;
            return usage?.current_total_input_tokens;
        };
        const restore = () => {
            trusted.mockRestore();
            geometry.mockRestore();
        };
        const rows = { A, B, at, answer, named, refused, failed, open, summary, hiding };
        return { ...rows, sent, geometry, reads: () => reads, restore };
    }

    it("counts by OpenCode's rows: a refused request as more than the hard limit, else the last answer", async () => {
        const { B, answer, refused, failed, sent, geometry, restore } = countsByRows();
        try {
            // With every row read and no request that has ended, the count that the daemon saved is void.
            expect(await sent([])).toBe(0);
            expect(await sent([failed])).toBe(0);
            expect(await sent([answer(31_000)])).toBe(31_000);
            // The id of the refused row makes the number, so each refusal brings another one.
            expect(await sent([answer(31_000), refused()])).toBe(200_291);
            expect(await sent([answer(31_000), refused(), refused()])).toBe(200_672);
            expect(await sent([refused(), answer(31_000), refused()])).toBe(200_672);
            // Another model ends it.
            expect(await sent([answer(31_000), refused()], { model: B })).toBe(31_000);
            expect(await sent([refused()], { model: B })).toBe(0);
            // The head that OpenCode summarizes counts by its answers, and as 0 without one: the daemon
            // would go on with the full window that the pass ahead of it brought.
            expect(await sent([answer(31_000), refused()], { compacting: true })).toBe(31_000);
            expect(await sent([refused()], { compacting: true })).toBe(0);
            expect(await sent([], { compacting: true })).toBe(0);
            // A session that OpenCode compacts goes by the usage alone.
            const native = { ...makeDeps(), compactionOff: true, reduceOff: true };
            expect(await sent([refused()], { deps: native })).toBeUndefined();
            geometry.mockReturnValue(
                deriveWindowGeometry(
                    "openai-codex",
                    "gpt-5.6-sol",
                    { context: 400_000, input: 272_000, output: 128_000 },
                    { outputReserveOverride: 16_384, harness: "opencode" },
                ),
            );
            expect(await sent([answer(31_000), refused()])).toBe(368_291);
        } finally {
            restore();
        }
    });

    it("tells which row ended a refusal, and which row is the newest", async () => {
        const { A, at, answer, named, refused, failed, open, summary, sent, restore } =
            countsByRows();
        try {
            // A request that failed for another reason, or that never ended, ends no refusal, and
            // neither does the row of the user's own shell command, which has no `finish`.
            const shell = { ...A, ...at(1), tokens: { input: 0 } };
            for (const row of [failed, { ...failed, finish: "stop" }, open, shell])
                expect(await sent([refused(), row])).toBe(200_910);
            // A throttle has the name of a refusal, and its text or its body tells it apart.
            for (const throttle of [
                { message: "Too many tokens, please wait before trying again." },
                { message: "Too many tokens", responseBody: '{"type":"ThrottlingException"}' },
                QUOTA_REFUSAL,
                // Each of its three signs by itself.
                { message: "Too many tokens", responseBody: '{"code":"token_quota_exceeded"}' },
                { message: "Tokens per hour limit exceeded - too many tokens processed." },
                { message: "Too many tokens per day" },
            ]) {
                expect(await sent([answer(31_000), named(throttle)])).toBe(31_000);
                expect(await sent([refused(), named(throttle)])).toBe(200_910);
            }
            // One request that is larger than a quota is too long, whatever the quota is called.
            const larger =
                "Request too large for model `m` on tokens per minute (TPM): Limit 7000, Requested 7362, please reduce your message size and try again.";
            const responseBody = '{"error":{"type":"tokens","code":"rate_limit_exceeded"}}';
            for (const refusal of [
                { message: "Too many tokens" },
                { message: larger, responseBody },
            ])
                expect(await sent([answer(31_000), named(refusal)])).toBe(200_291);
            // An answer ends it, and so does a summary. A refused summary does not.
            expect(await sent([refused(), answer(31_000)])).toBe(31_000);
            expect(await sent([refused(), answer(0)])).toBe(0);
            expect(await sent([answer(31_000), refused(), answer(0)])).toBe(31_000);
            expect(await sent([answer(31_000), refused(), summary])).toBe(0);
            expect(await sent([answer(31_000), refused(), { ...refused(), summary: true }])).toBe(
                200_291,
            );
            expect(await sent([answer(31_000), { ...refused(), summary: true }])).toBe(31_000);
            // OpenCode puts what it keeps from ahead of a summary behind it. The time tells which row is
            // newer, and between equal times the id.
            for (const later of [{ id: "m-25" }, { id: "m-0", ...at(5) }])
                expect(await sent([{ ...summary, ...later }, answer(31_000), refused()])).toBe(0);
            // So a refusal or an answer with an older id is the newest where its time is.
            const newest = { id: "m-10", ...at(7) };
            expect(
                await sent([
                    { ...summary, ...at(5) },
                    { ...refused(), ...newest },
                ]),
            ).toBe(200_719);
            expect(await sent([refused(), { ...answer(31_000), ...newest }])).toBe(31_000);
        } finally {
            restore();
        }
    });

    it("counts the rows ahead of the window, by the first and the last of any number, and runs no getter", async () => {
        const { B, at, answer, refused, failed, open, summary, hiding, sent, reads, restore } =
            countsByRows();
        const ahead = { isAhead: true };
        try {
            // A slot that cannot be read can hold an answer, and so can a row that hides whether it ended.
            expect(await sent([failed], ahead)).toBeUndefined();
            const readable = { isAhead: true, hidesFirst: false };
            for (const row of [open, hiding(open, "cost")])
                expect(await sent([row], readable)).toBe(0);
            for (const row of [
                hiding(open, "time"),
                hiding(open, "finish"),
                hiding(failed, "error"),
                { ...open, time: hiding(open.time, "completed") },
                { ...failed, error: hiding(failed.error, "name") },
            ])
                expect(await sent([row], readable)).toBeUndefined();
            // A slot that cannot be read hides no other.
            const long = Array.from({ length: 5_000 }, (_, n) => ({ ...answer(n), ...at(n) }));
            expect(await sent([answer(31_000), refused()], ahead)).toBe(200_291);
            expect(await sent(long, ahead)).toBe(4_999);
            // An array of any length costs the same reads: its first slots, where OpenCode puts a
            // summary, and its last 64. A newer row between the two is not seen.
            const last = { id: "m-10", ...at(5_000) };
            const refusedAhead = (of: number) => {
                const row = { ...refused(), ...last };
                return sent([...long.slice(0, 99), row, ...long.slice(100, 100 + of)], ahead);
            };
            expect(await sent([{ ...summary, ...last }, ...long], ahead)).toBe(0);
            expect(await refusedAhead(62)).toBe(200_719);
            expect(await refusedAhead(63)).toBe(162);
            // The first slots say one thing alone, that a row at the end is older than a summary. Without
            // such a row nothing is known, whatever they hold, since an answer can stand between.
            const failing = Array.from({ length: 64 }, (_, n) => ({ ...failed, ...at(200 + n) }));
            for (const first of [refused(), answer(31_000), summary])
                expect(
                    await sent([first, ...long.slice(100, 200), ...failing], ahead),
                ).toBeUndefined();
            expect(await sent([...long.slice(100, 200), ...failing], { compacting: true })).toBe(0);
            const other = { ...refused(), ...at(300) };
            expect(await sent([answer(31_000), ...failing, other], { ...ahead, model: B })).toBe(0);
            expect(reads()).toBe(0);
        } finally {
            restore();
        }
    });

    it("makes room once for one refusal, by the pass that was published", async () => {
        const sessionId = `rust-refusal-once-${crypto.randomUUID()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        let fails = true;
        const { client, bodies } = recordingClient((request) => {
            if (fails) throw new Error("the daemon is away");
            return recipeResponse(request, []);
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const model = { providerID: "eidnara-test", modelID: "model-a" };
        const user = { role: "user", sessionID: sessionId, model };
        const row = (id: string, fields: Record<string, unknown>) => ({
            info: { id, role: "assistant", sessionID: sessionId, ...model, ...fields },
            parts: [{ type: "text", text: "a row" }],
        });
        const time = { created: 1, completed: 2 };
        const refused = {
            time,
            error: { name: "ContextOverflowError", data: { message: "long" } },
        };
        const cancelled = { time, error: { name: "MessageAbortedError", data: { message: "" } } };
        const answer = { time, finish: "stop", tokens: { input: 31_000 } };
        const sent = async (...rows: unknown[]) => {
            const messages = [
                { info: { ...user, id: "m-10" }, parts: [{ type: "text", text: "first" }] },
                ...rows,
                { info: { ...user, id: "m-90" }, parts: [{ type: "text", text: "next" }] },
            ];
            const outcome = await transform.run(sessionId, { messages });
            const usage = bodies.at(-1)?.usage as Record<string, number> | undefined;
            return [outcome?.kind, usage?.current_total_input_tokens];
        };
        const rows = [row("m-20", answer), row("m-21", refused)];
        // The last answer was under the limit of 128,000, which stands for a model without a name.
        expect(await sent(...rows)).toEqual(["declined", 128_291]);
        fails = false;
        expect(await sent(...rows)).toEqual(["applied", 128_291]);
        rows.push(row("m-22", cancelled));
        expect(await sent(...rows)).toEqual(["applied", 31_000]);
        expect(await sent(...rows)).toEqual(["applied", 31_000]);
        rows.push(row("m-23", refused));
        expect(await sent(...rows)).toEqual(["applied", 128_053]);
        expect(await sent(...rows)).toEqual(["applied", 31_000]);
        // An undo makes the refusal ahead of it the newest again, and that one has had its room.
        const undone = rows.slice(0, 3);
        expect(await sent(...undone)).toEqual(["applied", 31_000]);
        // The notes of the last sixteen are kept, so the seventeenth takes the place of the first.
        const more = [...rows];
        for (let n = 30; n < 45; n += 1) {
            more.push(row(`m-${n}`, refused));
            expect((await sent(...more))[1]).toBeGreaterThan(128_000);
        }
        expect(await sent(...rows)).toEqual(["applied", 31_000]);
        expect(await sent(...undone)).toEqual(["applied", 128_291]);
        // The user takes the turns back, and nothing is left that has ended.
        expect(await sent()).toEqual(["applied", 0]);
        // The notes go with the session, the one that was made last as well.
        transform.clearSession(sessionId);
        expect(await sent(...undone)).toEqual(["applied", 128_291]);
    });

    it("uses no refusal up on a pass that OpenCode's own compaction answers for", async () => {
        const sessionId = `rust-refusal-native-${crypto.randomUUID()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const reports = ["native_authority", "below_threshold", "below_threshold"];
        const { client, bodies } = recordingClient((request, index) =>
            recipeResponse(request, [], { history_summarizer: { no_fire: reports[index] } }),
        );
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const model = { providerID: "eidnara-test", modelID: "model-a" };
        const time = { created: 1, completed: 2 };
        const row = (id: string, role: string, fields: Record<string, unknown>) => ({
            info: { id, role, sessionID: sessionId, ...fields },
            parts: [{ type: "text", text: "a row" }],
        });
        const error = { name: "ContextOverflowError", data: { message: "too long" } };
        for (let pass = 0; pass < reports.length; pass += 1) {
            const outcome = await transform.run(sessionId, {
                messages: [
                    row("m-10", "user", { model }),
                    row("m-20", "assistant", {
                        ...model,
                        time,
                        finish: "stop",
                        tokens: { input: 31_000 },
                    }),
                    row("m-21", "assistant", { ...model, time, error }),
                    row("m-90", "user", { model }),
                ],
            });
            expect(outcome?.kind).toBe("applied");
        }
        const counts = bodies.map(
            ({ usage }) => (usage as Record<string, number>).current_total_input_tokens,
        );
        expect(counts).toEqual([128_291, 128_291, 31_000]);
    });

    it("counts nothing against a request that went out past its pass, with an array that no pass had", async () => {
        const sessionId = `rust-past-its-pass-${crypto.randomUUID()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const trusted = spyOn(eventResolvers, "resolveTrustedContextLimit");
        trusted.mockReturnValue(200_000);
        const geometry = spyOn(eventResolvers, "resolveContextWindowGeometry");
        geometry.mockReturnValue(undefined);
        const model = { providerID: "eidnara-test", modelID: "model-a" };
        const row = (id: string, text: string, input?: number) => ({
            info: {
                id,
                sessionID: sessionId,
                ...(input === undefined
                    ? { role: "user", model }
                    : {
                          role: "assistant",
                          ...model,
                          time: { created: 1, completed: 2 },
                          finish: "stop",
                          tokens: { input },
                      }),
            },
            parts: [{ type: "text", text }],
        });
        const first = [row("m-10", "first"), row("m-20", "an answer", 1_000), row("m-30", "next")];
        const answered = [...first, row("m-40", "an answer", 150_000)];
        // The user stops the turn of `m-50`, takes it back, and types another prompt.
        const takenBack = [...answered, row("m-50", "no")];
        const another = [...answered, row("m-60", "yes")];
        const last = [
            ...another,
            row("m-70", "an answer", 199_800),
            row("m-80", "x y ".repeat(875)),
        ];
        const lead = { info: { id: "eidnara:synthetic:m0", role: "user" }, parts: [] };
        try {
            for (const [way, asks] of [
                ["finds no room among the other sessions", 1],
                ["has an array that takes no output", 1],
                // The same arrays, and each of them has its pass.
                ["has its pass", 2],
            ] as const) {
                const { client, bodies } = recordingClient((request) => {
                    const count = (request.native_messages as unknown[]).length - 1;
                    return {
                        ...recipeResponse(request, [], { boundary: { mid: "m-10", sequence: 1 } }),
                        operations: [
                            { op: "insert", values: [lead] },
                            { op: "keep", source: "input", start: 1, count },
                        ],
                    };
                });
                const admission = new TransformCaptureAdmission({
                    maxPasses: 1,
                    maxBytes: 64 * 1024 * 1024,
                });
                const transform = createRustModeTransform(makeDeps(), {
                    moduleClient: client,
                    captureAdmission: admission,
                });
                const run = (rows: unknown[], isFrozen = false) => {
                    const messages = structuredClone(rows);
                    if (isFrozen) Object.freeze(messages);
                    return transform.run(sessionId, { messages });
                };
                expect((await run(first))?.kind).toBe("applied");
                await run(takenBack);
                transform.turnOver(sessionId);
                const other =
                    way === "finds no room among the other sessions"
                        ? admission.admit("another session")
                        : undefined;
                const outcome = await run(another, way === "has an array that takes no output");
                expect([way, outcome?.kind]).toEqual([way, asks === 1 ? undefined : "applied"]);
                if (other && "lease" in other) other.lease.release();
                const before = bodies.length;
                expect((await run(last))?.kind).toBe("applied");
                expect([way, bodies.length - before]).toEqual([way, asks]);
            }
        } finally {
            trusted.mockRestore();
            geometry.mockRestore();
        }
    });

    it("serves the prompt behind a stopped one whose pass the daemon has not answered yet", async () => {
        const sessionId = `rust-stopped-turn-${crypto.randomUUID()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const HISTORY = { info: { id: "history", role: "user" }, parts: [] };
        const asked = Promise.withResolvers<void>();
        const { client, bodies, calls } = recordingClient((request, index) => {
            if (index !== 1) return recipeResponse(request, [HISTORY]);
            // The transport ends a call whose signal is aborted, whatever the daemon does.
            const { signal } = calls.at(-1) as RecordedCall;
            asked.resolve();
            return new Promise((_, reject) =>
                signal?.addEventListener("abort", () => reject(signal.reason)),
            );
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const prompt = async (count: number) => {
            const output = { messages: rowMessages(sessionId, rawRows(count)) };
            const outcome = await transform.run(sessionId, output);
            return [outcome?.kind, output.messages[0]?.info.id];
        };
        expect(await prompt(1)).toEqual(["applied", "history"]);
        const stopped = prompt(2);
        await asked.promise;
        transform.turnOver(sessionId);
        expect(await prompt(3)).toEqual(["applied", "history"]);
        // A stopped turn says nothing of the session: neither that it has no memory, nor that it has some again.
        expect(await stopped).toEqual([undefined, "m-1"]);
        expect(bodies).toHaveLength(3);
    });

    it.each([
        "is held by a read of OpenCode",
        "has ended",
    ])("serves the third prompt behind two stopped ones, where the pass of the first %s", async (first) => {
        const sessionId = `rust-stopped-twice-${crypto.randomUUID()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const HISTORY = { info: { id: "history", role: "user" }, parts: [] };
        const isHeld = first !== "has ended";
        const read = Promise.withResolvers<void>();
        const reads = Promise.withResolvers<void>();
        const asked = Promise.withResolvers<void>();
        const { client, bodies, calls } = recordingClient((request) => {
            if (isHeld || bodies.length > 1) return recipeResponse(request, [HISTORY]);
            const { signal } = calls.at(-1) as RecordedCall;
            asked.resolve();
            return new Promise((_, reject) =>
                signal?.addEventListener("abort", () => reject(signal.reason)),
            );
        });
        const deps = makeDeps();
        // No cancel ends this read, so the first pass keeps the session's place until it is answered.
        Object.assign(deps.client.session, {
            get: async () => {
                reads.resolve();
                await read.promise;
                return { data: { directory: "/project" } };
            },
        });
        const transform = createRustModeTransform(deps, { moduleClient: client });
        const prompt = async (count: number) => {
            const output = { messages: rowMessages(sessionId, rawRows(count)) };
            const outcome = await transform.run(sessionId, output);
            return [outcome?.kind, output.messages[0]?.info.id];
        };
        const one = prompt(1);
        await reads.promise;
        transform.turnOver(sessionId);
        const two = prompt(2);
        if (!isHeld) {
            read.resolve();
            await asked.promise;
        }
        transform.turnOver(sessionId);
        const three = prompt(3);
        await Bun.sleep(0);
        read.resolve();
        expect(await three).toEqual(["applied", "history"]);
        expect(await one).toEqual([undefined, "m-1"]);
        expect(await two).toEqual([undefined, "m-1"]);
        // The second one took no place that the third needed.
        expect(bodies).toHaveLength(isHeld ? 1 : 2);
        expect(bodies.at(-1)?.native_messages).toHaveLength(3);
    });

    it("serves the prompt behind a summary call that was stopped, though no prompt of its array was reported", async () => {
        const sessionId = `rust-stopped-compact-${crypto.randomUUID()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const read = Promise.withResolvers<{ data: { directory: string } }>();
        const { client } = recordingClient((request) =>
            recipeResponse(request, [], LEFT_TO_OPENCODE),
        );
        const deps = makeDeps();
        const transform = createRustModeTransform(deps, { moduleClient: client });
        await transform.run(sessionId, { messages: makeMessages(sessionId) });
        Object.assign(deps.client.session, { get: () => read.promise });
        // OpenCode has reported the message that asks for the summary, and nothing before it.
        transform.promptShown(sessionId, "m-asks");
        transform.compacting(sessionId);
        const stopped = transform.run(sessionId, { messages: makeMessages(sessionId) });
        transform.turnOver(sessionId);
        const next = transform.run(sessionId, { messages: makeMessages(sessionId) });
        read.resolve({ data: { directory: "/project" } });
        expect((await next)?.kind).toBe("applied");
        expect(await stopped).toBeUndefined();
    });

    it("leaves OpenCode the array of its own summary call as it cut it, but where the daemon leaves the folding to OpenCode", async () => {
        const pair = { mid: "m-3", sequence: 1 };
        for (const [compactionOff, answered, begins] of [
            [false, {}, false],
            // The settings leave the folding to OpenCode, and the daemon has not come to it yet.
            [true, {}, false],
            [true, LEFT_TO_OPENCODE, true],
            [false, LEFT_TO_OPENCODE, true],
            // Nothing was answered since OpenCode started.
            [true, undefined, false],
            [false, undefined, false],
        ] as const) {
            const sessionId = `rust-own-summary-${crypto.randomUUID()}`;
            installAvailabilityDb(sessionId, {});
            installRawRows(sessionId, rawRows(5));
            const front = {
                info: { id: "eidnara_front", role: "user", sessionID: sessionId },
                parts: [{ type: "text", text: "a fold", synthetic: true }],
            };
            const isFolded = answered !== LEFT_TO_OPENCODE;
            const { client, bodies, discoveries } = recordingClient(
                (request) => {
                    const window = request.native_messages as MessageLike[];
                    const end = isFolded
                        ? window.findIndex(({ info }) => info?.id === pair.mid)
                        : -1;
                    return recipeResponse(
                        request,
                        [structuredClone(front), ...window.slice(end + 1)],
                        {
                            ...(isFolded ? { boundary: pair, boundary_id: "m-3#0" } : {}),
                            ...answered,
                        },
                    );
                },
                undefined,
                () => ({ anchors: [] }),
            );
            const transform = createRustModeTransform(
                { ...makeDeps(), compactionOff, reduceOff: compactionOff },
                { moduleClient: client },
            );
            const rows = rowMessages(sessionId, rawRows(5));
            if (answered) await transform.run(sessionId, { messages: [...rows] });
            const before = { sent: bodies.length, asked: discoveries.length };

            transform.compacting(sessionId);
            // Nor does a message of the daemon's that a plugin has put back come into OpenCode's summary.
            const old = { ...front, info: { ...front.info, id: "eidnara_old" } };
            const cut = { messages: [old, ...rows.slice(0, 2)] as unknown[] };
            const outcome = await transform.run(sessionId, cut);
            const label = JSON.stringify({ compactionOff, answered });
            // That call is no request of the session, so its pass has no outcome either.
            expect(outcome, label).toBeUndefined();
            expect(bodies.length - before.sent, label).toBe(begins ? 1 : 0);
            if (begins) {
                expect(cut.messages[0], label).toMatchObject({ parts: front.parts });
                continue;
            }
            expect(discoveries, label).toHaveLength(before.asked);
            expect(cut.messages, label).toHaveLength(2);
            for (const [index, message] of cut.messages.entries())
                expect(message, label).toBe(rows[index]);

            // The mark was for that array alone, and the next request goes on from the fold in use.
            const next = { messages: [...rows] as unknown[] };
            expect((await transform.run(sessionId, next))?.kind, label).toBe("applied");
            expect(bodies.at(-1)?.boundary, label).toEqual(answered ? pair : null);
        }
    });

    it("serves a prompt that waits behind a stopped one where the stop is reported once more", async () => {
        const sessionId = `rust-stopped-again-${crypto.randomUUID()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const read = Promise.withResolvers<{ data: { directory: string } }>();
        const { client } = recordingClient((request) => recipeResponse(request, []));
        const deps = makeDeps();
        Object.assign(deps.client.session, { get: () => read.promise });
        const transform = createRustModeTransform(deps, { moduleClient: client });
        const [first, second] = [1, 2].map(() => ({ messages: makeMessages(sessionId) }));
        const stopped = transform.run(sessionId, first as { messages: unknown[] });
        transform.turnOver(sessionId);
        const next = transform.run(sessionId, second as { messages: unknown[] });
        transform.turnOver(sessionId);
        read.resolve({ data: { directory: "/project" } });
        await Promise.all([next, stopped]);
        // The daemon's answer takes every message out.
        expect(second?.messages).toHaveLength(0);
        expect(first?.messages).toHaveLength(makeMessages(sessionId).length);
    });

    it.each([
        ["its own message", undefined],
        ["the message before it alone", "applied"],
    ])("ends the wait of a prompt where the end of a turn is reported behind %s", async (behind, kind) => {
        const sessionId = `rust-late-stop-${crypto.randomUUID()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const model = { providerID: "eidnara-test", modelID: "long-window" };
        const FOLDED = { info: { id: "history", role: "user" }, parts: [] };
        let looks = 0;
        const { client } = recordingClient(
            (request, index) =>
                index === 0
                    ? recipeResponse(request, request.native_messages as unknown[], {
                          history_summarizer: { fired: false, no_fire: "busy" },
                      })
                    : recipeResponse(request, [FOLDED]),
            (method) => {
                if (method !== "session.status") return undefined;
                looks += 1;
                if (looks === 1) {
                    transform.promptShown(sessionId, "m-10");
                    if (behind === "its own message") transform.promptShown(sessionId, "m-30");
                    // OpenCode reports the older message once more when it has summed it up.
                    transform.promptShown(sessionId, "m-10");
                    transform.turnOver(sessionId);
                }
                return { ok: true, history_summarizer: { run_alive: looks < 2 } };
            },
        );
        const modelLimits = createModelLimits();
        modelLimits.table = new Map([["eidnara-test/long-window", { inputLimit: 50_000 }]]);
        modelLimits.seedLoaded = true;
        const transform = createRustModeTransform(
            { ...makeDeps(), modelLimits },
            { moduleClient: client },
        );
        const row = (id: string, info: Record<string, unknown>, text: string) => ({
            info: { id, sessionID: sessionId, ...info },
            parts: [{ type: "text", text }],
        });
        const answered = {
            ...model,
            finish: "stop",
            time: { created: 1, completed: 2 },
            tokens: { input: 100, output: 7, cache: { read: 49_000, write: 500 } },
        };
        const output = {
            messages: [
                row("m-10", { role: "user", model }, "first"),
                row("m-20", { role: "assistant", ...answered }, "an answer"),
                row("m-30", { role: "user", model }, "x y ".repeat(875)),
                // A message of the daemon's that a plugin has put back is nobody's prompt.
                row("eidnara_m1", { role: "user" }, "the changes since"),
            ],
        };
        expect((await transform.run(sessionId, output))?.kind).toBe(kind as "applied");
        expect(output.messages.map(({ info }) => info.id)).toEqual(
            kind === "applied" ? ["history"] : ["m-10", "m-20", "m-30"],
        );
    });

    it("tells the daemon nothing more of the notes of a stopped turn, and its lane is free for the next prompt", async () => {
        const sessionId = `rust-stopped-notes-${crypto.randomUUID()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const acked = Promise.withResolvers<void>();
        const { client: daemon, calls } = recordingClient((request, index) =>
            recipeResponse(request, [], {
                ...(index === 0
                    ? {
                          note_deliveries: ["pass-1", "pass-2"].map((id) => ({
                              transform_pass_id: id,
                              note_ids: [1],
                          })),
                      }
                    : {}),
            }),
        );
        // The transport itself, since its calls of one session stand in one row.
        const transport = new HostModuleTransport(join(tmpdir(), "unused-eidnara-host.json"));
        const host = {
            authenticated: { daemonId: Uint8Array.of(1) },
            hostStatus: async () => ({ health: "ok", metrics: {}, wireDigest: WIRE_DIGEST }),
            routeOpen: async () => new RouteHandle(7, 1),
            closeRoute: async () => {},
            request: (
                _: RouteHandle,
                body: { method: "transform" },
                { signal }: { signal?: AbortSignal },
            ) => {
                const answer = daemon.call({
                    sessionId,
                    projectRoot: "",
                    method: body.method,
                    body,
                });
                if ((body.method as string) !== "transform.ack") return answer;
                acked.resolve();
                return new Promise((_, reject) =>
                    signal?.addEventListener("abort", () => {
                        const aborted = new HostCallError("outcome_unknown", "aborted", "aborted");
                        // The daemon has taken the cancel.
                        reject(Object.assign(aborted, { cleanup: Promise.resolve() }));
                    }),
                );
            },
        } as unknown as HostClient;
        Object.assign(transport, {
            client: host,
            ensureConnected: async () => ({ client: host, generation: 0 }),
        });
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: { call: (args) => transport.call(args) },
        });
        const stopped = transform.run(sessionId, { messages: makeMessages(sessionId) });
        await acked.promise;
        transform.turnOver(sessionId);
        const next = transform.run(sessionId, { messages: makeMessages(sessionId) });
        const waits = Bun.sleep(1_000).then(() => "waits for the notes");
        expect(await Promise.race([next.then((outcome) => outcome?.kind), waits])).toBe("applied");
        await stopped;
        const told = calls.map(({ method }) => method).filter((method) => method !== "transform");
        expect(told).toEqual(["transform.ack"]);
    });

    it("lets a pass end by itself where the end of a turn is reported while it runs", async () => {
        const sessionId = `rust-late-idle-${crypto.randomUUID()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const asked = Promise.withResolvers<void>();
        const answer = Promise.withResolvers<void>();
        const { client } = recordingClient(async (request) => {
            asked.resolve();
            await answer.promise;
            return recipeResponse(request, []);
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const output = { messages: makeMessages(sessionId) };
        const running = transform.run(sessionId, output);
        await asked.promise;
        // The event can be late, and of the turn before.
        transform.turnOver(sessionId);
        answer.resolve();
        await running;
        expect(output.messages).toHaveLength(0);
    });

    it("sends the previous response's cache counts beside its pressure usage from one snapshot", async () => {
        const sessionId = `rust-cache-usage-${Date.now()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const { client, bodies } = recordingClient((request) => recipeResponse(request, []));
        const deps = makeDeps();
        const transform = createRustModeTransform(deps, { moduleClient: client });
        const entry = (inputTokens: number, readTokens: number, writeTokens: number) => ({
            usage: {
                percentage: inputTokens / 1_280,
                inputTokens,
                cache: { readTokens, writeTokens },
            },
            updatedAt: Date.now(),
            lastResponseTime: Date.now(),
            hasUsageTokens: true,
        });

        deps.contextUsageMap.set(sessionId, entry(64_000, 60_000, 3_000));
        await transform.run(sessionId, { messages: [...makeMessages(sessionId)] });
        deps.contextUsageMap.set(sessionId, entry(10_000, 0, 0));
        await transform.run(sessionId, { messages: [...makeMessages(sessionId)] });

        expect(bodies[0]?.usage).toEqual({
            current_total_input_tokens: 64_000,
            context_limit_tokens: 128_000,
        });
        expect(bodies[0]?.prev_response_cache_usage).toEqual({
            cache_read_tokens: 60_000,
            cache_write_tokens: 3_000,
        });
        expect(bodies[1]?.usage).toEqual({
            current_total_input_tokens: 10_000,
            context_limit_tokens: 128_000,
        });
        expect(bodies[1]?.prev_response_cache_usage).toEqual({
            cache_read_tokens: 0,
            cache_write_tokens: 0,
        });
    });

    const GATED_MODEL = { providerID: "eidnara-test", modelID: "gated-window" };

    /** Reports `limit` as the models.dev limit for `GATED_MODEL`, the one source the invocation gate reads. */
    function trustContextLimit(limit: number) {
        return spyOn(eventResolvers, "resolveTrustedContextLimit").mockImplementation(
            (providerID, modelID) =>
                providerID === GATED_MODEL.providerID && modelID === GATED_MODEL.modelID
                    ? limit
                    : undefined,
        );
    }

    function gatedMessages(sessionId: string): MessageLike[] {
        const messages = makeMessages(sessionId);
        (messages[0]!.info as Record<string, unknown>).model = GATED_MODEL;
        return messages;
    }

    for (const fits of [true, false]) {
        it(`${fits ? "publishes when the whole invocation fits the context limit with headroom" : "declines the pass when the whole invocation exceeds the context limit"} and leaves the host array intact`, async () => {
            const sessionId = `rust-invocation-budget-${fits}-${Date.now()}`;
            installAvailabilityDb(sessionId, {});
            installRawRows(sessionId, rawRows(1));
            const messages = gatedMessages(sessionId);
            const candidate = [...messages, ...makeMessages(sessionId)];
            const charge = chargeInvocation(
                candidate.map((entry) => editRecipe.canonicalJsonLength(entry)),
                { headroomPermille: 250, profile: "opencode-heuristic" },
            );
            const charged = charge.chargedTokens;
            const { client, calls } = recordingClient((request) =>
                recipeResponse(request, candidate),
            );
            const deps = makeDeps();
            const limit = fits ? charged : charged - 1;
            const limitSpy = trustContextLimit(limit);
            // The usage sample inverts to the opposite verdict, so the gate is proven to read the trusted limit.
            const invertedLimit = fits ? charged - 1 : charged + 1_000;
            deps.contextUsageMap.set(sessionId, {
                usage: { percentage: 50, inputTokens: invertedLimit / 2 },
                updatedAt: Date.now(),
                lastResponseTime: Date.now(),
                hasUsageTokens: true,
                model: GATED_MODEL,
            });
            const transform = createRustModeTransform(deps, { moduleClient: client });
            const member = messages[0];
            const output = { messages: [...messages] as unknown[] };
            const array = output.messages;
            const logSpy = spyOn(logger.sessionLog, "warn");
            const debugSpy = spyOn(logger.sessionLog, "debug");
            try {
                await transform.run(sessionId, output);
                expect(
                    sessionLogs(debugSpy, sessionId).find((line) => line.startsWith("rust pass:")),
                ).toContain(
                    `admission=${fits ? "fits" : "declined"} invocation_bytes=${charge.bytes} invocation_charged=${charged} `,
                );
                expect(output.messages).toBe(array);
                expect(calls).toHaveLength(1);
                if (fits) {
                    expect(output.messages).toEqual(candidate);
                } else {
                    expect(output.messages).toHaveLength(1);
                    expect(output.messages[0]).toBe(member);
                    expect(
                        sessionLogs(logSpy, sessionId).some((line) =>
                            line.includes(
                                `pass declined: invocation_budget (${charged} charged tokens over ${limit}, growing from`,
                            ),
                        ),
                    ).toBe(true);
                }
                expect(transform.getState(sessionId).failureCount).toBe(0);
            } finally {
                logSpy.mockRestore();
                debugSpy.mockRestore();
                limitSpy.mockRestore();
            }
        });
    }

    // Rejects an adapter whose rows no longer reach the gate. The bytes keep the block out in each case, and a count over
    // the limit is told by the decline's line: 27,500, and 1,769 bytes since, which are 506 tokens. Those are the texts of
    // 1,750, 2 and 5 bytes with the word `text` of each part's type.
    it.each([
        ["under the limit", 14_720, GATED_MODEL, undefined],
        ["over the limit with the new text", 27_500, GATED_MODEL, "charged tokens, 28006 counted,"],
        ["of another model", 14_720, { ...GATED_MODEL, modelID: "other" }, "charged tokens over"],
    ])("reads OpenCode's own row of the latest answer for the gate: a count %s", async (name, tokens, by, declined) => {
        const admission = declined ? "declined" : "fits";
        const sessionId = `rust-invocation-count-${admission}-${name.length}-${Date.now()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(3));
        const row = (id: string, info: object, text: string): MessageLike => ({
            info: { id, sessionID: sessionId, ...info } as MessageLike["info"],
            parts: [{ type: "text", text }],
        });
        const user = { role: "user", model: GATED_MODEL };
        const messages = [
            row("m-1", user, "word ".repeat(16_000)),
            row(
                "m-2",
                {
                    role: "assistant",
                    ...by,
                    finish: "stop",
                    time: { created: 2, completed: 3 },
                    tokens: {
                        input: 720,
                        output: 5,
                        cache: { read: tokens - 1_720, write: 1_000 },
                    },
                },
                "ok",
            ),
            row("m-3", user, "go on"),
        ];
        const block = {
            info: { id: "eidnara_m0", role: "user" },
            parts: [{ type: "text", text: "r".repeat(1_750) }],
        };
        const { client } = recordingClient((request) =>
            recipeResponse(request, [block, ...messages]),
        );
        const limitSpy = trustContextLimit(27_904);
        const debugSpy = spyOn(logger.sessionLog, "debug");
        const warnSpy = spyOn(logger.sessionLog, "warn");
        try {
            const output = { messages: [...messages] as unknown[] };
            await createRustModeTransform(makeDeps(), { moduleClient: client }).run(
                sessionId,
                output,
            );
            const passLine = sessionLogs(debugSpy, sessionId).find((line) =>
                line.startsWith("rust pass:"),
            );
            expect(passLine).toContain(` admission=${admission} `);
            const declines = sessionLogs(warnSpy, sessionId);
            expect(declines).toEqual(declined ? [expect.stringContaining(declined)] : []);
            expect(output.messages).toHaveLength(declined ? 3 : 4);
        } finally {
            warnSpy.mockRestore();
            debugSpy.mockRestore();
            limitSpy.mockRestore();
        }
    });

    it("publishes a candidate over the context limit when it is no larger than the incoming surface", async () => {
        const sessionId = `rust-invocation-shrinks-${Date.now()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const messages = gatedMessages(sessionId);
        const candidate = makeMessages(sessionId);
        const { client } = recordingClient((request) => recipeResponse(request, candidate));
        const deps = makeDeps();
        const limitSpy = trustContextLimit(1);
        deps.contextUsageMap.set(sessionId, {
            usage: { percentage: 50, inputTokens: 1 },
            updatedAt: Date.now(),
            lastResponseTime: Date.now(),
            hasUsageTokens: true,
            model: GATED_MODEL,
        });
        const transform = createRustModeTransform(deps, { moduleClient: client });
        const output = { messages: [...messages] as unknown[] };
        const debugSpy = spyOn(logger.sessionLog, "debug");
        try {
            await transform.run(sessionId, output);
            expect(
                sessionLogs(debugSpy, sessionId).find((line) => line.startsWith("rust pass:")),
            ).toContain("admission=shrinks ");
        } finally {
            debugSpy.mockRestore();
            limitSpy.mockRestore();
        }
        expect(output.messages).toEqual(candidate);
    });

    it("publishes a small addition to a window that tool metadata puts over the limit", async () => {
        const sessionId = `rust-invocation-small-growth-${Date.now()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        // OpenCode's bash part carries its output twice, as the model reads it and in its metadata.
        const output = "x".repeat(100_000);
        const messages = [
            ...gatedMessages(sessionId),
            {
                info: { id: "m-tool", role: "assistant", sessionID: sessionId, ...GATED_MODEL },
                parts: [
                    {
                        type: "tool",
                        tool: "bash",
                        callID: "c1",
                        state: {
                            status: "completed",
                            input: { command: "ls" },
                            output,
                            metadata: { output },
                        },
                    },
                ],
            },
        ];
        const front = {
            info: { id: "eidnara:synthetic:m0", role: "user", sessionID: sessionId },
            parts: [{ type: "text", text: "the memory block" }],
        };
        const { client } = recordingClient((request) => ({
            ...recipeResponse(request, []),
            operations: [
                { op: "insert", values: [front] },
                { op: "keep", source: "input", start: 0, count: messages.length },
            ],
        }));
        // The model reads the output once, about 29,000 tokens; the array is charged about 72,000.
        const limitSpy = trustContextLimit(50_000);
        const debugSpy = spyOn(logger.sessionLog, "debug");
        const target = { messages: [...messages] as unknown[] };
        try {
            const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
            await transform.run(sessionId, target);
            expect(
                sessionLogs(debugSpy, sessionId).find((line) => line.startsWith("rust pass:")),
            ).toContain("admission=small_growth ");
        } finally {
            debugSpy.mockRestore();
            limitSpy.mockRestore();
        }
        expect(target.messages).toEqual([front, ...messages]);
    });

    it("keeps the answered input count when the selected model has no known limit", async () => {
        const sessionId = `rust-usage-model-switch-${crypto.randomUUID()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(5));
        const previous = { providerID: "fixture-provider", modelID: "large-window" };
        const selected = { ...previous, modelID: "unlisted-window" };
        const deps = makeDeps();
        const limits = createModelLimits();
        limits.table = new Map([["fixture-provider/large-window", { inputLimit: 1_000_000 }]]);
        deps.modelLimits = limits;
        deps.historyBudgetPercentage = 0.15;
        deps.executeThresholdTokens = { default: 300_000 };
        deps.contextUsageMap.set(sessionId, {
            usage: { percentage: 15, inputTokens: 150_000 },
            updatedAt: Date.now(),
            hasUsageTokens: true,
            model: previous,
        });
        const { client, bodies } = recordingClient((request) => recipeResponse(request, []));
        const transform = createRustModeTransform(deps, { moduleClient: client });
        const prompt = (id: string, created: number, model: typeof previous) => ({
            info: { id, role: "user", sessionID: sessionId, time: { created }, model },
            parts: [{ type: "text", text: "Continue." }],
        });
        const answered = [
            prompt("m-1", 1, previous),
            {
                info: { id: "m-2", role: "assistant", sessionID: sessionId, ...previous },
                parts: [{ type: "text", text: "Here is the answer." }],
            },
        ];
        const switched = [...answered, prompt("m-3", 3, selected)];
        const retry = [
            ...switched,
            {
                info: {
                    id: "m-4",
                    role: "assistant",
                    sessionID: sessionId,
                    ...selected,
                    time: { created: 4, completed: 5 },
                    error: { name: "ContextOverflowError", data: { message: "too long" } },
                },
                parts: [],
            },
            prompt("m-5", 6, selected),
        ];
        await transform.run(sessionId, { messages: [...answered] });
        await transform.run(sessionId, { messages: [...switched] });
        expect((await transform.run(sessionId, { messages: [...retry] }))?.kind).toBe("applied");
        await transform.run(sessionId, { messages: [...retry] });

        expect(bodies).toHaveLength(4);
        expect(bodies[0]).toMatchObject({
            model_key: "fixture-provider/large-window",
            usage: { current_total_input_tokens: 150_000, context_limit_tokens: 1_000_000 },
            effective_execute_threshold: 30,
            history_budget_tokens: 45_000,
        });
        for (const body of bodies.slice(1)) {
            expect(body).toMatchObject({
                model_key: "fixture-provider/unlisted-window",
                effective_execute_threshold: 65,
            });
            expect(body.geometry).toBeUndefined();
            expect(body.history_budget_tokens).toBeUndefined();
        }
        expect(bodies[1]?.usage).toEqual({
            current_total_input_tokens: 150_000,
            context_limit_tokens: 0,
        });
        expect(bodies[2]?.usage).toMatchObject({ context_limit_tokens: DEFAULT_CONTEXT_LIMIT });
        const recovery = bodies[2]?.usage as { current_total_input_tokens: number } | undefined;
        expect(recovery?.current_total_input_tokens).toBeGreaterThan(DEFAULT_CONTEXT_LIMIT);
        expect(recovery?.current_total_input_tokens).toBeLessThanOrEqual(
            DEFAULT_CONTEXT_LIMIT + 1_000,
        );
        expect(bodies[3]?.usage).toEqual(bodies[1]?.usage);
    });

    it("gates nothing for a model models.dev cannot name, although its usage sample inverts to the 128k default", async () => {
        const sessionId = `rust-invocation-untrusted-limit-${Date.now()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const model = { providerID: "unknown-provider", modelID: "unknown-model-xyz" };
        expect(
            resolveTrustedContextLimit(model.providerID, model.modelID, undefined),
        ).toBeUndefined();
        // Every producer of `usage.percentage` divides by `resolveContextLimit`, which is the 128k default for this model, so inverting the sample recovers a limit the host never reported.
        const inputTokens = 64_000;
        const percentage =
            (inputTokens / resolveContextLimit(model.providerID, model.modelID, undefined)) * 100;
        expect(Math.round(inputTokens / (percentage / 100))).toBe(DEFAULT_CONTEXT_LIMIT);
        const messages = makeMessages(sessionId);
        (messages[0]!.info as Record<string, unknown>).model = model;
        // 128k tokens at 3.5 chars per token under 25% headroom is about 358k canonical characters; this candidate grows past it.
        const candidate = [
            ...messages,
            ...rowMessages(sessionId, rawRows(1), () => "x".repeat(400_000)),
        ];
        expect(
            chargeInvocation(
                candidate.map((entry) => editRecipe.canonicalJsonLength(entry)),
                { headroomPermille: 250, profile: "opencode-heuristic" },
            ).chargedTokens,
        ).toBeGreaterThan(DEFAULT_CONTEXT_LIMIT);
        const { client } = recordingClient((request) => recipeResponse(request, candidate));
        const deps = makeDeps();
        deps.contextUsageMap.set(sessionId, {
            usage: { percentage, inputTokens },
            updatedAt: Date.now(),
            lastResponseTime: Date.now(),
            hasUsageTokens: true,
            model,
        });
        const transform = createRustModeTransform(deps, { moduleClient: client });
        const output = { messages: [...messages] as unknown[] };
        const logSpy = spyOn(logger.sessionLog, "warn");
        const debugSpy = spyOn(logger.sessionLog, "debug");
        try {
            await transform.run(sessionId, output);
            expect(
                sessionLogs(debugSpy, sessionId).find((line) => line.startsWith("rust pass:")),
            ).toContain("admission=limit_unknown ");
            expect(
                sessionLogs(logSpy, sessionId).filter((line) =>
                    line.includes("pass declined: invocation_budget"),
                ),
            ).toEqual([]);
            expect(output.messages).toEqual(candidate);
            expect(transform.getState(sessionId).failureCount).toBe(0);
        } finally {
            logSpy.mockRestore();
            debugSpy.mockRestore();
        }
    });

    it("sends the combined todowrite map and live-permission verdict", async () => {
        const sessionId = `rust-todo-permission-denied-${Date.now()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const { client, bodies } = recordingClient((request) => recipeResponse(request, []));
        const deps = makeDeps();
        const agents = mock(async () => ({
            data: [{ name: "build", permission: { todowrite: "deny" } }],
        }));
        deps.client = {
            app: { agents },
            session: {
                get: async () => ({
                    data: { agent: "build", directory: "/tmp/project" },
                }),
            },
        } as never;
        const transform = createRustModeTransform(deps, { moduleClient: client });
        const messages = makeMessages(sessionId);
        (messages[0]!.info as { tools?: Record<string, boolean> }).tools = {};
        (messages[0]!.info as { agent?: string }).agent = "build";

        await transform.run(sessionId, { messages: messages as unknown[] });

        expect(agents).toHaveBeenCalledTimes(1);
        expect(bodies[0]?.todo_tool_present).toBe(false);
    });

    it("sends todowrite absent when an empty-cache permission read never settles", async () => {
        const sessionId = `rust-todo-permission-hang-${Date.now()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const { client, bodies } = recordingClient((request) => recipeResponse(request, []));
        const deps = makeDeps();
        const agents = mock(() => new Promise<never>(() => {}));
        deps.client = {
            app: { agents },
            session: {
                get: async () => ({
                    data: { agent: "build", directory: "/tmp/project" },
                }),
            },
        } as never;
        const transform = createRustModeTransform(deps, { moduleClient: client });
        const messages = makeMessages(sessionId);
        (messages[0]!.info as { tools?: Record<string, boolean> }).tools = {};
        (messages[0]!.info as { agent?: string }).agent = "build";

        const startedAt = performance.now();
        await transform.run(sessionId, { messages: messages as unknown[] });
        const elapsedMs = performance.now() - startedAt;

        expect(agents).toHaveBeenCalledTimes(1);
        expect(bodies).toHaveLength(1);
        expect(bodies[0]?.todo_tool_present).toBe(false);
        expect(elapsedMs).toBeGreaterThanOrEqual(1_500);
        expect(elapsedMs).toBeLessThan(10_000);
    });

    it("logs a synthetic-turn cascade once after three consecutive synthetic turns", async () => {
        const sessionId = `rust-synthetic-cascade-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const { client, bodies } = recordingClient((request) =>
            recipeResponse(request, [{ role: "assistant", parts: [] }]),
        );
        const logSpy = spyOn(logger.sessionLog, "warn");
        try {
            const transform = createRustModeTransform(makeDeps(), {
                moduleClient: client,
            });
            for (let turn = 1; turn <= 4; turn += 1) {
                const input = [
                    ...makeMessages(sessionId),
                    {
                        info: {
                            id: `synthetic-${turn}`,
                            role: "user",
                            sessionID: sessionId,
                        },
                        parts: [{ type: "text", text: "synthetic turn", synthetic: true }],
                    },
                ];
                await transform.run(sessionId, { messages: input });
            }
            expect(transform.getState(sessionId).syntheticTurnCount).toBe(4);
            expect(bodies).toHaveLength(4);
            expect(
                sessionLogs(logSpy, sessionId).filter((message) =>
                    message.startsWith("rust synthetic-turn cascade: 3 consecutive"),
                ),
            ).toHaveLength(1);

            const realInput = makeMessages(sessionId);
            await transform.run(sessionId, { messages: realInput });
            expect(transform.getState(sessionId).syntheticTurnCount).toBe(0);
            expect(transform.getState(sessionId).syntheticCascadeLogged).toBe(false);
        } finally {
            logSpy.mockRestore();
        }
    });
});

describe("Rust mode transform transport", () => {
    for (const mismatch of ["thrown-code", "returned-code", "message"] as const) {
        it(`restarts a paged transform series after a ${mismatch} attempt mismatch`, async () => {
            const sessionId = `rust-series-restart-${mismatch}-${Date.now()}`;
            installAvailabilityDb(sessionId, {});
            installRawRows(sessionId, rawRows(1));
            const messages = makeMessages(sessionId);
            messages[0]!.parts = [{ type: "text", text: "x".repeat(600_000) }];
            const native = [{ role: "assistant", parts: [] }];
            let failedPageId: unknown;
            const { client, bodies } = recordingClient((page) => {
                if (page.transform_page_index === 1 && failedPageId === undefined) {
                    failedPageId = page.transform_page_id;
                    if (mismatch === "returned-code")
                        return { code: "authority_transform_page_attempt_mismatch" };
                    if (mismatch === "message")
                        throw new Error("module error: authority_transform_page_attempt_mismatch");
                    throw Object.assign(
                        new Error(
                            "transform page generation or envelope changed during collection",
                        ),
                        { code: "authority_transform_page_attempt_mismatch" },
                    );
                }
                return page.transform_page_complete === true
                    ? recipeResponse(page, native, {
                          decision: "HARD",
                          served_from: "transform",
                      })
                    : { staged: true };
            });
            const logSpy = spyOn(logger.sessionLog, "warn");
            try {
                const transform = createRustModeTransform(makeDeps(), {
                    moduleClient: client,
                    unpagedTransformMaxBytes: MODULE_PAGE_MAX_BYTES,
                });
                const output = { messages: messages as unknown[] };
                await transform.run(sessionId, output);

                const seriesStarts = bodies.filter((page) => page.transform_page_index === 0);
                expect(seriesStarts).toHaveLength(2);
                expect(new Set(seriesStarts.map((page) => page.transform_page_id)).size).toBe(2);
                expect(failedPageId).toBe(seriesStarts[0]?.transform_page_id);
                expect(output.messages).toEqual(native);
                expect(sessionLogs(logSpy, sessionId)).toContain(
                    `transform_series_restart reason=attempt_mismatch pages=${seriesStarts[0]?.transform_page_total} at_page=1`,
                );
            } finally {
                logSpy.mockRestore();
            }
        });
    }

    it("restarts a paged transform series after a mid-series reconnect", async () => {
        const sessionId = `rust-series-reconnect-${Date.now()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const messages = makeMessages(sessionId);
        messages[0]!.parts = [{ type: "text", text: "x".repeat(600_000) }];
        const native = [{ role: "assistant", parts: [] }];
        let reconnectReported = false;
        const { client, bodies, calls } = recordingClient((page) => {
            if (page.transform_page_index === 1 && !reconnectReported) {
                reconnectReported = true;
                return {
                    transport_status: "connection_generation_changed",
                    previous_generation: 3,
                    current_generation: 4,
                };
            }
            return page.transform_page_complete === true
                ? recipeResponse(page, native, {
                      decision: "HARD",
                      served_from: "transform",
                  })
                : { staged: true };
        });
        const logSpy = spyOn(logger.sessionLog, "warn");
        try {
            const transform = createRustModeTransform(makeDeps(), {
                moduleClient: client,
                unpagedTransformMaxBytes: MODULE_PAGE_MAX_BYTES,
            });
            const output = { messages: messages as unknown[] };
            await transform.run(sessionId, output);

            const seriesStarts = bodies.filter((body) => body.transform_page_index === 0);
            expect(seriesStarts).toHaveLength(2);
            expect(new Set(seriesStarts.map((body) => body.transform_page_id)).size).toBe(2);
            const continuation = calls.find(
                (call) => (call.body as Record<string, unknown>).transform_page_index === 1,
            );
            expect(continuation?.generationSensitive).toBe(true);
            expect(output.messages).toEqual(native);
            expect(sessionLogs(logSpy, sessionId)).toContain(
                `transform_series_restart reason=reconnect pages=${seriesStarts[0]?.transform_page_total} at_page=1`,
            );
        } finally {
            logSpy.mockRestore();
        }
    });

    it("clears Rust state, the retained output, and the transport route for a deleted session", async () => {
        const sessionId = `rust-clear-session-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const deleteSession = mock(async () => {});
        const closeSession = mock(() => {});
        const { client, bodies } = recordingClient((request) =>
            recipeResponse(request, [], { decision: "PASSTHROUGH" }),
        );
        client.deleteSession = deleteSession;
        client.closeSession = closeSession;
        const deps = makeDeps();
        deps.sessionDirectoryBySession?.set(sessionId, "/session/root-b");
        const transform = createRustModeTransform(deps, { moduleClient: client });
        for (let pass = 0; pass < 2; pass += 1) {
            const input = makeMessages(sessionId);
            await transform.run(sessionId, { messages: [...input] });
        }
        expect(bodies[1]?.previous_output_revision).toBeDefined();

        transform.clearSession(sessionId);
        await Bun.sleep(0);
        expect(deleteSession.mock.lastCall?.slice(0, 2)).toEqual([sessionId, "/session/root-b"]);
        expect(closeSession).toHaveBeenCalledWith(sessionId);
        const afterClear = makeMessages(sessionId);
        await transform.run(sessionId, { messages: [...afterClear] });

        expect(bodies[2]?.previous_output_revision).toBeUndefined();
        expect(bodies[2]?.native_messages).toHaveLength(afterClear.length);
        expect(transform.getState(sessionId).passCount).toBe(1);
    });

    it("cancels an active wrapup route before daemon deletion and closes the cleanup route", async () => {
        const sessionId = `rust-clear-active-wrapup-${Date.now()}`;
        const events: string[] = [];
        let activeRoute: "wrapup" | "delete" | null = "wrapup";
        const deleteSession = mock(async () => {
            events.push("delete");
            if (activeRoute === "wrapup") throw new Error("active wrapup still owns the route");
            activeRoute = "delete";
        });
        const closeSession = mock(() => {
            events.push(`close:${activeRoute ?? "none"}`);
            activeRoute = null;
        });
        const { client } = recordingClient((request) => recipeResponse(request, []));
        client.deleteSession = deleteSession;
        client.closeSession = closeSession;
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });

        transform.clearSession(sessionId);
        await Bun.sleep(0);

        expect(events).toEqual(["close:wrapup", "delete", "close:delete"]);
        expect(activeRoute).toBeNull();
    });

    it("serves the input unchanged without sending when the session is cleared during preflight", async () => {
        const sessionId = `rust-cleared-during-preflight-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        let releaseDirectoryRead: (() => void) | undefined;
        const deps = makeDeps();
        deps.client = {
            session: {
                get: () =>
                    new Promise<{ data: { directory: string } }>((resolve) => {
                        releaseDirectoryRead = () =>
                            resolve({ data: { directory: "/tmp/project" } });
                    }),
            },
        } as never;
        const deleteSession = mock(async () => {});
        const { client, calls } = recordingClient((request) => recipeResponse(request, []));
        client.deleteSession = deleteSession;
        const logSpy = spyOn(logger.sessionLog, "debug");
        try {
            const transform = createRustModeTransform(deps, { moduleClient: client });
            const messages = makeMessages(sessionId);
            const output = { messages: [...messages] as unknown[] };
            const pass = transform.run(sessionId, output);
            while (releaseDirectoryRead === undefined) await Bun.sleep(0);
            transform.clearSession(sessionId);
            releaseDirectoryRead?.();
            await pass;

            expect(calls.filter((call) => call.method === "transform")).toHaveLength(0);
            expect(output.messages).toEqual(messages);
            expect(transform.getState(sessionId).consecutiveFailures).toBe(0);
            expect(
                sessionLogs(logSpy, sessionId).some((message) =>
                    message.includes("pass declined: cleared"),
                ),
            ).toBe(true);
        } finally {
            logSpy.mockRestore();
        }
    });

    it("deletes the daemon session by its known directory when no pass has run in this process", async () => {
        const sessionId = `rust-clear-before-pass-${Date.now()}`;
        const deleteSession = mock(async () => {});
        const closeSession = mock(() => {});
        const { client } = recordingClient((request) => recipeResponse(request, []));
        client.deleteSession = deleteSession;
        client.closeSession = closeSession;
        const deps = makeDeps();
        deps.sessionDirectoryBySession?.set(sessionId, "/session/root-c");
        const transform = createRustModeTransform(deps, { moduleClient: client });

        transform.clearSession(sessionId);
        await Bun.sleep(0);
        expect(deleteSession.mock.lastCall?.slice(0, 2)).toEqual([sessionId, "/session/root-c"]);
        expect(closeSession).toHaveBeenCalledWith(sessionId);

        const other = `${sessionId}-launch-dir`;
        transform.clearSession(other);
        await Bun.sleep(0);
        expect(deleteSession).toHaveBeenCalledWith(other, "/tmp/project", expect.any(Function));
    });

    it("supersedes an older pass that finishes preflight after a newer pass starts", async () => {
        const sessionId = `rust-overlapping-preflight-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const started = Promise.withResolvers<void>();
        const directory = Promise.withResolvers<{ data: { directory: string } }>();
        const deps = makeDeps();
        deps.client = {
            session: {
                get: () => {
                    started.resolve();
                    return directory.promise;
                },
            },
        } as never;
        deps.sessionMetadataReadStateBySession = new Map();
        const { client, bodies } = recordingClient((request) =>
            recipeResponse(request, request.native_messages as unknown[]),
        );
        const transform = createRustModeTransform(deps, { moduleClient: client });
        const firstInput = makeMessages(sessionId);
        const firstOutput = { messages: [...firstInput] as unknown[] };
        const firstArray = firstOutput.messages;
        const firstMember = firstInput[0];
        const first = transform.run(sessionId, firstOutput);
        await Promise.race([started.promise, first]);
        const secondInput = makeMessages(sessionId);
        const secondOutput = { messages: [...secondInput] as unknown[] };
        const secondArray = secondOutput.messages;
        const secondMember = secondInput[0];
        const second = transform.run(sessionId, secondOutput);

        directory.resolve({ data: { directory: "/tmp/project" } });
        await Promise.all([first, second]);

        // The newer call declines while the older owner holds the session slot, and the older
        // owner is superseded before it can send: neither dispatches or publishes.
        expect(bodies).toHaveLength(0);
        expect(firstOutput.messages).toBe(firstArray);
        expect(firstOutput.messages[0]).toBe(firstMember);
        expect(secondOutput.messages).toBe(secondArray);
        expect(secondOutput.messages[0]).toBe(secondMember);
        // Only the admitted owner counts as a pass; the declined call never entered execution.
        expect(transform.getState(sessionId).passCount).toBe(1);
        expect(transform.getState(sessionId).failureCount).toBe(0);
        expect(transform.getState(sessionId).consecutiveFailures).toBe(0);
    });

    it("nacks note deliveries when a pass is superseded while its transform response is pending", async () => {
        const sessionId = `rust-overlapping-response-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const started = Promise.withResolvers<void>();
        const response = Promise.withResolvers<unknown>();
        const { client, bodies, calls } = recordingClient((request, index) => {
            if (index > 0) return recipeResponse(request, []);
            started.resolve();
            return response.promise;
        });
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const firstInput = makeMessages(sessionId);
        const firstOutput = { messages: [...firstInput] as unknown[] };
        const firstArray = firstOutput.messages;
        const firstMember = firstInput[0];
        const first = transform.run(sessionId, firstOutput);
        await Promise.race([started.promise, first]);
        expect(calls).toHaveLength(1);
        const secondInput = makeMessages(sessionId);
        const secondOutput = { messages: [...secondInput] };
        const secondArray = secondOutput.messages;
        const secondMember = secondInput[0];
        await transform.run(sessionId, secondOutput);

        response.resolve(
            recipeForLast(bodies, [{ info: { id: "superseded" }, parts: [] }], {
                note_deliveries: [{ transform_pass_id: "pass-superseded" }],
            }),
        );
        await first;

        expect(firstOutput.messages).toBe(firstArray);
        expect(firstOutput.messages[0]).toBe(firstMember);
        expect(secondOutput.messages).toBe(secondArray);
        expect(secondOutput.messages[0]).toBe(secondMember);
        // The newer call declined without dispatch; the superseded owner nacks its own deliveries.
        expect(calls.map((call) => call.method)).toEqual(["transform", "transform.nack"]);
        expect(transform.getState(sessionId).failureCount).toBe(0);
    });

    it("does not resurrect a retained output for a session cleared while its pass is in flight", async () => {
        const sessionId = `rust-clear-in-flight-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const started = Promise.withResolvers<void>();
        const release = Promise.withResolvers<void>();
        const bodies: Record<string, unknown>[] = [];
        const client: RustModeModuleClient = {
            call: async ({ method, body }) => {
                if (method === "transform.boundary") return { anchors: [] };
                const request = body as Record<string, unknown>;
                bodies.push(request);
                if (bodies.length === 2) {
                    started.resolve();
                    await release.promise;
                }
                return recipeResponse(request, []);
            },
        };
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const first = makeMessages(sessionId);
        await transform.run(sessionId, { messages: [...first] });

        const second = makeMessages(sessionId);
        const output = { messages: [...second] };
        const array = output.messages;
        const member = second[0];
        const inFlight = transform.run(sessionId, output);
        await Promise.race([started.promise, inFlight]);
        expect(bodies).toHaveLength(2);
        transform.clearSession(sessionId);
        release.resolve();
        await inFlight;
        expect(output.messages).toBe(array);
        expect(output.messages[0]).toBe(member);

        const third = makeMessages(sessionId);
        await transform.run(sessionId, { messages: [...third] });
        expect(bodies[2]?.previous_output_revision).toBeUndefined();
        expect(bodies[2]?.native_messages).toEqual(third);
        expect(transform.getState(sessionId).passCount).toBe(1);
    });

    it("evicts the least recently retained session's output and offers it no previous source", async () => {
        const capacity = __rustModeTransformTest.RETAINED_OUTPUT_SESSION_CAPACITY;
        const stamp = Date.now();
        const sessionIdAt = (index: number): string => `rust-retained-output-lru-${stamp}-${index}`;
        const bodiesBySession = new Map<string, Record<string, unknown>[]>();
        const client: RustModeModuleClient = {
            call: async ({ method, sessionId, body }) => {
                if (method === "transform.boundary") return { anchors: [] };
                const request = body as Record<string, unknown>;
                const list = bodiesBySession.get(sessionId) ?? [];
                list.push(request);
                bodiesBySession.set(sessionId, list);
                return recipeResponse(request, []);
            },
        };
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        for (let index = 0; index <= capacity; index += 1) {
            const sessionId = sessionIdAt(index);
            installRawRows(sessionId, rawRows(1));
            const input = makeMessages(sessionId);
            await transform.run(sessionId, { messages: [...input] });
        }

        const newest = sessionIdAt(capacity);
        const newestInput = makeMessages(newest);
        await transform.run(newest, { messages: [...newestInput] });
        expect(bodiesBySession.get(newest)?.[1]?.previous_output_revision).toBeDefined();

        const evicted = sessionIdAt(0);
        const evictedInput = makeMessages(evicted);
        await transform.run(evicted, { messages: [...evictedInput] });
        expect(bodiesBySession.get(evicted)?.[1]?.previous_output_revision).toBeUndefined();
        expect(bodiesBySession.get(evicted)?.[1]?.native_messages).toEqual(evictedInput);
    });

    it("keeps a session that serves its last applied output ahead of idle sessions in the eviction order", async () => {
        const capacity = __rustModeTransformTest.RETAINED_OUTPUT_SESSION_CAPACITY;
        const stamp = Date.now();
        const sessionIdAt = (index: number): string =>
            `rust-retained-output-recency-${stamp}-${index}`;
        const failing = sessionIdAt(0);
        let failNext = false;
        const bodiesBySession = new Map<string, Record<string, unknown>[]>();
        const client: RustModeModuleClient = {
            call: async ({ method, sessionId, body }) => {
                if (method === "transform.boundary") return { anchors: [] };
                const request = body as Record<string, unknown>;
                const list = bodiesBySession.get(sessionId) ?? [];
                list.push(request);
                bodiesBySession.set(sessionId, list);
                if (sessionId === failing && failNext) {
                    failNext = false;
                    throw new Error("daemon timed out");
                }
                return recipeResponse(request, []);
            },
        };
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        for (let index = 0; index < capacity; index += 1) {
            const sessionId = sessionIdAt(index);
            installRawRows(sessionId, rawRows(1));
            await transform.run(sessionId, { messages: [...makeMessages(sessionId)] });
        }

        // `failing` holds the oldest record; its failed pass serves the last applied output.
        failNext = true;
        const failedOutput = { messages: [...makeMessages(failing)] as unknown[] };
        await transform.run(failing, failedOutput);
        expect(failedOutput.messages).toHaveLength(0);
        expect(transform.getState(failing).failureCount).toBe(1);

        // Adding `newcomer` evicts `sessionIdAt(1)`, not `failing`, because the failed pass counts as use.
        const newcomer = sessionIdAt(capacity);
        installRawRows(newcomer, rawRows(1));
        await transform.run(newcomer, { messages: [...makeMessages(newcomer)] });

        await transform.run(failing, { messages: [...makeMessages(failing)] });
        expect(bodiesBySession.get(failing)?.[2]?.previous_output_revision).toBeDefined();
        const idle = sessionIdAt(1);
        await transform.run(idle, { messages: [...makeMessages(idle)] });
        expect(bodiesBySession.get(idle)?.[1]?.previous_output_revision).toBeUndefined();
    });

    for (const limit of ["session count", "byte budget"] as const) {
        it(`never releases an active capture lease when the ${limit} evicts its session's output`, async () => {
            const stamp = Date.now();
            const held = `rust-evict-held-${limit.replace(" ", "-")}-${stamp}`;
            const text = "y".repeat(100_000);
            const output = (sessionId: string) => [
                {
                    info: { id: "out", role: "user", sessionID: sessionId },
                    parts: [{ type: "text", text }],
                },
            ];
            const started = Promise.withResolvers<void>();
            const release = Promise.withResolvers<void>();
            const bodiesBySession = new Map<string, Record<string, unknown>[]>();
            let heldSignal: AbortSignal | undefined;
            const client: RustModeModuleClient = {
                call: async ({ method, sessionId, body, signal }) => {
                    if (method === "transform.boundary") return { anchors: [] };
                    const request = body as Record<string, unknown>;
                    const list = bodiesBySession.get(sessionId) ?? [];
                    list.push(request);
                    bodiesBySession.set(sessionId, list);
                    if (sessionId === held && list.length === 2) {
                        heldSignal = signal;
                        started.resolve();
                        await release.promise;
                    }
                    return recipeResponse(request, output(sessionId));
                },
            };
            const admission = new TransformCaptureAdmission();
            const transform = createRustModeTransform(makeDeps(), {
                moduleClient: client,
                captureAdmission: admission,
                // Each record charges about 300 KB of canonical and taped output; one fits and two do not.
                ...(limit === "byte budget" ? { retainedOutputBudgetBytes: 450_000 } : {}),
            });
            installRawRows(held, rawRows(1));
            await transform.run(held, { messages: [...makeMessages(held)] });
            const heldOutput = { messages: [...makeMessages(held)] as unknown[] };
            const inFlight = transform.run(held, heldOutput);
            await Promise.race([started.promise, inFlight]);
            expect(bodiesBySession.get(held)?.[1]?.previous_output_revision).toBeDefined();
            const charged = admission.chargedBytes;
            expect(admission.activePasses).toBe(1);
            expect(charged).toBeGreaterThan(0);

            const evictors =
                limit === "byte budget"
                    ? 1
                    : __rustModeTransformTest.RETAINED_OUTPUT_SESSION_CAPACITY;
            for (let index = 0; index < evictors; index += 1) {
                const other = `rust-evict-other-${stamp}-${index}`;
                installRawRows(other, rawRows(1));
                await transform.run(other, { messages: [...makeMessages(other)] });
            }
            // The held session's output was evicted while its lease stayed live and charged.
            expect(admission.activePasses).toBe(1);
            expect(admission.chargedBytes).toBe(charged);
            expect(heldSignal?.aborted).toBe(false);

            release.resolve();
            await inFlight;
            expect(heldOutput.messages).toEqual(output(held));
            expect(admission.activePasses).toBe(0);
            expect(admission.chargedBytes).toBe(0);
            await transform.run(held, { messages: [...makeMessages(held)] });
            expect(bodiesBySession.get(held)?.[2]?.previous_output_revision).toBeDefined();
        });
    }

    it("pages a multi-frame pass as a full send of the whole array", async () => {
        const sessionId = `rust-paged-full-send-${Date.now()}`;
        const rows = rawRows(3);
        installRawRows(sessionId, rows);
        const daemonLedger = { admit_us: 10, total_us: 90, window_messages: 4 };
        const { client, bodies } = recordingClient((request) =>
            recipeResponse(request, [], {
                decision: "PASSTHROUGH",
                timings: { handler_total: 1, total: 1, ledger: daemonLedger },
            }),
        );
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
            unpagedTransformMaxBytes: MODULE_PAGE_MAX_BYTES,
        });
        const ledgers: PassLedger[] = [];
        const unobserve = observePassLedgers((ledger) => {
            if (ledger.sessionId === sessionId) ledgers.push(ledger);
        });
        const buildMessages = () =>
            rowMessages(sessionId, rows, (row) =>
                row.id === "m-4" ? `large delta ${"x".repeat(700 * 1024)}` : `message ${row.id}`,
            );

        const initial = buildMessages();
        await transform.run(sessionId, { messages: [...initial] });
        rows.push({
            id: "m-4",
            timeCreated: 4,
            contributesOrdinal: true,
            hasValidInfo: true,
        });
        const appended = buildMessages();
        try {
            await transform.run(sessionId, { messages: [...appended] });
        } finally {
            unobserve();
        }
        // One ledger per pass: the paged pass reports the ledger its final response carried.
        expect(ledgers).toHaveLength(2);
        expect(ledgers[1]?.daemonLedger).toEqual(daemonLedger);

        const pages = bodies.filter((body) => "transform_page_id" in body);
        expect(pages.length).toBeGreaterThan(1);
        expect(
            pages.every((page) => Buffer.byteLength(JSON.stringify(page)) <= MODULE_PAGE_MAX_BYTES),
        ).toBe(true);
        expect(pages.some((page) => "tail_delta" in page || "full_array_fingerprint" in page)).toBe(
            false,
        );
        const pagedWire = JSON.stringify(pages);
        for (const text of ["message m-1", "message m-2", "message m-3", "large delta"])
            expect(pagedWire).toContain(text);
    });
});

describe("recipe application", () => {
    for (const mutationTime of ["before request", "pending response"] as const) {
        it(`rejects mutated retained output ${mutationTime}`, async () => {
            const sessionId = `retained-mutation-${mutationTime}-${Date.now()}`;
            installRawRows(sessionId, rawRows(1));
            const original = makeMessages(sessionId);
            const fresh = structuredClone(original);
            let detachedFirst: unknown;
            const mutate = () => {
                original[0].parts[0].text = "mutated".repeat(1024);
            };
            const { client, bodies, calls } = recordingClient(async (body, index) => {
                const request = JSON.parse(JSON.stringify(body));
                if (index === 0) detachedFirst = request.native_messages;
                if (index === 1 && mutationTime === "pending response") {
                    await Promise.resolve();
                    mutate();
                }
                return {
                    status: "ok",
                    base_revision: request.base_revision,
                    output_revision: `retained-${index}`,
                    ...(request.previous_output_revision
                        ? { previous_output_revision: request.previous_output_revision }
                        : {}),
                    operations: [
                        {
                            op: "keep",
                            source: request.previous_output_revision ? "previous" : "input",
                            start: 0,
                            count: 1,
                        },
                    ],
                    ...(index === 1
                        ? { note_deliveries: [{ transform_pass_id: "mutation-pass" }] }
                        : {}),
                };
            });
            const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
            const first = { messages: [...original] as unknown[] };
            await transform.run(sessionId, first);
            expect(first.messages[0]).toBe(original[0]);
            if (mutationTime === "before request") mutate();
            const second = { messages: [...fresh] as unknown[] };
            await transform.run(sessionId, second);
            expect(bodies).toHaveLength(2);
            expect(second.messages).toEqual(detachedFirst);
            expect(second.messages[0]).toBe(fresh[0]);
            if (mutationTime === "before request") {
                expect(bodies[1].previous_output_revision).toBeUndefined();
                expect(calls.at(-1)?.method).toBe("transform.ack");
            } else {
                expect(bodies[1].previous_output_revision).toBe("retained-0");
                expect(calls.at(-1)?.method).toBe("transform.nack");
            }
        });
    }

    it("keeps from the applied previous output and the submitted input, then acks its note deliveries", async () => {
        const sessionId = `rust-native-delta-ack-${Date.now()}`;
        const rows = rawRows(1);
        installRawRows(sessionId, rows);
        const first = [
            { info: { id: "m0" }, parts: [{ type: "text", text: "stable" }] },
            { info: { id: "m-1" }, parts: [{ type: "text", text: "old" }] },
        ];
        const inserted = {
            info: { id: "m-1" },
            parts: [{ type: "text", text: "new" }],
        };
        let firstOutputRevision: unknown;
        const { client, bodies, calls } = recordingClient((request, index) => {
            if (index === 0) {
                const response = recipeResponse(request, first);
                firstOutputRevision = response.output_revision;
                return response;
            }
            return {
                base_revision: request.base_revision,
                output_revision: "out-second",
                previous_output_revision: request.previous_output_revision,
                operations: [
                    { op: "keep", source: "previous", start: 0, count: 1 },
                    { op: "insert", values: [inserted] },
                    { op: "keep", source: "input", start: 1, count: 1 },
                ],
                note_deliveries: [{ transform_pass_id: "pass-1" }],
            };
        });
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const initial = rowMessages(sessionId, rows);
        await transform.run(sessionId, { messages: [...initial] });
        rows.push({
            id: "m-2",
            timeCreated: 2,
            contributesOrdinal: true,
            hasValidInfo: true,
        });
        const appended = rowMessages(sessionId, rows);
        const output = { messages: [...appended] as unknown[] };
        await transform.run(sessionId, output);

        // The second request advertises the first pass's applied output as its previous source.
        expect(typeof firstOutputRevision).toBe("string");
        expect(bodies[1]?.previous_output_revision).toBe(firstOutputRevision);
        expect(output.messages).toEqual([first[0], inserted, appended[1]]);
        expect(output.messages[0]).toBe(first[0]);
        expect(output.messages[2]).toBe(appended[1]);
        expect(calls.filter((call) => call.method !== "transform")).toEqual([
            {
                method: "transform.ack",
                generationSensitive: undefined,
                signal: expect.any(AbortSignal),
                body: {
                    method: "transform.ack",
                    session_id: sessionId,
                    transform_pass_id: "pass-1",
                },
            },
        ]);
    });

    it("attempts every ack sequentially before reporting aggregate failures", async () => {
        const sessionId = `rust-note-ack-isolation-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const ackFailure = new Error("first ack failed");
        let activeCalls = 0;
        let maxActiveCalls = 0;
        const native = [{ role: "assistant", parts: [] }];
        const { client, calls } = recordingClient(
            (request) => ({
                ...recipeResponse(request, native),
                note_deliveries: [
                    { transform_pass_id: "pass-1" },
                    { transform_pass_id: "pass-2" },
                    { transform_pass_id: "pass-3" },
                ],
            }),
            async (_method, body) => {
                activeCalls += 1;
                maxActiveCalls = Math.max(maxActiveCalls, activeCalls);
                try {
                    await Bun.sleep(0);
                    if (body.transform_pass_id === "pass-1") throw ackFailure;
                    return { ok: true };
                } finally {
                    activeCalls -= 1;
                }
            },
        );
        const logSpy = spyOn(logger.sessionLog, "warn");
        try {
            const transform = createRustModeTransform(makeDeps(), {
                moduleClient: client,
            });
            const input = makeMessages(sessionId);
            const output = { messages: [...input] as unknown[] };

            await transform.run(sessionId, output);

            expect(
                calls
                    .filter((call) => call.method === "transform.ack")
                    .map((call) => (call.body as Record<string, unknown>).transform_pass_id),
            ).toEqual(["pass-1", "pass-2", "pass-3"]);
            expect(maxActiveCalls).toBe(1);
            expect(output.messages).toEqual(native);
            expect(transform.getState(sessionId).failureCount).toBe(0);
            const aggregate = logSpy.mock.calls.find(
                ([, message]) => message === "rust note delivery ack failed (will retry):",
            )?.[2];
            expect(aggregate).toBeInstanceOf(AggregateError);
            expect((aggregate as AggregateError).errors).toEqual([ackFailure]);
        } finally {
            logSpy.mockRestore();
        }
    });

    it("keeps applied note output when a newer pass starts during the ack", async () => {
        const sessionId = `rust-note-ack-superseded-${Date.now()}`;
        installRawRows(sessionId, rawRows(3));
        let releaseAck: (() => void) | undefined;
        const firstNative = [{ info: { id: "first-applied" }, parts: [] }];
        const secondNative = [
            { info: { id: "second-applied-1" }, parts: [] },
            { info: { id: "second-applied-2" }, parts: [] },
        ];
        const { client, bodies } = recordingClient(
            (request, index) =>
                index === 0
                    ? {
                          ...recipeResponse(request, firstNative),
                          note_deliveries: [{ transform_pass_id: "pass-first" }],
                      }
                    : recipeResponse(request, secondNative),
            async (method) => {
                if (method === "transform.ack") {
                    await new Promise<void>((resolve) => {
                        releaseAck = resolve;
                    });
                }
                return { ok: true };
            },
        );
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const firstInput = rowMessages(sessionId, rawRows(1));
        const firstOutput = { messages: [...firstInput] as unknown[] };
        const first = transform.run(sessionId, firstOutput);
        while (releaseAck === undefined) await Bun.sleep(0);
        const secondInput = rowMessages(sessionId, rawRows(2));
        const secondOutput = { messages: [...secondInput] as unknown[] };
        const second = transform.run(sessionId, secondOutput);
        await second;
        releaseAck();
        await first;
        const thirdInput = rowMessages(sessionId, rawRows(3));
        await transform.run(sessionId, { messages: [...thirdInput] });

        expect(firstOutput.messages).toEqual(firstNative);
        expect(secondOutput.messages).toEqual(secondNative);
        expect(bodies[2]?.previous_output_revision).toBeDefined();
        expect(bodies[2]?.native_messages).toEqual(thirdInput);
        expect(transform.getState(sessionId).failureCount).toBe(0);
    });

    it("disposes each duplicate delivery pass ID only once", async () => {
        const sessionId = `rust-note-delivery-dedup-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const { client, calls } = recordingClient((request) => ({
            ...recipeResponse(request, []),
            note_deliveries: [
                { transform_pass_id: "pass-1" },
                { transform_pass_id: "pass-1" },
                { transform_pass_id: "pass-2" },
                { transform_pass_id: "pass-1" },
            ],
        }));
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const input = makeMessages(sessionId);

        await transform.run(sessionId, { messages: [...input] });

        expect(
            calls
                .filter((call) => call.method === "transform.ack")
                .map((call) => (call.body as Record<string, unknown>).transform_pass_id),
        ).toEqual(["pass-1", "pass-2"]);
    });

    it("attempts every nack without replacing the original apply error", async () => {
        const sessionId = `rust-note-nack-isolation-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const nackFailure = new Error("first nack failed");
        const { client, calls } = recordingClient(
            (request) => ({
                boundary_id: "m-1#0",
                ...recipeResponse(request, [{ role: "assistant", parts: [] }]),
                note_deliveries: [{ transform_pass_id: "pass-1" }, { transform_pass_id: "pass-2" }],
            }),
            (_method, body) => {
                if (body.transform_pass_id === "pass-1") throw nackFailure;
                return { ok: true };
            },
        );
        const logSpy = spyOn(logger.sessionLog, "warn");
        try {
            const transform = createRustModeTransform(makeDeps(), {
                moduleClient: client,
            });
            const input = makeMessages(sessionId);
            const output = { messages: [...input] as unknown[] };

            await transform.run(sessionId, output);

            expect(calls.map((call) => call.method)).toEqual([
                "transform",
                "transform.nack",
                "transform.nack",
            ]);
            expect(output.messages).toEqual(input);
            expect(transform.getState(sessionId).failureCount).toBe(1);
            const aggregate = logSpy.mock.calls.find(
                ([, message]) => message === "rust note delivery nack failed (ignored):",
            )?.[2];
            expect(aggregate).toBeInstanceOf(AggregateError);
            expect((aggregate as AggregateError).errors).toEqual([nackFailure]);
            const applyError = logSpy.mock.calls.find(([, message]) =>
                message.startsWith("rust transform failed; serving the input unchanged:"),
            )?.[2];
            expect(applyError).toBeInstanceOf(Error);
            expect(applyError).not.toBeInstanceOf(AggregateError);
            expect((applyError as Error).message).toContain("wire invariant failed");
        } finally {
            logSpy.mockRestore();
        }
    });

    it("nacks every delivery of an ok response that carries no recipe and does not retry", async () => {
        const sessionId = `rust-note-delivery-no-recipe-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const { client, bodies, calls } = recordingClient(() => ({
            status: "ok",
            served_from: "transform",
            note_deliveries: [
                { transform_pass_id: "pass-initial" },
                { transform_pass_id: "pass-shared" },
            ],
        }));
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const input = makeMessages(sessionId);
        const output = { messages: [...input] as unknown[] };

        await transform.run(sessionId, output);

        // A response without operations is an invalid recipe, not a request for another format.
        expect(bodies).toHaveLength(1);
        expect(output.messages).toEqual(input);
        expect(
            calls
                .filter((call) => call.method === "transform.nack")
                .map((call) => (call.body as Record<string, unknown>).transform_pass_id),
        ).toEqual(["pass-initial", "pass-shared"]);
        expect(calls.some((call) => call.method === "transform.ack")).toBe(false);
        expect(transform.getState(sessionId).failureCount).toBe(1);
    });

    it("nacks note deliveries and serves the input unchanged when the boundary lacks a synthetic m0", async () => {
        const sessionId = `rust-wire-invariant-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const input = makeMessages(sessionId);
        const { client, calls } = recordingClient((request) =>
            recipeResponse(
                request,
                [
                    {
                        info: { id: "eidnara_m0", role: "user", sessionID: sessionId },
                        parts: [{ type: "text", text: "not marked synthetic" }],
                    },
                ],
                {
                    action: "CACHE_HIT",
                    served_from: "transform",
                    boundary_id: "m-1#0",
                    note_deliveries: [{ transform_pass_id: "pass-1" }],
                },
            ),
        );
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const output = { messages: input as unknown[] };

        await transform.run(sessionId, output);

        expect(output.messages).toBe(input);
        expect(output.messages[0]).toEqual(input[0]);
        expect(calls.map((call) => call.method)).toEqual(["transform", "transform.nack"]);
        expect(transform.getState(sessionId).failureCount).toBe(1);
    });

    it("fails a pass whose response carries no recipe and recovers on the next full send", async () => {
        const sessionId = `rust-recipe-omission-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const { client, bodies } = recordingClient((request, index) => {
            if (index === 0)
                return recipeResponse(request, structuredClone(request.native_messages));
            if (index === 1) return { status: "ok", served_from: "transform" };
            return recipeResponse(request, structuredClone(request.native_messages));
        });
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const initial = makeMessages(sessionId);
        await transform.run(sessionId, { messages: [...initial] });

        const changed = structuredClone(initial);
        changed[0]!.parts = [{ type: "text", text: "changed after warm prime" }];
        const output = { messages: [...changed] as unknown[] };
        await transform.run(sessionId, output);

        // The pass is refused as an invalid recipe; no second body is built for it.
        expect(bodies).toHaveLength(2);
        expect(bodies[1]?.native_messages).toEqual(changed);
        expect(output.messages).toEqual(changed);
        expect(transform.getState(sessionId).consecutiveFailures).toBe(1);

        const recovered = { messages: [...changed] as unknown[] };
        await transform.run(sessionId, recovered);
        expect(bodies).toHaveLength(3);
        expect(bodies[2]?.native_messages).toEqual(changed);
        expect(transform.getState(sessionId).consecutiveFailures).toBe(0);
    });

    it("rejects a recipe that keeps from a previous output the client did not apply", () => {
        const admission = new TransformCaptureAdmission().admit("invalid-recipe");
        if (!("lease" in admission)) throw new Error("admission failed");
        const input = {
            revision: "base",
            values: [{ info: { id: "m0" } }],
            lengths: [17],
        };
        expect(() =>
            __rustModeTransformTest.applyTransformRecipe(
                {
                    base_revision: "base",
                    output_revision: "out",
                    previous_output_revision: "stale",
                    operations: [{ op: "keep", source: "previous", start: 0, count: 1 }],
                },
                input,
                undefined,
                (slots) => admission.lease.reserve(slots * 8),
            ),
        ).toThrow("missing_previous_base");
        expect(() =>
            __rustModeTransformTest.applyTransformRecipe(
                { base_revision: "other", output_revision: "out", operations: [] },
                input,
                undefined,
                (slots) => admission.lease.reserve(slots * 8),
            ),
        ).toThrow("wrong_base_revision");
        expect(() =>
            __rustModeTransformTest.applyTransformRecipe(
                { base_revision: "base", output_revision: "out" },
                input,
                undefined,
                (slots) => admission.lease.reserve(slots * 8),
            ),
        ).toThrow("rust transform recipe rejected: malformed");
        admission.lease.release();
    });

    it("keeps one retained-output record per session under the session and byte limits", () => {
        const record = (charge: number, appliedCharge?: number) => ({
            rawCount: 1,
            rawHistory: { count: 0, digest: "", symbols: [], bytes: 0 },
            wireBytes: [0],
            inputLengths: [0],
            ...(appliedCharge === undefined
                ? {}
                : {
                      applied: {
                          revision: "r",
                          values: [],
                          lengths: [],
                          capture: { members: [], snapshots: [], rootSnapshot: { fields: [] } },
                          charge: appliedCharge,
                      },
                  }),
            charge,
        });
        const outputs = new __rustModeTransformTest.RetainedOutputs(3, 100);
        expect(__rustModeTransformTest.RETAINED_OUTPUT_SESSION_CAPACITY).toBe(64);
        expect(__rustModeTransformTest.RETAINED_OUTPUT_BUDGET_BYTES).toBe(64 * 1024 * 1024);
        expect(outputs.retain("a", record(60, 40))).toBe(true);
        expect(outputs.retain("b", record(30))).toBe(true);
        expect(outputs.usedBytes).toBe(90);
        // Re-retaining a session replaces its record and charge instead of adding a second one.
        const a = record(50, 30);
        expect(outputs.retain("a", a)).toBe(true);
        expect(outputs.peek("a")).toBe(a);
        expect(outputs.usedBytes).toBe(80);
        // Dropping the applied output keeps the basis and gives back only the applied share.
        outputs.dropApplied("a", a);
        expect(outputs.peek("a")).toBe(a);
        expect(a.applied).toBeUndefined();
        expect(outputs.usedBytes).toBe(50);
        // The byte limit evicts the oldest record first; `b` is older than the refreshed `a`.
        expect(outputs.retain("c", record(60))).toBe(true);
        expect(outputs.peek("b")).toBeUndefined();
        expect(outputs.usedBytes).toBe(80);
        // The session limit evicts the oldest record even when bytes fit.
        expect(outputs.retain("d", record(1))).toBe(true);
        expect(outputs.retain("e", record(1))).toBe(true);
        expect(outputs.peek("a")).toBeUndefined();
        expect(outputs.usedBytes).toBe(62);
        expect(outputs.retain("f", record(101))).toBe(false);
        expect(outputs.peek("f")).toBeUndefined();
        // A record over the whole budget is retained without its applied output when its basis fits.
        const g = record(120, 90);
        expect(outputs.retain("g", g)).toBe(true);
        expect(outputs.peek("g")).toBe(g);
        expect(g.applied).toBeUndefined();
        expect(g.charge).toBe(30);
        expect(outputs.usedBytes).toBe(32);
        expect(outputs.retain("h", record(150, 40))).toBe(false);
        outputs.release("g");
        expect(outputs.usedBytes).toBe(2);
    });

    it("moves a record read with get to the back of the eviction order and leaves peek reads in place", () => {
        const record = (charge: number) => ({
            rawCount: 1,
            rawHistory: { count: 0, digest: "", symbols: [], bytes: 0 },
            wireBytes: [0],
            inputLengths: [0],
            charge,
        });
        const outputs = new __rustModeTransformTest.RetainedOutputs(2, 100);
        const a = record(10);
        expect(outputs.retain("a", a)).toBe(true);
        expect(outputs.retain("b", record(10))).toBe(true);
        expect(outputs.get("a")).toBe(a);
        expect(outputs.get("missing")).toBeUndefined();
        expect(outputs.retain("c", record(10))).toBe(true);
        expect(outputs.peek("a")).toBe(a);
        expect(outputs.peek("b")).toBeUndefined();
        expect(outputs.usedBytes).toBe(20);
        // `peek` does not change the order, so `a` is still the oldest record.
        expect(outputs.peek("a")).toBe(a);
        expect(outputs.retain("d", record(10))).toBe(true);
        expect(outputs.peek("a")).toBeUndefined();
        expect(outputs.usedBytes).toBe(20);
    });
});

describe("whole-array sends after host mutation", () => {
    it("sends an in-place mutation of an older message with the whole array", async () => {
        const sessionId = `rust-prefix-guard-${Date.now()}`;
        const rows = rawRows(4);
        installRawRows(sessionId, rows);
        const { client, bodies } = recordingClient((request) =>
            recipeResponse(request, structuredClone(request.native_messages as unknown[])),
        );
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const buildMessages = (count: number, mutatePrefix = false): MessageLike[] =>
            rowMessages(sessionId, rows.slice(0, count), (row) =>
                mutatePrefix && row.id === "m-1" ? "MESSAGE m-1" : `message ${row.id}`,
            );

        const first = buildMessages(3);
        await transform.run(sessionId, { messages: [...first] });
        const appended = buildMessages(4);
        await transform.run(sessionId, { messages: [...appended] });
        expect(bodies).toHaveLength(2);
        expect(bodies[1]?.native_messages).toEqual(appended);

        const mutated = buildMessages(4, true);
        expect(JSON.stringify(mutated[0])).not.toEqual(JSON.stringify(appended[0]));
        const mutatedOutput = { messages: [...mutated] as unknown[] };
        await transform.run(sessionId, mutatedOutput);
        expect(bodies).toHaveLength(3);
        expect(bodies[2]?.native_messages).toEqual(mutated);
        expect(JSON.stringify(bodies[2]?.native_messages)).toContain("MESSAGE m-1");
        expect(mutatedOutput.messages).toEqual(mutated);

        const stableOutput = { messages: [...mutated] as unknown[] };
        await transform.run(sessionId, stableOutput);
        expect(bodies).toHaveLength(4);
        expect(bodies[3]?.native_messages).toEqual(mutated);
        expect(stableOutput.messages).toEqual(mutatedOutput.messages);
    });

    it("resends a compaction summary that was the last message and was mutated while a message was appended", async () => {
        const sessionId = `rust-invisible-terminal-append-${Date.now()}`;
        const rows = rawRows(2);
        installRawRows(sessionId, rows);
        const { client, bodies } = recordingClient((request) => recipeResponse(request, []));
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const buildMessages = (count: number, summaryText: string): MessageLike[] =>
            rows.slice(0, count).map((row) =>
                row.id === "m-2"
                    ? {
                          info: {
                              id: row.id,
                              role: "assistant",
                              sessionID: sessionId,
                              summary: true,
                              finish: "stop",
                          },
                          parts: [{ type: "text", text: summaryText }],
                      }
                    : {
                          info: { id: row.id, role: "user", sessionID: sessionId },
                          parts: [{ type: "text", text: `message ${row.id}` }],
                      },
            );

        const first = buildMessages(2, "summary v1");
        await transform.run(sessionId, { messages: [...first] });
        // The compaction summary rides in the native window; the daemon's derivation keeps it as the second message.
        expect(bodies[0]?.native_messages).toEqual(first);

        rows.push({
            id: "m-3",
            timeCreated: 3,
            contributesOrdinal: true,
            hasValidInfo: true,
        });
        const appended = buildMessages(3, "summary v2");
        await transform.run(sessionId, { messages: [...appended] });
        expect(bodies).toHaveLength(2);
        expect(bodies[1]?.native_messages).toEqual(appended);
        expect(JSON.stringify(bodies[1]?.native_messages)).toContain("summary v2");
    });

    it("recovers after a queued user message is mutated in place and the module rejects twice", async () => {
        const sessionId = `rust-tail-mutation-recovery-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const initial = makeMessages(sessionId);
        const mutated = rowMessages(
            sessionId,
            rawRows(1),
            () => "<system-reminder>queued user message was wrapped in place</system-reminder>",
        );
        const recovered = rowMessages(sessionId, rawRows(1), () => "module recovered");
        const { client, bodies } = recordingClient((request, index) => {
            if (index === 1 || index === 2) throw new Error("CK message block identity drift");
            return recipeResponse(request, recovered);
        });
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });

        await transform.run(sessionId, { messages: initial as unknown[] });
        for (let retry = 0; retry < 2; retry += 1) {
            const output = { messages: mutated as unknown[] };
            await transform.run(sessionId, output);
            expect(output.messages).toBe(mutated);
        }
        expect(transform.getState(sessionId).consecutiveFailures).toBe(2);

        const recoveredOutput = { messages: mutated as unknown[] };
        await transform.run(sessionId, recoveredOutput);
        expect(bodies).toHaveLength(4);
        expect(recoveredOutput.messages).toEqual(recovered);
        expect(transform.getState(sessionId).consecutiveFailures).toBe(0);
    });

    it("reads mid-turn state through the hook across warm reads and same-path replacement", async () => {
        const sessionId = "session-db-hook";
        installAvailabilityDb(sessionId, {});
        const dataHome = process.env.XDG_DATA_HOME!;
        const dbPath = join(dataHome, "opencode", "opencode.db");
        const writer = new Database(dbPath);
        writer.exec(
            "CREATE TABLE part (id TEXT PRIMARY KEY, message_id TEXT, session_id TEXT, data TEXT)",
        );
        writer.prepare("INSERT INTO message VALUES (?, ?, ?, ?, ?)").run(
            "assistant",
            sessionId,
            100,
            100,
            JSON.stringify({
                role: "assistant",
                finish: "stop",
                time: { completed: 100 },
            }),
        );
        writer
            .prepare("INSERT INTO message VALUES (?, ?, ?, ?, ?)")
            .run("new-user", sessionId, 200, 200, '{"role":"user"}');
        writer
            .prepare("INSERT INTO part VALUES (?, ?, ?, ?)")
            .run("part", "new-user", sessionId, '{"type":"text","text":"prompt","ignored":true}');
        installRawRows(sessionId, rawRows(1));
        const { client, bodies } = recordingClient((request) =>
            recipeResponse(request, makeMessages(sessionId)),
        );
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        try {
            for (let pass = 0; pass < 3; pass++) {
                const messages = makeMessages(sessionId);
                await transform.run(sessionId, { messages: [...messages] });
                if (pass === 1)
                    writer.exec(`UPDATE part SET data = '{"type":"text","text":"prompt"}'`);
            }
        } finally {
            writer.close();
        }
        expect(bodies.map((body) => body.mid_turn)).toEqual([false, false, true]);

        installAvailabilityDb(sessionId);
        const replacementPath = join(process.env.XDG_DATA_HOME!, "opencode", "opencode.db");
        const replacement = new Database(replacementPath);
        replacement.exec(
            "CREATE TABLE part (id TEXT PRIMARY KEY, message_id TEXT, session_id TEXT, data TEXT)",
        );
        replacement.close();
        renameSync(replacementPath, dbPath);
        process.env.XDG_DATA_HOME = dataHome;
        const messages = makeMessages(sessionId);
        await transform.run(sessionId, { messages: [...messages] });
        expect(bodies).toHaveLength(4);
        expect(bodies[3].mid_turn).toBe(false);
    });
});

describe("bounded transform ownership", () => {
    it.each([
        "x",
        "\u001f",
    ])("budgets escaped wire text before any transform dispatch for %j", async (character) => {
        const sessionId = `rust-escaped-wire-${character.charCodeAt(0)}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const messages = makeMessages(sessionId);
        messages[0]!.parts = [{ type: "text", text: character.repeat(100_000) }];
        const deps = makeDeps();
        const directoryRead = spyOn(deps.client.session, "get");
        const admission = new TransformCaptureAdmission({
            maxPasses: 1,
            maxBytes: 1_200_000,
        });
        const { client, bodies } = recordingClient((page) =>
            page.transform_page_complete === false ? { staged: true } : recipeResponse(page, []),
        );
        const transform = createRustModeTransform(deps, {
            moduleClient: client,
            captureAdmission: admission,
        });
        const output = { messages: messages as unknown[] };
        try {
            await transform.run(sessionId, output);
            // The directory names the discovery route, so it is read before the window is captured.
            expect(directoryRead.mock.calls.length > 0).toBe(true);
            expect(bodies.length > 0).toBe(character === "x");
            expect(transform.getState(sessionId).initialized).toBe(character === "x");
            if (character !== "x") expect(output.messages).toEqual(messages);
            expect(admission.chargedBytes).toBe(0);
        } finally {
            directoryRead.mockRestore();
        }
    });

    // Three blocks a message, so the 267th reaches the window cap of 800 where Eidnara folds.
    it.each([
        ["to their end", true, 1_000],
        ["to the window cap", false, 267],
    ] as const)("admits a pass over 1,000 realistic messages %s under the default budget with room for a second session", async (_end, compactionOff, count) => {
        const sessionId = `rust-admission-thousand-${count}`;
        const rows = rawRows(1000);
        installRawRows(sessionId, rows);
        // Two parts per message, about 2 KiB of JSON each, approximates a long OpenCode session.
        const messages: MessageLike[] = rows.map((row, index) => ({
            info: {
                id: row.id,
                role: index % 2 === 0 ? "user" : "assistant",
                sessionID: sessionId,
                time: { created: index, completed: index + 1 },
                providerID: "anthropic",
                modelID: "claude-sonnet",
            },
            parts: [
                { id: `${row.id}-text`, type: "text", text: "x".repeat(1_800) },
                {
                    id: `${row.id}-tool`,
                    type: "tool",
                    tool: "bash",
                    callID: `call-${index}`,
                    state: {
                        status: "completed",
                        input: { command: "ls" },
                        output: "ok",
                        title: "ls",
                    },
                },
            ],
        }));
        const jsonBytes = Buffer.byteLength(JSON.stringify(messages));
        expect(jsonBytes).toBeGreaterThan(2 * 1024 * 1024);
        const admission = new TransformCaptureAdmission();
        let peakCharge = 0;
        const { client, bodies } = recordingClient((body) => {
            peakCharge = Math.max(peakCharge, admission.chargedBytes);
            return recipeResponse(body, body.native_messages as unknown[]);
        });
        const transform = createRustModeTransform(
            { ...makeDeps(), compactionOff, reduceOff: compactionOff },
            { moduleClient: client, captureAdmission: admission },
        );
        const output = { messages: [...messages] as unknown[] };
        expect((await transform.run(sessionId, output))?.kind).toBe("applied");
        expect(bodies).toHaveLength(1);
        const sent = bodies[0]?.native_messages as unknown[];
        expect(sent).toHaveLength(count);
        // What stands behind the window goes out behind the answer to it, once.
        expect(output.messages).toEqual(messages);
        expect(transform.getState(sessionId).failureCount).toBe(0);
        // The held charge is a bounded multiple of the JSON size, and two such sessions fit the 64 MiB owner.
        expect(peakCharge).toBeGreaterThan(Buffer.byteLength(JSON.stringify(sent)));
        expect(peakCharge).toBeLessThan(admission.remainingBytes / 2);
        expect(admission.chargedBytes).toBe(0);
    });

    for (const fault of ["mutation", "accessor"] as const) {
        it.each([
            "reconnect",
            "attempt-mismatch",
        ])(`stops a series restart after %s when ${fault} lands first`, async (restart) => {
            const sessionId = `rust-${restart}-${fault}`;
            installAvailabilityDb(sessionId, {});
            installRawRows(sessionId, rawRows(1));
            const messages = makeMessages(sessionId);
            messages[0]!.parts = [{ type: "text", text: "x".repeat(600_000) }];
            const member = messages[0];
            let getterCalls = 0;
            const getter = () => {
                getterCalls += 1;
                return "changed";
            };
            const reachedPage1 = Promise.withResolvers<void>();
            const reconnect = Promise.withResolvers<unknown>();
            let reconnectReported = false;
            const { client, bodies, calls } = recordingClient((page) => {
                if (page.transform_page_index === 1 && !reconnectReported) {
                    reconnectReported = true;
                    reachedPage1.resolve();
                    return reconnect.promise;
                }
                if (page.transform_page_complete === true) {
                    return {
                        ...recipeResponse(page, [{ role: "assistant", parts: [] }]),
                        note_deliveries: [{ transform_pass_id: "restarted" }],
                    };
                }
                return {
                    staged: true,
                    note_deliveries: [{ transform_pass_id: "page-zero" }],
                };
            });
            const transform = createRustModeTransform(makeDeps(), {
                moduleClient: client,
                unpagedTransformMaxBytes: MODULE_PAGE_MAX_BYTES,
            });
            const output = { messages: messages as unknown[] };
            const pass = transform.run(sessionId, output);
            await Promise.race([reachedPage1.promise, pass]);
            // Enabling state: page zero was accepted and page one is pending.
            expect(bodies.filter((body) => body.transform_page_index === 0)).toHaveLength(1);
            expect(bodies.at(-1)?.transform_page_index).toBe(1);
            if (fault === "mutation") (member.parts[0] as { text: string }).text = "changed";
            else if (fault === "accessor")
                Object.defineProperty(member.parts[0], "text", {
                    get: getter,
                    enumerable: true,
                    configurable: true,
                });
            reconnect.resolve(
                restart === "reconnect"
                    ? {
                          transport_status: "connection_generation_changed",
                          previous_generation: 3,
                          current_generation: 4,
                      }
                    : { code: "authority_transform_page_attempt_mismatch" },
            );
            await pass;
            expect(getterCalls).toBe(0);
            expect(bodies.filter((body) => body.transform_page_index === 0)).toHaveLength(1);
            expect(output.messages).toBe(messages);
            expect(output.messages[0]).toBe(member);
            expect(calls.some((call) => call.method === "transform.ack")).toBe(false);
            // Every delivery either series reported is NACKed for this attempt.
            expect(
                calls
                    .filter((call) => call.method === "transform.nack")
                    .map((call) => (call.body as { transform_pass_id: string }).transform_pass_id)
                    .sort(),
            ).toEqual(["page-zero"]);
            expect(transform.getState(sessionId).failureCount).toBe(0);
            expect(defaultTransformCaptureAdmission.chargedBytes).toBe(0);
        });
    }

    for (const offset of [0, 1] as const) {
        it(`${offset === 0 ? "publishes at the exact candidate charge" : "declines one byte short of the candidate charge"} and leaves the host array intact`, async () => {
            const sessionId = `rust-candidate-charge-${offset}`;
            installRawRows(sessionId, rawRows(1));
            const messages = makeMessages(sessionId);
            const member = messages[0];
            const candidateLength = 12;
            const started = Promise.withResolvers<void>();
            const response = Promise.withResolvers<unknown>();
            const { client, bodies, calls } = recordingClient(() => {
                started.resolve();
                return response.promise;
            });
            const admission = new TransformCaptureAdmission({
                maxPasses: 2,
                maxBytes: 4 * 1024 * 1024,
            });
            const transform = createRustModeTransform(makeDeps(), {
                moduleClient: client,
                captureAdmission: admission,
            });
            const output = { messages: [...messages] as unknown[] };
            const array = output.messages;
            const logSpy = spyOn(logger.sessionLog, "warn");
            try {
                const pass = transform.run(sessionId, output);
                await Promise.race([started.promise, pass]);
                expect(calls).toHaveLength(1);
                const blocker = admission.admit(`${sessionId}-blocker`);
                if (!("lease" in blocker)) throw new Error("blocker not admitted");
                expect(
                    blocker.lease.reserve(admission.remainingBytes - candidateLength * 24 + offset),
                ).toBe(true);
                response.resolve(
                    recipeForLast(
                        bodies,
                        Array.from({ length: candidateLength }, (_, index) => ({
                            info: {
                                id: `out-${index}`,
                                role: "assistant",
                                sessionID: sessionId,
                            },
                            parts: [],
                        })),
                        { note_deliveries: [{ transform_pass_id: "candidate" }] },
                    ),
                );
                await pass;
                blocker.lease.release();
                expect(output.messages).toBe(array);
                if (offset === 0) {
                    expect(output.messages).toHaveLength(candidateLength);
                    expect(calls.at(-1)?.method).toBe("transform.ack");
                } else {
                    expect(output.messages).toHaveLength(1);
                    expect(output.messages[0]).toBe(member);
                    expect(calls.at(-1)?.method).toBe("transform.nack");
                    expect(sessionLogs(logSpy, sessionId)).toContain(
                        `rust session ${sessionId} pass declined: capture_bytes (transform capture byte budget exceeded: recipe output array)`,
                    );
                    expect(transform.getState(sessionId).boundary).toBeUndefined();
                }
                expect(calls.at(-1)?.body).toMatchObject({
                    transform_pass_id: "candidate",
                });
                expect(transform.getState(sessionId).failureCount).toBe(0);
                expect(admission.chargedBytes).toBe(0);
            } finally {
                logSpy.mockRestore();
            }
        });
    }

    for (const cancellation of ["supersede", "clear"] as const) {
        it(`propagates ${cancellation} to the transport signal and waits for rejection before release`, async () => {
            const sessionId = `rust-signal-${cancellation}`;
            installRawRows(sessionId, rawRows(1));
            const started = Promise.withResolvers<AbortSignal>();
            const admission = new TransformCaptureAdmission();
            const client: RustModeModuleClient = {
                call: ({ method, signal }) => {
                    if (method === "transform.boundary") return Promise.resolve({ anchors: [] });
                    if (!signal) throw new Error("missing capture signal");
                    started.resolve(signal);
                    return new Promise((_resolve, reject) => {
                        signal.addEventListener("abort", () => reject(signal.reason), {
                            once: true,
                        });
                    });
                },
            };
            const transform = createRustModeTransform(makeDeps(), {
                moduleClient: client,
                captureAdmission: admission,
            });
            const messages = makeMessages(sessionId);
            const output = { messages: [...messages] as unknown[] };
            const array = output.messages;
            const pass = transform.run(sessionId, output);
            const signal = await Promise.race([
                started.promise,
                pass.then(() => {
                    throw new Error("request never observed signal");
                }),
            ]);
            expect(signal.aborted).toBe(false);
            expect(admission.chargedBytes).toBeGreaterThan(0);
            let superseding: Promise<void> | undefined;
            if (cancellation === "clear") transform.clearSession(sessionId);
            else superseding = transform.run(sessionId, output);
            expect(signal.aborted).toBe(true);
            expect(admission.activePasses).toBe(1);
            expect(admission.chargedBytes).toBeGreaterThan(0);
            await superseding;
            await pass;
            expect(admission.activePasses).toBe(0);
            expect(admission.chargedBytes).toBe(0);
            expect(output.messages).toBe(array);
            expect(output.messages[0]).toBe(messages[0]);
            expect(transform.getState(sessionId).failureCount).toBe(0);
        });
    }

    it("reuses the input lengths of the verified prefix without measuring it again", async () => {
        const sessionId = "rust-verified-input-lengths";
        const rows = rawRows(4);
        installRawRows(sessionId, rows);
        const messages = rowMessages(sessionId, rows);
        const { client, bodies } = recordingClient((request) => {
            return {
                ...recipeResponse(request, []),
                operations: [
                    {
                        op: "keep",
                        source: "input",
                        start: 0,
                        count: (request.native_messages as unknown[]).length,
                    },
                ],
            };
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        await transform.run(sessionId, { messages: messages.slice(0, 3) });
        expect(bodies).toHaveLength(1);
        expect(transform.getState(sessionId).initialized).toBe(true);

        const lengthSpy = spyOn(editRecipe, "canonicalJsonLength");
        try {
            const output = { messages: [...messages] };
            await transform.run(sessionId, output);
            expect(bodies).toHaveLength(2);
            expect(bodies[1].native_messages).toEqual(messages);
            expect(transform.getState(sessionId).failureCount).toBe(0);
            expect(output.messages).toHaveLength(messages.length);
            for (const [index, message] of messages.entries()) {
                expect(output.messages[index]).toBe(message);
            }
            const measuredMessages = lengthSpy.mock.calls
                .map(([value]) => value)
                .filter((value) => messages.some((message) => message === value));
            expect(measuredMessages).toHaveLength(2);
            expect(measuredMessages).toEqual(messages.slice(2));
        } finally {
            lengthSpy.mockRestore();
        }
    });

    const trap = (): never => {
        throw new Error("user code ran during a transform guard");
    };

    for (const sharedArray of [true, false]) {
        for (const change of ["member", "append", "rebind", "metadata"] as const) {
            it(`preserves a host ${change} during transport with ${sharedArray ? "shared" : "distinct"} source`, async () => {
                const sessionId = `rust-host-${change}-${sharedArray}`;
                installRawRows(sessionId, rawRows(1));
                const started = Promise.withResolvers<void>();
                const response = Promise.withResolvers<unknown>();
                const { client, bodies, calls } = recordingClient(() => {
                    started.resolve();
                    return response.promise;
                });
                const transform = createRustModeTransform(makeDeps(), {
                    moduleClient: client,
                });
                const messages = makeMessages(sessionId);
                const original = messages[0];
                const output = { messages: sharedArray ? messages : [...messages] };
                const originalArray = output.messages;
                const pass = transform.run(sessionId, output);
                await Promise.race([started.promise, pass]);
                expect(calls).toHaveLength(1);
                const current = rowMessages(sessionId, rawRows(1), () => "host edit")[0];
                if (change === "member") output.messages[0] = current;
                else if (change === "append") output.messages.push(current);
                else if (change === "rebind") output.messages = [current];
                else Object.assign(output.messages, { bookkeeping: "host edit" });
                const currentArray = output.messages;
                response.resolve(
                    recipeForLast(bodies, [], {
                        note_deliveries: [{ transform_pass_id: "unapplied" }],
                    }),
                );
                await pass;
                expect(output.messages).toBe(currentArray);
                if (change === "metadata") {
                    // A root property outside the window is not captured state: the pass publishes around it.
                    expect(output.messages).toHaveLength(0);
                    expect(output.messages).toHaveProperty("bookkeeping", "host edit");
                    expect(calls.map((call) => call.method)).toEqual([
                        "transform",
                        "transform.ack",
                    ]);
                    return;
                }
                expect(output.messages).toHaveLength(change === "append" ? 2 : 1);
                expect(output.messages.at(-1)).toBe(current);
                if (change === "append") expect(output.messages[0]).toBe(original);
                if (change === "rebind") expect(originalArray[0]).toBe(original);
                if (!sharedArray) expect(messages[0]).toBe(original);
                expect(calls.map((call) => call.method)).toEqual(["transform", "transform.nack"]);
                expect(transform.getState(sessionId).boundary).toBeUndefined();
                expect(transform.getState(sessionId).failureCount).toBe(0);
            });
        }
    }

    for (const window of ["source-await", "pre-apply"] as const) {
        for (const unsupported of ["accessor", "toJSON", "proxy"] as const) {
            it(`rejects nested ${unsupported} installed at ${window} without invoking it`, async () => {
                const sessionId = `rust-nested-${window}-${unsupported}`;
                installRawRows(sessionId, rawRows(1));
                const deps = makeDeps();
                const started = Promise.withResolvers<void>();
                const directory = Promise.withResolvers<{
                    data: { directory: string };
                }>();
                let directoryReached = false;
                if (window === "source-await") {
                    deps.sessionMetadataReadStateBySession = new Map();
                    deps.client = {
                        session: {
                            get: () => {
                                directoryReached = true;
                                started.resolve();
                                return directory.promise;
                            },
                        },
                    } as never;
                }
                const messages = makeMessages(sessionId);
                const output = { messages };
                const member = messages[0];
                const hook = mock(trap);
                // The hook replaces the existing `text` field, so the recheck walks into it rather than stopping at an added key.
                const install = () => {
                    const part = member.parts[0] as Record<string, unknown>;
                    if (unsupported === "proxy") {
                        part.text = new Proxy(
                            {},
                            {
                                get: hook,
                                ownKeys: hook,
                                getPrototypeOf: hook,
                                getOwnPropertyDescriptor: hook,
                            },
                        );
                    } else if (unsupported === "toJSON") {
                        Object.defineProperty(part, "toJSON", {
                            value: hook,
                            enumerable: true,
                        });
                    } else {
                        Object.defineProperty(part, "text", {
                            get: hook,
                            enumerable: true,
                        });
                    }
                };
                const methods: string[] = [];
                let transportProcessedBeforeInstall = false;
                const logSpy = spyOn(logger.sessionLog, "debug");
                const client: RustModeModuleClient = {
                    call: ({ method, body }) => {
                        if (method === "transform.boundary")
                            return Promise.resolve({ anchors: [] });
                        methods.push(method);
                        if (method !== "transform") return Promise.resolve({ ok: true });
                        if (window === "pre-apply")
                            queueMicrotask(() =>
                                queueMicrotask(() => {
                                    transportProcessedBeforeInstall = sessionLogs(
                                        logSpy,
                                        sessionId,
                                    ).some((line) => line.includes("stage=rust.transport"));
                                    install();
                                }),
                            );
                        return Promise.resolve(
                            recipeResponse(body as Record<string, unknown>, [], {
                                note_deliveries: [{ transform_pass_id: "nested-unapplied" }],
                            }),
                        );
                    },
                };
                const transform = createRustModeTransform(deps, {
                    moduleClient: client,
                });
                try {
                    const pass = transform.run(sessionId, output);
                    if (window === "source-await") {
                        await Promise.race([started.promise, pass]);
                        expect(directoryReached).toBe(true);
                        expect(methods).toHaveLength(0);
                        install();
                        directory.resolve({ data: { directory: "/tmp/project" } });
                    }
                    await pass;
                    expect(hook).not.toHaveBeenCalled();
                    expect(output.messages).toBe(messages);
                    expect(output.messages).toHaveLength(1);
                    expect(output.messages[0]).toBe(member);
                    expect(methods).toEqual(
                        window === "source-await" ? [] : ["transform", "transform.nack"],
                    );
                    if (window === "pre-apply") expect(transportProcessedBeforeInstall).toBe(true);
                    expect(transform.getState(sessionId).boundary).toBeUndefined();
                    expect(transform.getState(sessionId).failureCount).toBe(0);
                } finally {
                    directory.resolve({ data: { directory: "/tmp/project" } });
                    logSpy.mockRestore();
                }
            });
        }
    }

    it("declines before publication and NACKs known deliveries when the source changes between pages", async () => {
        const sessionId = "rust-page-mutation";
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(1));
        const messages = rowMessages(sessionId, rawRows(1), () => "x".repeat(600_000));
        const member = messages[0];
        const hook = mock(trap);
        const delivered: string[] = [];
        const { client, calls, bodies } = recordingClient((page) => {
            // Page bodies are frozen text, so the series completes; the accessor must stay unread until the recheck refuses publication.
            if (page.transform_page_index === 1)
                Object.defineProperty(member, "parts", { get: hook, enumerable: true });
            if (page.transform_page_complete !== true) return { staged: true };
            delivered.push("paged");
            return {
                ...recipeResponse(page, [{ role: "assistant", parts: [] }]),
                note_deliveries: [{ transform_pass_id: "paged" }],
            };
        });
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
            unpagedTransformMaxBytes: MODULE_PAGE_MAX_BYTES,
        });
        const output = { messages: messages as unknown[] };
        await transform.run(sessionId, output);
        expect(bodies.length).toBeGreaterThan(1);
        expect(bodies.at(-1)?.transform_page_complete).toBe(true);
        expect(hook).not.toHaveBeenCalled();
        expect(output.messages).toBe(messages);
        expect(output.messages).toHaveLength(1);
        expect(output.messages[0]).toBe(member);
        expect(calls.some((call) => call.method === "transform.ack")).toBe(false);
        // Every delivery the daemon reported is NACKed.
        expect(
            calls
                .filter((call) => call.method === "transform.nack")
                .map((call) => (call.body as { transform_pass_id: string }).transform_pass_id),
        ).toEqual(delivered);
        expect(transform.getState(sessionId).boundary).toBeUndefined();
        expect(transform.getState(sessionId).failureCount).toBe(0);
    });

    it("declines an unsupported source before any dispatch and leaves the host array intact", async () => {
        const sessionId = `rust-unsupported-source-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const { client, calls } = recordingClient((request) => recipeResponse(request, []));
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const hooked = makeMessages(sessionId);
        const getter = mock(trap);
        Object.defineProperty(hooked[0], "parts", {
            get: getter,
            enumerable: true,
        });
        const output = { messages: [...hooked] as unknown[] };
        const array = output.messages;
        await transform.run(sessionId, output);
        expect(getter).not.toHaveBeenCalled();
        expect(calls).toHaveLength(0);
        expect(output.messages).toBe(array);
        expect(output.messages[0]).toBe(hooked[0]);
        expect(transform.getState(sessionId).failureCount).toBe(0);
        expect(transform.getState(sessionId).consecutiveFailures).toBe(0);
    });

    it("declines a proxied or non-replaceable host container without dispatch", async () => {
        const sessionId = `rust-host-container-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const { client, calls } = recordingClient((request) => recipeResponse(request, []));
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const messages = makeMessages(sessionId);
        const frozen = Object.freeze([...messages]) as unknown[];
        await transform.run(sessionId, { messages: frozen });
        const proxied = new Proxy([...messages] as unknown[], {});
        await transform.run(sessionId, { messages: proxied });
        expect(calls).toHaveLength(0);
        expect(transform.getState(sessionId).failureCount).toBe(0);
    });

    it("permits no further dispatch or publication when an accessor is installed during preflight", async () => {
        const sessionId = `rust-hook-during-await-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const started = Promise.withResolvers<void>();
        const directory = Promise.withResolvers<{ data: { directory: string } }>();
        const deps = makeDeps();
        deps.client = {
            session: {
                get: () => {
                    started.resolve();
                    return directory.promise;
                },
            },
        } as never;
        deps.sessionMetadataReadStateBySession = new Map();
        const { client, calls } = recordingClient((request) => recipeResponse(request, []));
        const transform = createRustModeTransform(deps, { moduleClient: client });
        const messages = makeMessages(sessionId);
        const output = { messages: [...messages] as unknown[] };
        const array = output.messages;
        const getter = mock(trap);
        const pass = transform.run(sessionId, output);
        await Promise.race([
            started.promise,
            pass.then(() => {
                throw new Error("preflight not reached");
            }),
        ]);
        Object.defineProperty(messages[0], "info", {
            get: getter,
            enumerable: true,
        });
        directory.resolve({ data: { directory: "/tmp/project" } });
        await pass;
        expect(getter).not.toHaveBeenCalled();
        expect(calls).toHaveLength(0);
        expect(output.messages).toBe(array);
        expect(output.messages[0]).toBe(messages[0]);
        expect(transform.getState(sessionId).failureCount).toBe(0);
    });

    it("rejects publication when a message is edited in place while the transform response is pending", async () => {
        const sessionId = `rust-mutation-in-transport-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const started = Promise.withResolvers<void>();
        const response = Promise.withResolvers<unknown>();
        const { client, bodies, calls } = recordingClient(() => {
            started.resolve();
            return response.promise;
        });
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const messages = makeMessages(sessionId);
        const output = { messages: [...messages] as unknown[] };
        const array = output.messages;
        const member = messages[0];
        const pass = transform.run(sessionId, output);
        await Promise.race([
            started.promise,
            pass.then(() => {
                throw new Error("transport not reached");
            }),
        ]);
        expect(calls).toHaveLength(1);
        (messages[0].parts[0] as { text: string }).text = "edited during transport";
        response.resolve(
            recipeForLast(bodies, [{ info: { id: "stale" }, parts: [] }], {
                note_deliveries: [{ transform_pass_id: "pass-stale" }],
            }),
        );
        await pass;
        expect(output.messages).toBe(array);
        expect(output.messages).toHaveLength(1);
        expect(output.messages[0]).toBe(member);
        expect(member.parts[0]).toMatchObject({ text: "edited during transport" });
        expect(calls.map((call) => call.method)).toEqual(["transform", "transform.nack"]);
        expect(transform.getState(sessionId).failureCount).toBe(0);
        expect(transform.getState(sessionId).boundary).toBeUndefined();
    });

    it("stops an in-flight pass when the session is cleared and keeps the host array intact", async () => {
        const sessionId = `rust-clear-mid-flight-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const started = Promise.withResolvers<void>();
        const response = Promise.withResolvers<unknown>();
        const { client, bodies, calls } = recordingClient(() => {
            started.resolve();
            return response.promise;
        });
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const messages = makeMessages(sessionId);
        const output = { messages: [...messages] as unknown[] };
        const array = output.messages;
        const member = messages[0];
        const pass = transform.run(sessionId, output);
        await Promise.race([
            started.promise,
            pass.then(() => {
                throw new Error("transport not reached");
            }),
        ]);
        expect(calls).toHaveLength(1);
        transform.clearSession(sessionId);
        response.resolve(recipeForLast(bodies, [{ info: { id: "stale" }, parts: [] }]));
        await pass;
        expect(output.messages).toBe(array);
        expect(output.messages).toHaveLength(1);
        expect(output.messages[0]).toBe(member);
        expect(calls.map((call) => call.method)).toEqual(["transform"]);
    });

    it("keeps every pass within the global count limit and declines without queueing", async () => {
        const admission = new TransformCaptureAdmission({
            maxPasses: 2,
            maxBytes: 64 * 1024 * 1024,
        });
        const started = Promise.withResolvers<void>();
        const release = Promise.withResolvers<void>();
        const { client, calls } = recordingClient(async (request, index) => {
            if (index === 1) started.resolve();
            await release.promise;
            return recipeResponse(request, request.native_messages);
        });
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
            captureAdmission: admission,
        });
        const sessions = ["a", "b", "c"].map((name) => `rust-count-pressure-${name}-${Date.now()}`);
        for (const sessionId of sessions) installRawRows(sessionId, rawRows(1));
        const outputs = sessions.map((sessionId) => ({
            messages: [...makeMessages(sessionId)] as unknown[],
        }));
        const declinedArray = outputs[2].messages;
        const declinedMember = declinedArray[0];
        const logSpy = spyOn(logger.sessionLog, "warn");
        const passes = sessions.map((sessionId, index) => transform.run(sessionId, outputs[index]));
        try {
            await Promise.race([started.promise, Promise.all(passes)]);
            await passes[2];
            expect(admission.activePasses).toBe(2);
            expect(calls).toHaveLength(2);
            expect(sessionLogs(logSpy, sessions[2])).toContain(
                "rust transform declined before dispatch: pass_count",
            );
            expect(outputs[2].messages).toBe(declinedArray);
            expect(outputs[2].messages[0]).toBe(declinedMember);
            release.resolve();
            await Promise.all(passes);
            expect(admission.activePasses).toBe(0);
            expect(admission.chargedBytes).toBe(0);
            expect(transform.getState(sessions[2]).failureCount).toBe(0);
            await transform.run(sessions[2], outputs[2]);
            expect(calls).toHaveLength(3);
        } finally {
            release.resolve();
            await Promise.all(passes);
            logSpy.mockRestore();
        }
    });

    it("declines on byte pressure alone while the aggregate charge stays within the budget", async () => {
        const large = `rust-byte-pressure-large-${Date.now()}`;
        const small = `rust-byte-pressure-small-${Date.now()}`;
        const rows = rawRows(1);
        installRawRows(large, rows);
        installRawRows(small, rows);
        const largeMessages = rowMessages(large, rows, () => "x".repeat(4_000));
        const smallMessages = rowMessages(small, rows, () => "y".repeat(2_000));
        const largeInspection = inspectReferenceableMessages(largeMessages);
        const smallInspection = inspectReferenceableMessages(smallMessages);
        if (!largeInspection.ok || !smallInspection.ok) throw new Error("invalid budget fixture");
        // Capture walk, wire projection, and one window slot plus one retained length slot per message.
        const heldCharge =
            largeInspection.estimatedBytes +
            largeInspection.messageWireBytes.reduce((sum, bytes) => sum + 3 * bytes, 0) +
            largeMessages.length * 16;
        const maxBytes = heldCharge + smallInspection.estimatedBytes - 1;
        const admission = new TransformCaptureAdmission({
            maxPasses: 64,
            maxBytes,
        });
        const started = Promise.withResolvers<void>();
        const release = Promise.withResolvers<void>();
        const { client, calls } = recordingClient(async (request, index) => {
            if (index === 0) {
                started.resolve();
                await release.promise;
            }
            return recipeResponse(request, request.native_messages);
        });
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
            captureAdmission: admission,
        });
        const largeOutput = { messages: [...largeMessages] as unknown[] };
        const logSpy = spyOn(logger.sessionLog, "debug");
        const first = transform.run(large, largeOutput);
        try {
            await Promise.race([started.promise, first]);
            expect(calls).toHaveLength(1);
            expect(admission.activePasses).toBe(1);
            expect(admission.chargedBytes).toBe(heldCharge);
            expect(admission.chargedBytes).toBeLessThanOrEqual(maxBytes);
            expect(smallInspection.estimatedBytes).toBeGreaterThan(admission.remainingBytes);
            const smallOutput = { messages: [...smallMessages] as unknown[] };
            const array = smallOutput.messages;
            await transform.run(small, smallOutput);
            expect(calls).toHaveLength(1);
            expect(
                sessionLogs(logSpy, small).some((line) => line.includes("declined:capture_bytes")),
            ).toBe(true);
            expect(smallOutput.messages).toBe(array);
            expect(smallOutput.messages[0]).toBe(smallMessages[0]);
            expect(admission.activePasses).toBe(1);
            expect(admission.chargedBytes).toBe(heldCharge);
            expect(transform.getState(small).failureCount).toBe(0);
            release.resolve();
            await first;
            expect(admission.chargedBytes).toBe(0);
            await transform.run(small, smallOutput);
            expect(calls).toHaveLength(2);
            expect(transform.getState(small).initialized).toBe(true);
        } finally {
            release.resolve();
            await first;
            logSpy.mockRestore();
        }
    });

    it("holds the charge through a slow cancellation until the cancelled owner settles", async () => {
        const admission = new TransformCaptureAdmission({
            maxPasses: 4,
            maxBytes: 64 * 1024 * 1024,
        });
        const sessionId = `rust-slow-cancel-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const started = Promise.withResolvers<void>();
        const response = Promise.withResolvers<unknown>();
        const { client, bodies, calls } = recordingClient(() => {
            started.resolve();
            return response.promise;
        });
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
            captureAdmission: admission,
        });
        const messages = makeMessages(sessionId);
        const first = transform.run(sessionId, { messages: [...messages] });
        await Promise.race([started.promise, first]);
        expect(calls).toHaveLength(1);
        const chargedWhileHeld = admission.chargedBytes;
        expect(chargedWhileHeld).toBeGreaterThan(0);
        // The newer call declines and requests cancellation; the charge stays until the owner settles.
        await transform.run(sessionId, { messages: [...messages] });
        expect(admission.activePasses).toBe(1);
        expect(admission.chargedBytes).toBe(chargedWhileHeld);
        response.resolve(recipeForLast(bodies, []));
        await first;
        expect(admission.activePasses).toBe(0);
        expect(admission.chargedBytes).toBe(0);
    });

    it("releases capture admission before the ACK so a paused ACK does not block the next pass", async () => {
        const admission = new TransformCaptureAdmission({
            maxPasses: 1,
            maxBytes: 64 * 1024 * 1024,
        });
        const sessionId = `rust-ack-release-${Date.now()}`;
        installRawRows(sessionId, rawRows(2));
        const ackStarted = Promise.withResolvers<void>();
        const releaseAck = Promise.withResolvers<void>();
        const applied = [{ info: { id: "applied" }, parts: [] }];
        const { client, calls } = recordingClient(
            (request, index) =>
                index === 0
                    ? {
                          ...recipeResponse(request, applied),
                          note_deliveries: [{ transform_pass_id: "pass-first" }],
                      }
                    : recipeResponse(request, request.native_messages as unknown[]),
            async (method) => {
                if (method === "transform.ack") {
                    ackStarted.resolve();
                    await releaseAck.promise;
                    throw new Error("ack transport failed");
                }
                return { ok: true };
            },
        );
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
            captureAdmission: admission,
        });
        const firstInput = rowMessages(sessionId, rawRows(1));
        const firstOutput = { messages: [...firstInput] as unknown[] };
        const firstArray = firstOutput.messages;
        const first = transform.run(sessionId, firstOutput);
        await Promise.race([ackStarted.promise, first]);
        // Publication happened and the slot is free while the ACK is still pending.
        expect(firstOutput.messages).toBe(firstArray);
        expect(firstOutput.messages[0]).toBe(applied[0]);
        expect(admission.activePasses).toBe(0);
        expect(admission.chargedBytes).toBe(0);
        expect(admission.remainingBytes).toBe(64 * 1024 * 1024);
        expect(transform.getState(sessionId).initialized).toBe(true);
        expect(transform.getState(sessionId).boundary).toBeNull();
        expect(calls.map((call) => call.method)).toEqual(["transform", "transform.ack"]);
        expect(calls[1]?.body).toMatchObject({ transform_pass_id: "pass-first" });
        const secondInput = rowMessages(sessionId, rawRows(2));
        const secondOutput = { messages: [...secondInput] as unknown[] };
        await transform.run(sessionId, secondOutput);
        expect(calls.filter((call) => call.method === "transform")).toHaveLength(2);
        const getter = mock(trap);
        Object.defineProperty(firstInput[0], "parts", {
            get: getter,
            enumerable: true,
        });
        releaseAck.resolve();
        await first;
        // ACK failure never rolls back the published output.
        expect(firstOutput.messages[0]).toBe(applied[0]);
        expect(firstOutput.messages).toBe(firstArray);
        expect(getter).not.toHaveBeenCalled();
        expect(transform.getState(sessionId).failureCount).toBe(0);
    });

    it("releases rejected capture state before a paused NACK and keeps delivery IDs separate", async () => {
        const admission = new TransformCaptureAdmission({
            maxPasses: 1,
            maxBytes: 64 * 1024 * 1024,
        });
        const sessionId = "rust-nack-release";
        installRawRows(sessionId, rawRows(1));
        const started = Promise.withResolvers<void>();
        const response = Promise.withResolvers<unknown>();
        const nackStarted = Promise.withResolvers<void>();
        const releaseNack = Promise.withResolvers<void>();
        const { client, bodies, calls } = recordingClient(
            (request, index) => {
                if (index === 0) {
                    started.resolve();
                    return response.promise;
                }
                return {
                    ...recipeResponse(request, request.native_messages as unknown[]),
                    note_deliveries: [{ transform_pass_id: "accepted" }],
                };
            },
            async (method) => {
                if (method === "transform.nack") {
                    nackStarted.resolve();
                    await releaseNack.promise;
                }
                return { ok: true };
            },
        );
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
            captureAdmission: admission,
        });
        const messages = makeMessages(sessionId);
        const output = { messages: [...messages] };
        const array = output.messages;
        const member = messages[0];
        const first = transform.run(sessionId, output);
        try {
            await Promise.race([started.promise, first]);
            expect(calls).toHaveLength(1);
            (member.parts[0] as { text: string }).text = "host edit";
            response.resolve(
                recipeForLast(bodies, [], {
                    note_deliveries: [{ transform_pass_id: "discarded" }],
                }),
            );
            await Promise.race([nackStarted.promise, first]);
            expect(calls.map((call) => call.method)).toEqual(["transform", "transform.nack"]);
            expect(admission.activePasses).toBe(0);
            expect(admission.chargedBytes).toBe(0);
            expect(admission.remainingBytes).toBe(64 * 1024 * 1024);
            expect(transform.getState(sessionId).boundary).toBeUndefined();
            expect(transform.getState(sessionId).initialized).toBe(false);
            const next = makeMessages(sessionId);
            await transform.run(sessionId, { messages: [...next] });
            expect(calls.filter((call) => call.method === "transform")).toHaveLength(2);
            expect(
                calls
                    .filter((call) => call.method !== "transform")
                    .map((call) => [
                        call.method,
                        (call.body as { transform_pass_id: string }).transform_pass_id,
                    ]),
            ).toEqual([
                ["transform.nack", "discarded"],
                ["transform.ack", "accepted"],
            ]);
            const getter = mock(trap);
            Object.defineProperty(member, "parts", { get: getter, enumerable: true });
            releaseNack.resolve();
            await first;
            expect(getter).not.toHaveBeenCalled();
            expect(output.messages).toBe(array);
            expect(output.messages).toHaveLength(1);
            expect(output.messages[0]).toBe(member);
            expect(transform.getState(sessionId).failureCount).toBe(0);
        } finally {
            response.resolve(recipeForLast(bodies, []));
            releaseNack.resolve();
            await first;
        }
    });

    it("shares default admission across factories and cancels the earlier session owner", async () => {
        const sessionId = "rust-cross-factory-owner";
        installRawRows(sessionId, rawRows(1));
        const started = Promise.withResolvers<void>();
        const response = Promise.withResolvers<unknown>();
        const { client, bodies, calls } = recordingClient(() => {
            started.resolve();
            return response.promise;
        });
        const other = recordingClient((request) =>
            recipeResponse(request, request.native_messages),
        );
        const firstFactory = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const secondFactory = createRustModeTransform(makeDeps(), {
            moduleClient: other.client,
        });
        const input = makeMessages(sessionId);
        const firstOutput = { messages: [...input] };
        const firstArray = firstOutput.messages;
        const logSpy = spyOn(logger.sessionLog, "debug");
        const first = firstFactory.run(sessionId, firstOutput);
        try {
            await Promise.race([started.promise, first]);
            expect(calls).toHaveLength(1);
            const heldBytes = defaultTransformCaptureAdmission.chargedBytes;
            expect(heldBytes).toBeGreaterThan(0);
            const secondInput = makeMessages(sessionId);
            const secondOutput = { messages: secondInput };
            await secondFactory.run(sessionId, secondOutput);
            expect(sessionLogs(logSpy, sessionId)).toContain(
                "rust transform declined before dispatch: session_busy",
            );
            expect(other.calls).toHaveLength(0);
            expect(secondOutput.messages).toBe(secondInput);
            expect(secondOutput.messages[0]).toBe(secondInput[0]);
            expect(defaultTransformCaptureAdmission.activePasses).toBe(1);
            expect(defaultTransformCaptureAdmission.chargedBytes).toBe(heldBytes);
            response.resolve(
                recipeForLast(bodies, [], {
                    note_deliveries: [{ transform_pass_id: "old-factory" }],
                }),
            );
            await first;
            expect(calls.map((call) => call.method)).toEqual(["transform", "transform.nack"]);
            expect(firstOutput.messages).toBe(firstArray);
            expect(firstOutput.messages[0]).toBe(input[0]);
            expect(firstFactory.getState(sessionId).boundary).toBeUndefined();
            expect(defaultTransformCaptureAdmission.activePasses).toBe(0);
            expect(defaultTransformCaptureAdmission.chargedBytes).toBe(0);
            await secondFactory.run(sessionId, secondOutput);
            expect(other.calls).toHaveLength(1);
            expect(secondFactory.getState(sessionId).initialized).toBe(true);
        } finally {
            response.resolve(recipeForLast(bodies, []));
            await first;
            logSpy.mockRestore();
        }
    });

    it("preserves the payload identity of kept and returned messages on publication", async () => {
        const sessionId = `rust-payload-identity-${Date.now()}`;
        installRawRows(sessionId, rawRows(2));
        const returned = [
            { info: { id: "kept" }, parts: [] },
            { info: { id: "new" }, parts: [] },
        ];
        const { client } = recordingClient((request, index) =>
            index === 0
                ? recipeResponse(request, [returned[0]])
                : {
                      base_revision: request.base_revision,
                      output_revision: "out-identity",
                      previous_output_revision: request.previous_output_revision,
                      operations: [
                          { op: "keep", source: "previous", start: 0, count: 1 },
                          { op: "insert", values: [returned[1]] },
                      ],
                  },
        );
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const firstInput = rowMessages(sessionId, rawRows(1));
        await transform.run(sessionId, { messages: [...firstInput] });
        const secondInput = rowMessages(sessionId, rawRows(2));
        const secondOutput = { messages: [...secondInput] as unknown[] };
        const array = secondOutput.messages;
        await transform.run(sessionId, secondOutput);
        expect(secondOutput.messages).toBe(array);
        expect(secondOutput.messages[0]).toBe(returned[0]);
        expect(secondOutput.messages[1]).toBe(returned[1]);
        // The second response names no boundary, so the next pass rediscovers it.
        expect(transform.getState(sessionId).boundary).toBeUndefined();
    });

    it("keeps checking a previous-output value after passes that keep it", async () => {
        const sessionId = `rust-kept-previous-edit-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const served = { info: { id: "served" }, parts: [{ type: "text", text: "served" }] };
        const { client, bodies } = recordingClient((request, index) =>
            index === 0
                ? recipeResponse(request, [served])
                : {
                      boundary: null,
                      base_revision: request.base_revision,
                      output_revision: `out-kept-${index}`,
                      previous_output_revision: request.previous_output_revision,
                      operations: [{ op: "keep", source: "previous", start: 0, count: 1 }],
                  },
        );
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        for (let pass = 0; pass < 3; pass += 1) {
            const output = { messages: [...rowMessages(sessionId, rawRows(1))] as unknown[] };
            await transform.run(sessionId, output);
            expect(output.messages).toEqual([served]);
            expect(output.messages[0]).toBe(served);
        }
        // Each later pass kept the value from the output the pass before it applied.
        expect(bodies[1]?.previous_output_revision).toBeDefined();
        expect(bodies[2]?.previous_output_revision).toBe("out-kept-1");
        served.parts[0].text = "edited in place";
        await transform.run(sessionId, { messages: [...rowMessages(sessionId, rawRows(1))] });
        expect(bodies[3]?.previous_output_revision).toBeUndefined();
    });

    it("leaves exactly a shorter candidate in the original array object", async () => {
        const sessionId = `rust-shrink-success-${Date.now()}`;
        const rows = rawRows(5);
        installRawRows(sessionId, rows);
        const candidate = [{ info: { id: "fold" }, parts: [] }];
        const { client } = recordingClient((request) => recipeResponse(request, candidate));
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const output = { messages: [...rowMessages(sessionId, rows)] as unknown[] };
        const array = output.messages;
        await transform.run(sessionId, output);
        expect(output.messages).toBe(array);
        expect(array).toHaveLength(1);
        expect(array[0]).toBe(candidate[0]);
        expect(Object.keys(array)).toEqual(["0"]);
    });

    it("restores the captured references and promotes nothing when a planted slot stops the shrink", async () => {
        const sessionId = `rust-shrink-planted-${Date.now()}`;
        const rows = rawRows(6);
        installRawRows(sessionId, rows);
        const candidate = [{ info: { id: "fold" }, parts: [] }];
        const { client, bodies, calls } = recordingClient((request) =>
            recipeResponse(request, candidate, {
                note_deliveries: [{ transform_pass_id: "planted" }],
            }),
        );
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const members = rowMessages(sessionId, rows);
        const output = { messages: [...members] as unknown[] };
        const array = output.messages;
        // Another plugin fixed slot k in place; the output is shorter than k, so the shrink meets it.
        const k = 3;
        Object.defineProperty(array, k, { value: members[k], configurable: false });
        expect(candidate.length).toBeLessThanOrEqual(k);
        const warnSpy = spyOn(logger.sessionLog, "warn");
        let warnings: string[];
        try {
            await transform.run(sessionId, output);
            warnings = sessionLogs(warnSpy, sessionId);
        } finally {
            warnSpy.mockRestore();
        }
        expect(bodies).toHaveLength(1);
        // The original prefix through k followed by the captured references, and no candidate slot.
        expect(output.messages).toBe(array);
        expect(array).toHaveLength(members.length);
        for (const [index, member] of members.entries()) expect(array[index]).toBe(member);
        expect(array).not.toContain(candidate[0]);
        // Exactly one failed-publication line, carrying the TypeError and the length before restoration.
        expect(warnings).toEqual([
            expect.stringMatching(
                new RegExp(
                    `^rust session ${sessionId} pass declined: publication_failed \\(shrink to 1 stopped at length ${k + 1} \\(TypeError: .*\\); restored 2 captured window references\\)$`,
                ),
            ),
        ]);
        // Nothing was promoted: no boundary, no retained output, and the delivery is refused.
        const state = transform.getState(sessionId);
        expect(state.boundary).toBeUndefined();
        expect(state.initialized).toBe(false);
        expect(state.failureCount).toBe(0);
        expect(calls.map((call) => call.method)).toEqual(["transform", "transform.nack"]);
        await transform.run(sessionId, { messages: [...rowMessages(sessionId, rows)] });
        expect(bodies[1]?.previous_output_revision).toBeUndefined();
    });

    it("does not resend after an outcome-unknown transport failure and recovers on the next attempt", async () => {
        const sessionId = `rust-unknown-send-${Date.now()}`;
        installRawRows(sessionId, rawRows(1));
        const { client, calls } = recordingClient((request, index) => {
            if (index === 0) throw new Error("connection reset after write");
            return recipeResponse(request, request.native_messages);
        });
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
        });
        const messages = makeMessages(sessionId);
        const output = { messages: [...messages] as unknown[] };
        const array = output.messages;
        await transform.run(sessionId, output);
        expect(calls).toHaveLength(1);
        expect(output.messages).toBe(array);
        expect(output.messages[0]).toBe(messages[0]);
        expect(transform.getState(sessionId).failureCount).toBe(1);
        await transform.run(sessionId, output);
        expect(calls).toHaveLength(2);
        expect(transform.getState(sessionId).consecutiveFailures).toBe(0);
    });
});

describe("a text that another plugin puts into the first prompt", () => {
    const SKILLS = "Look for a skill ahead of each task.";
    const countIn = (value: unknown): number => JSON.stringify(value).split(SKILLS).length - 1;
    const m0 = (sessionId: string): MessageLike => ({
        info: { id: "eidnara_m0", role: "user", sessionID: sessionId },
        parts: [{ type: "text", text: "folded history", synthetic: true }],
    });
    type Row = MessageLike & { parts: { id: string; type: string; text: string }[] };

    /** The array of one request: OpenCode's `count` messages, and in the first one a copy of its part as Superpowers makes it. */
    function given(sessionId: string, count: number, isBehind = false): Row[] {
        const messages = rowMessages(sessionId, rawRows(count)) as Row[];
        for (const { info, parts } of messages)
            for (const part of parts) part.id = `part-of-${info.id}`;
        const parts = messages[0]?.parts ?? [];
        const copy = { ...(parts[0] as Row["parts"][number]), type: "text", text: SKILLS };
        if (isBehind) parts.push(copy);
        else parts.unshift(copy);
        return messages;
    }

    /** OpenCode's database with the first prompt as the user wrote it. */
    function storeFirstPrompt(sessionId: string): void {
        installAvailabilityDb(sessionId);
        const stored = new Database(
            join(process.env.XDG_DATA_HOME ?? "", "opencode", "opencode.db"),
        );
        stored.exec(
            "CREATE TABLE IF NOT EXISTS part (id TEXT PRIMARY KEY, message_id TEXT, session_id TEXT, time_created INTEGER, time_updated INTEGER, data TEXT)",
        );
        stored
            .prepare("INSERT OR REPLACE INTO message VALUES ('m-1', ?, 1, 1, ?)")
            .run(sessionId, JSON.stringify({ role: "user" }));
        stored
            .prepare("INSERT INTO part VALUES ('part-of-m-1', 'm-1', ?, 1, 1, ?)")
            .run(sessionId, JSON.stringify({ type: "text", text: "message m-1" }));
        stored.close();
    }

    /** A session whose second pass puts a summary in the place of its first three messages. */
    function folding(
        sessionId: string,
        failsAt = Number.POSITIVE_INFINITY,
        during: (index: number, sent: Row[]) => void = () => {},
    ) {
        let latest: Row[] = [];
        const boundary = { mid: "m-3", sequence: 1 };
        const keep = (source: string, start: number, count: number) => ({
            op: "keep",
            source,
            start,
            count,
        });
        const { client, bodies } = recordingClient((request, index) => {
            during(index, latest);
            const { length } = request.native_messages as unknown[];
            const answer = recipeResponse(request, []);
            if (index === 0) return { ...answer, operations: [keep("input", 0, length)] };
            if (index === 1)
                return {
                    ...answer,
                    boundary,
                    operations: [
                        { op: "insert", values: [m0(sessionId)] },
                        keep("input", 3, length - 3),
                    ],
                };
            if (index >= failsAt) throw new Error("request deadline expired after a possible send");
            const { previous_output_revision } = request;
            // The front of the last output is taken as it was: nothing that goes out has changed it.
            return {
                ...answer,
                boundary,
                previous_output_revision,
                operations: [keep("previous", 0, 1), keep("input", 1, length - 1)],
            };
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const send = async (count: number) => {
            const messages = given(sessionId, count);
            latest = messages;
            const output = { messages: [...messages] as unknown[] };
            const outcome = await transform.run(sessionId, output);
            return { messages, sent: output.messages as Row[], outcome };
        };
        return { transform, bodies, send };
    }

    it("reaches the model once in each request, and neither the daemon nor what it keeps", async () => {
        const sessionId = `rust-added-text-${Date.now()}`;
        installRawRows(sessionId, rawRows(8));
        storeFirstPrompt(sessionId);
        const { bodies, send } = folding(sessionId, 3);

        const whole = await send(4);
        expect(whole.sent).toEqual(whole.messages);
        expect(whole.sent[0]).toBe(whole.messages[0] as Row);

        for (const count of [5, 6, 7]) {
            const { messages, sent, outcome } = await send(count);
            const [copy] = messages[0]?.parts ?? [];
            // The daemon gives no usable answer to the last one, so the output before it goes out again.
            expect(outcome?.kind).toBe(count === 7 ? "declined" : "applied");
            const front = m0(sessionId);
            const parts = [copy, ...front.parts];
            expect(sent).toEqual([
                { ...front, info: { ...front.info, id: sent[0]?.info.id }, parts },
                ...messages.slice(3),
            ] as never);
            expect(countIn(sent)).toBe(1);
            // The bytes and the place that OpenCode sends without Eidnara: the first part of the first message.
            expect(sent[0]?.parts[0]).toBe(copy as Row["parts"][number]);
        }
        expect(bodies).toHaveLength(4);
        expect(bodies.map((body) => countIn(body))).toEqual([0, 0, 0, 0]);
        expect(typeof bodies[2]?.previous_output_revision).toBe("string");
    });

    it("goes out under an id of what the message shows with it", async () => {
        const sessionId = `rust-added-text-id-${Date.now()}`;
        installRawRows(sessionId, rawRows(8));
        storeFirstPrompt(sessionId);
        const front = m0(sessionId);
        const since = { ...front, info: { ...front.info, id: "eidnara_m1" } };
        const { client } = recordingClient((request, index) => {
            if (index === 3) throw new Error("request deadline expired after a possible send");
            return recipeResponse(request, [front, since]);
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        // The last pass fails, and what went out before it is served with the text of its own request.
        for (const text of ["A", "B", "B", "A"]) {
            const messages = given(sessionId, 4);
            // An object that stands in two places is written out in both.
            const mark = { a: 1 };
            const added = Object.assign(messages[0]?.parts[0] ?? {}, { text, marks: [mark, mark] });
            const output = { messages: [...messages] as unknown[] };
            await transform.run(sessionId, output);
            const parts = [added, { synthetic: true, text: "folded history", type: "text" }];
            const sorted = parts.map((part) => Object.fromEntries(Object.entries(part).sort()));
            const digest = createHash("sha256").update(JSON.stringify(["user", sorted]));
            const id = `eidnara_${digest.digest("hex").slice(0, 24)}`;
            expect(output.messages).toEqual([{ info: { ...front.info, id }, parts }, since]);
        }
    });

    it("is known by the last read of OpenCode's database where the next one fails, until the session is cleared", async () => {
        const sessionId = `rust-added-text-kept-${Date.now()}`;
        installRawRows(sessionId, rawRows(8));
        storeFirstPrompt(sessionId);
        const { transform, bodies, send } = folding(sessionId);
        await send(4);
        await send(5);
        const dataHome = process.env.XDG_DATA_HOME;
        for (const [count, home] of [
            [6, join(tmpdir(), "no-opencode-here")],
            [7, dataHome],
        ] as const) {
            process.env.XDG_DATA_HOME = home;
            const { messages, sent, outcome } = await send(count);
            const [copy] = messages[0]?.parts ?? [];
            expect([count, outcome?.kind, sent[0]?.parts[0]]).toEqual([count, "applied", copy]);
            expect([count, sent.length, countIn(sent)]).toEqual([count, count - 2, 1]);
        }
        expect(bodies.map((body) => countIn(body))).toEqual([0, 0, 0, 0]);

        transform.clearSession(sessionId);
        process.env.XDG_DATA_HOME = join(tmpdir(), "no-opencode-here");
        await send(4);
        expect(countIn(bodies[4])).toBe(1);
    });

    it("is judged as large as it is by then where it grows while an answer is out, also ahead of the window", async () => {
        const sessionId = `rust-added-text-grows-${Date.now()}`;
        installRawRows(sessionId, rawRows(8));
        storeFirstPrompt(sessionId);
        const more = " And ahead of each review.";
        const { send } = folding(sessionId, undefined, (index, [first]) => {
            const [copy] = first?.parts ?? [];
            if (index !== 1 && copy) copy.text += more;
        });
        for (const [count, kind] of [
            [4, "declined"],
            [5, "applied"],
            [6, "declined"],
        ] as const) {
            const { messages, sent, outcome } = await send(count);
            expect([count, outcome?.kind]).toEqual([count, kind]);
            if (kind === "applied") continue;
            expect(sent).toEqual(messages);
            expect(sent[0]?.parts[0]?.text).toBe(SKILLS + more);
        }
    });

    it("keeps the digest of a part that stands in the prompt where another one cannot be told", async () => {
        const sessionId = `rust-added-text-two-${Date.now()}`;
        installRawRows(sessionId, rawRows(3));
        storeFirstPrompt(sessionId);
        const date = { type: "text", text: "and its date" };
        const stored = new Database(
            join(process.env.XDG_DATA_HOME ?? "", "opencode", "opencode.db"),
        );
        stored
            .prepare("INSERT INTO part VALUES ('part-date', 'm-1', ?, 2, 2, ?)")
            .run(sessionId, JSON.stringify(date));
        stored.close();
        const { client, bodies } = recordingClient((request) => ({
            ...recipeResponse(request, []),
            operations: [{ op: "keep", source: "input", start: 0, count: 3 }],
        }));
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const send = async (text: string) => {
            const messages = given(sessionId, 3);
            const [copy, prompt] = messages[0]?.parts ?? [];
            const parts = [
                copy,
                { ...copy, id: "part-date" },
                { ...prompt, text },
                { ...prompt, ...date, id: "part-date" },
            ];
            await transform.run(sessionId, {
                messages: [{ ...messages[0], parts }, ...messages.slice(1)],
            });
            return countIn(bodies.at(-1));
        };
        expect(await send("message m-1")).toBe(0);
        expect(await send("edited, and not stored yet")).toBe(2);
        process.env.XDG_DATA_HOME = join(tmpdir(), "no-opencode-here");
        expect(await send("message m-1")).toBe(0);
    });

    it("keeps no digest of a part that has left the prompt", async () => {
        const sessionId = `rust-added-text-left-${Date.now()}`;
        installRawRows(sessionId, rawRows(3));
        storeFirstPrompt(sessionId);
        const { client, bodies } = recordingClient((request) => ({
            ...recipeResponse(request, []),
            operations: [{ op: "keep", source: "input", start: 0, count: 3 }],
        }));
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const send = async (partId: string) => {
            const messages = given(sessionId, 3);
            for (const part of messages[0]?.parts ?? []) part.id = partId;
            await transform.run(sessionId, { messages });
            return countIn(bodies.at(-1));
        };
        expect(await send("part-of-m-1")).toBe(0);
        const stored = new Database(
            join(process.env.XDG_DATA_HOME ?? "", "opencode", "opencode.db"),
        );
        stored.exec("UPDATE part SET id = 'part-anew'");
        stored.close();
        expect(await send("part-anew")).toBe(0);
        process.env.XDG_DATA_HOME = join(tmpdir(), "no-opencode-here");
        expect(await send("part-anew")).toBe(0);
        expect(await send("part-of-m-1")).toBe(1);
    });

    it.each([
        ["an answer", true],
        ["an answer", false],
        ["the output before it", true],
        ["the output before it", false],
    ])("counts for the limit of the model beside %s (with the text: %p)", async (served, isAdded) => {
        const sessionId = `rust-added-text-limit-${Date.now()}`;
        installRawRows(sessionId, rawRows(4));
        storeFirstPrompt(sessionId);
        const model = { providerID: "eidnara-test", modelID: "gated-window" };
        const given4 = given(sessionId, 4);
        const clean = given4.map(({ info, parts }) => ({
            info: { ...info, model },
            parts: parts.filter(({ text }) => text !== SKILLS),
        }));
        const messages = isAdded
            ? given4.map((message, index) => ({ ...clean[index], parts: message.parts }))
            : clean;
        const front = m0(sessionId);
        const charge = chargeInvocation(
            [front, ...clean].map((message) => editRecipe.canonicalJsonLength(message)),
            { headroomPermille: 250, profile: "opencode-heuristic" },
        );
        let limit = served === "an answer" ? charge.chargedTokens : 1_000_000;
        const limitSpy = spyOn(eventResolvers, "resolveTrustedContextLimit").mockImplementation(
            () => limit,
        );
        const { client } = recordingClient((request, index) => {
            if (index > 0) throw new Error("request deadline expired after a possible send");
            const { length } = request.native_messages as unknown[];
            return {
                ...recipeResponse(request, []),
                operations: [
                    { op: "insert", values: [front] },
                    { op: "keep", source: "input", start: 0, count: length },
                ],
            };
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const send = async (count: number) => {
            const output = { messages: messages.slice(0, count) as unknown[] };
            await transform.run(sessionId, output);
            return output.messages as Row[];
        };
        try {
            if (served !== "an answer") {
                expect(await send(3)).toHaveLength(4);
                limit = charge.chargedTokens;
            }
            // The four messages and the front fit to the token, and with the text they do not.
            const sent = await send(4);
            expect(sent).toHaveLength(isAdded ? 4 : 5);
            expect(countIn(sent)).toBe(isAdded ? 1 : 0);
            if (isAdded) expect(sent).toEqual(messages as never);
        } finally {
            limitSpy.mockRestore();
        }
    });

    it("stays in its message where the pass gives nothing", async () => {
        const sessionId = `rust-added-text-declined-${Date.now()}`;
        installRawRows(sessionId, rawRows(3));
        storeFirstPrompt(sessionId);
        const { client } = recordingClient(() => {
            throw new Error("the daemon is away");
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const messages = given(sessionId, 3);
        const output = { messages: [...messages] as unknown[] };
        expect((await transform.run(sessionId, output))?.kind).toBe("declined");
        expect(output.messages).toEqual(messages);
        expect(output.messages[0]).toBe(messages[0] as Row);
    });

    it("is left in the prompt for the daemon as well where OpenCode's database does not tell whose it is", async () => {
        const sessionId = `rust-added-text-untold-${Date.now()}`;
        installRawRows(sessionId, rawRows(3));
        process.env.XDG_DATA_HOME = join(tmpdir(), "no-opencode-here");
        const { client, bodies } = recordingClient((request) => ({
            ...recipeResponse(request, []),
            operations: [{ op: "keep", source: "input", start: 0, count: 3 }],
        }));
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const messages = given(sessionId, 3);
        const output = { messages: [...messages] as unknown[] };
        await transform.run(sessionId, output);
        expect(countIn(bodies[0])).toBe(1);
        expect(output.messages).toEqual(messages);
    });

    it.each([
        ["a part of the prompt is replaced", "source_changed"],
        ["a part is put behind the prompt", "source_changed"],
        ["the message is replaced", "source_changed"],
        ["the array takes no write", "host_container"],
    ])("leaves OpenCode's array as the host has it by then where %s while the answer is pending", async (what, reason) => {
        const sessionId = `rust-added-text-pending-${Date.now()}`;
        installRawRows(sessionId, rawRows(3));
        storeFirstPrompt(sessionId);
        const messages = given(sessionId, 3);
        const [first] = messages as [Row, ...Row[]];
        const prompt = first.parts[1] as Row["parts"][number];
        const output = { messages: [...messages] as unknown[] };
        const array = output.messages;
        const { client, bodies } = recordingClient((request) => {
            // The pass has changed nothing yet: this is the object that OpenCode gave, with the text in it.
            expect(array[0]).toBe(first);
            expect(countIn(array)).toBe(1);
            const live = array[0] as Row;
            const edited = { ...prompt, text: "edited while the pass waits" };
            if (what === "a part of the prompt is replaced") live.parts[1] = edited;
            else if (what === "a part is put behind the prompt") live.parts.push(edited);
            else if (what === "the message is replaced") array[0] = { ...live, parts: [edited] };
            else Object.freeze(array);
            return recipeResponse(request, [m0(sessionId)]);
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const debugSpy = spyOn(logger.sessionLog, "debug");
        try {
            await transform.run(sessionId, output);
            expect(sessionLogs(debugSpy, sessionId).join("\n")).toContain(`declined: ${reason}`);
        } finally {
            debugSpy.mockRestore();
        }
        expect(bodies).toHaveLength(1);
        expect(output.messages).toBe(array);
        expect(array.slice(1)).toEqual(messages.slice(1));
        const [copy] = given(sessionId, 1)[0]?.parts ?? [];
        const edited = { ...prompt, text: "edited while the pass waits" };
        expect((array[0] as Row).parts).toEqual(
            {
                "a part of the prompt is replaced": [copy, edited],
                "a part is put behind the prompt": [copy, prompt, edited],
                "the message is replaced": [edited],
            }[what] ?? ([copy, prompt] as never),
        );
    });

    it("holds up no later prompt where the first one or OpenCode's database cannot be read", async () => {
        const sessionId = `rust-added-text-unread-${Date.now()}`;
        installRawRows(sessionId, rawRows(3));
        // A database without the table of the parts: each look into that fails.
        installAvailabilityDb(sessionId);
        const { client, bodies } = recordingClient((request) => ({
            ...recipeResponse(request, []),
            operations: [{ op: "keep", source: "input", start: 0, count: 3 }],
        }));
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const send = async (messages: Row[]) => {
            const output = { messages: [...messages] as unknown[] };
            const outcome = await transform.run(sessionId, output);
            for (const [index, message] of messages.entries())
                expect(output.messages[index]).toBe(message);
            return outcome?.kind;
        };
        let ran = 0;
        const computed = given(sessionId, 3);
        Object.defineProperty(computed[0]?.parts[0] ?? {}, "id", {
            enumerable: true,
            configurable: true,
            get: () => {
                ran += 1;
                return "part-of-m-1";
            },
        });
        expect(await send(computed)).toBe("declined");
        expect({ ran, asked: bodies.length }).toEqual({ ran: 0, asked: 0 });
        expect(await send(given(sessionId, 3))).toBe("applied");
        expect(await send(given(sessionId, 3))).toBe("applied");
        expect(bodies.map((body) => countIn(body))).toEqual([1, 1]);
    });

    it("is told from the user's own by what OpenCode has stored, wherever it stands", async () => {
        const sessionId = `rust-added-text-stored-${Date.now()}`;
        installRawRows(sessionId, rawRows(3));
        storeFirstPrompt(sessionId);
        const { client, bodies } = recordingClient((request) =>
            recipeResponse(request, [m0(sessionId)]),
        );
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const output = { messages: given(sessionId, 3, true) as unknown[] };
        await transform.run(sessionId, output);
        expect(countIn(bodies[0])).toBe(0);
        expect(JSON.stringify(bodies[0])).toContain("message m-1");
        expect(countIn(output.messages)).toBe(1);
        expect(JSON.stringify(output.messages)).not.toContain("message m-1");
    });
});

describe("fail-open after an applied pass", () => {
    const folded = (sessionId: string): MessageLike => ({
        info: { id: "fold-1", role: "user", sessionID: sessionId },
        parts: [{ type: "text", text: "folded history" }],
    });

    /** The first transform call applies a fold of the whole input; every later call fails. */
    function failAfterFirst(sessionId: string) {
        return recordingClient((request, index) => {
            if (index > 0) throw new Error("request deadline expired after a possible send");
            return recipeResponse(request, [folded(sessionId)]);
        });
    }

    function toolMessage(sessionId: string, id: string, completed: boolean): MessageLike {
        return {
            info: { id, role: "assistant", sessionID: sessionId },
            parts: [
                {
                    type: "tool",
                    callID: `call-${id}`,
                    tool: "read",
                    state: completed
                        ? { status: "completed", input: { path: "a" }, output: "contents" }
                        : { status: "running", input: { path: "a" } },
                },
            ],
        };
    }

    it("serves the last applied output plus the messages appended since", async () => {
        const sessionId = `rust-fail-open-append-${Date.now()}`;
        const rows = rawRows(6);
        installRawRows(sessionId, rows);
        const { client, bodies } = failAfterFirst(sessionId);
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const debugSpy = spyOn(logger.sessionLog, "debug");
        try {
            await transform.run(sessionId, { messages: rowMessages(sessionId, rows.slice(0, 3)) });

            const grown = rowMessages(sessionId, rows.slice(0, 5));
            const output = { messages: [...grown] as unknown[] };
            await transform.run(sessionId, output);
            expect(bodies).toHaveLength(2);
            expect(output.messages).toEqual([folded(sessionId), grown[3], grown[4]]);
            expect(output.messages[1]).toBe(grown[3]);
            expect(transform.getState(sessionId).failureCount).toBe(1);

            // A second consecutive failure still reuses the same applied output.
            const again = rowMessages(sessionId, rows.slice(0, 6));
            const againOutput = { messages: [...again] as unknown[] };
            await transform.run(sessionId, againOutput);
            expect(againOutput.messages).toEqual([folded(sessionId), ...again.slice(3)]);

            const passLines = sessionLogs(debugSpy, sessionId).filter((line) =>
                line.startsWith("rust pass:"),
            );
            expect(passLines[1]).toContain("served_from=last_applied in=5 out=3");
            expect(passLines[2]).toContain("served_from=last_applied in=6 out=4");
        } finally {
            debugSpy.mockRestore();
        }
    });

    for (const [status, reason] of [
        ["session_busy", "daemon_session_busy"],
        ["status_added_later", "daemon_status_unrecognized"],
    ]) {
        it(`serves the last applied output plus the appended messages on a ${status} decline`, async () => {
            const sessionId = `rust-fail-open-${status}-${Date.now()}`;
            const rows = rawRows(5);
            installRawRows(sessionId, rows);
            const { client, bodies } = recordingClient((request, index) =>
                index === 0 ? recipeResponse(request, [folded(sessionId)]) : { status },
            );
            const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
            const debugSpy = spyOn(logger.sessionLog, "debug");
            try {
                await transform.run(sessionId, {
                    messages: rowMessages(sessionId, rows.slice(0, 3)),
                });

                const grown = rowMessages(sessionId, rows);
                const output = { messages: [...grown] as unknown[] };
                await transform.run(sessionId, output);
                expect(bodies).toHaveLength(2);
                expect(output.messages).toEqual([folded(sessionId), grown[3], grown[4]]);
                expect(output.messages[1]).toBe(grown[3]);
                expect(transform.getState(sessionId).failureCount).toBe(0);
                expect(transform.getState(sessionId).consecutiveFailures).toBe(0);
                const passLines = sessionLogs(debugSpy, sessionId).filter((line) =>
                    line.startsWith("rust pass:"),
                );
                expect(passLines[1]).toContain(
                    `decision=declined:${reason} reason=none served_from=last_applied in=5 out=3`,
                );
            } finally {
                debugSpy.mockRestore();
            }
        });
    }

    it.each([
        ["with their ids", { m0: "eidnara_m0", m1: "eidnara_m1" }],
        ["as a daemon of an earlier build serves its messages, without an id", undefined],
    ])("a_refusal_that_stays_serves_the_last_form_without_the_memory_block, %s", async (_name, ids) => {
        const [SUMMARY, RULE, LATER] = [
            "Tags ship.",
            "Deploy from main.",
            "The tag shipped.",
        ] as const;
        const HISTORY = `<session-history>\n## 1-2 · A title\n${SUMMARY}\n</session-history>`;
        const MEMORY = `<project-memory>\nmem_1: ${RULE}\n</project-memory>`;
        const MASKED = `<project-memory>\nmem_1: ${RULE}\nmem_2: [masked]`;
        const QUOTED = "It quotes:\n</session-history>\n\n<project-memory>\n";
        const END = "\n</project-memory>";
        const SINCE = `## 3-3 · Another title\n${LATER}`;
        // The daemon escapes no document, so one can hold a placeholder.
        const DOCS = "<project-docs>\nThe key was <REDACTED:secret>.\n</project-docs>";
        const ahead = (text: string | readonly string[], id: string | undefined) => ({
            info: { ...(id ? { id, time: { created: 0 } } : {}), role: "user", sessionID: "ses" },
            parts: [text].flat().map((part) => ({ type: "text", text: part, synthetic: true })),
        });
        const whole = `${HISTORY}\n\n${MEMORY}`;
        const GOLDEN = serveGolden.m0.parts[0]?.text ?? "";
        for (const [m0, code, later, served] of [
            [`${GOLDEN}\n\n${MEMORY}`, "native_payload_invalid", "failed", [GOLDEN, SINCE]],
            [whole, "native_payload_invalid", "failed", [HISTORY, SINCE]],
            // The daemon runs, and its memory store does not open.
            [whole, "storage_unavailable", "failed", [HISTORY, SINCE]],
            // What stands ahead of the history stays.
            [
                `${DOCS}\n\n${whole}`,
                "native_payload_invalid",
                "failed",
                [`${DOCS}\n\n${HISTORY}`, SINCE],
            ],
            [whole, "starting", "starting", [whole, SINCE]],
            [whole, "startup_timeout", "absent", [whole, SINCE]],
            [whole, "connections_full", "full", [whole, SINCE]],
            [HISTORY, "native_payload_invalid", "failed", [HISTORY, SINCE]],
            ["<REDACTED:secret>", "native_payload_invalid", "failed", ["<REDACTED:secret>", SINCE]],
            // A subagent's message holds the memory alone, and goes as a whole.
            [MEMORY, "native_payload_invalid", "failed", [SINCE]],
            // The daemon gives each such message one part.
            [[HISTORY, `\n\n${MEMORY}`], "native_payload_invalid", "failed", undefined],
            // A mask has taken a tag along: the closing one, the opening one, and that behind a quotation of it.
            [`${HISTORY}\n\n${MASKED}`, "native_payload_invalid", "failed", undefined],
            [
                "<session-history>\n[masked]\n</project-memory>",
                "incompatible_daemon",
                "failed",
                undefined,
            ],
            [
                "It quotes:\n\n<project-memory>\n\n<session-history>\n[masked]\n</project-memory>",
                "incompatible_daemon",
                "failed",
                undefined,
            ],
            [
                `${QUOTED}\n<session-history>\n[masked]${END}`,
                "incompatible_daemon",
                "failed",
                undefined,
            ],
            [`${QUOTED}mem_9: A${END}\n[masked]${END}`, "incompatible_daemon", "failed", undefined],
        ] as const) {
            const [front, since] = [ahead(m0, ids?.m0), ahead(SINCE, ids?.m1)];
            // The cut text goes out under the id that the daemon would give it, which is a digest of the role and the parts.
            const shown = `["user",[{"synthetic":true,"text":${JSON.stringify(served?.[0])},"type":"text"}]]`;
            const digest = createHash("sha256").update(shown).digest("hex").slice(0, 24);
            const id = ids && (served?.[0] === m0 ? ids.m0 : `eidnara_${digest}`);
            if (ids && served?.[0] === GOLDEN) expect(id).toBe(serveGolden.m0.info.id);
            const sessionId = `rust-fail-open-refusal-${code}-${m0.length}-${Date.now()}`;
            const rows = rawRows(6);
            const refusal = Object.assign(new Error(code), { code });
            expect(answersLater(refusal)).toBe(later);
            const paused = Object.assign(new Error("paused"), {
                code: CONNECTION_BACKOFF_CODE,
                behind: refusal,
            });
            let fault: Error | undefined;
            const { client, discoveries } = recordingClient(
                (request, index) => {
                    if (fault) throw fault;
                    if (index === 0)
                        return recipeResponse(request, structuredClone([front, since]));
                    const kept = { op: "keep", source: "previous", start: 0, count: 2 };
                    return {
                        ...recipeResponse(request, []),
                        previous_output_revision: request.previous_output_revision,
                        operations: [kept],
                    };
                },
                undefined,
                () => {
                    if (fault) throw fault;
                    return { anchors: [] };
                },
            );
            const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
            const send = async (count: number) => {
                const own = rowMessages(sessionId, rows.slice(0, count));
                const output = { messages: [...own] as unknown[] };
                await transform.run(sessionId, output);
                return { own, sent: output.messages };
            };
            const warn = spyOn(logger.sessionLog, "warn");
            const others = (["debug", "info", "error"] as const).map((level) =>
                spyOn(logger.sessionLog, level),
            );
            // A call without a level is the module's own member, which has the four levels as its own.
            const levelled = logger.sessionLog;
            const bare = Object.assign(spyOn(logger, "sessionLog"), levelled);
            const logs = [warn, ...others, bare];
            try {
                await send(3);
                // Behind a request that does not fit, the next one looks for a boundary and fails there.
                const tooLarge = new HostCallError("not_sent", "large", "frame_body_too_large");
                for (const [count, looks, error] of [
                    [5, 1, refusal],
                    [6, 2, paused],
                ] as const) {
                    fault = error;
                    for (const log of logs) log.mockClear();
                    const { own, sent } = await send(count);
                    const first = served && served.length > 1 ? [ahead(served[0], id)] : [];
                    const expected = served ? [...first, since, ...own.slice(3)] : own;
                    expect([code, sent]).toEqual([code, expected]);
                    expect(discoveries).toHaveLength(looks);
                    const lines = sessionLogs(warn, sessionId);
                    expect(
                        lines.some((line) => line.includes("without the project's memory")),
                    ).toBe(later === "failed" && served !== undefined);
                    // The lines of the pass name the form and quote none of it. The logger writes an error's words and
                    // every other value as JSON.
                    const written = logs
                        .flatMap((log) => log.mock.calls)
                        .map((call) =>
                            JSON.stringify(call, (_, value) => {
                                if (!(value instanceof Error)) return value;
                                const { message, cause, errors } = value as AggregateError;
                                return { ...value, message, cause, errors };
                            }),
                        );
                    expect(written.some((line) => line.includes("rust pass: "))).toBe(true);
                    expect(
                        written.filter((line) =>
                            [SUMMARY, RULE, LATER, "<session-history>", "<project-"].some((text) =>
                                line.includes(text),
                            ),
                        ),
                    ).toEqual([]);
                    fault = tooLarge;
                    const { own: rest, sent: uncut } = await send(count);
                    expect(uncut).toEqual([front, since, ...rest.slice(3)]);
                }
                fault = undefined;
                expect((await send(6)).sent).toEqual([front, since]);
            } finally {
                for (const log of logs) log.mockRestore();
            }
        }
    });

    // Rejects a last form that keeps a row which the list names, or its block where the list names its project or tells
    // nothing; one that loses a rule that stands, for another row of the block, for a memory of another block or for
    // none, which the page promises to keep; one that loses its summaries; a cut that is written into what the plugin
    // keeps; and a block of before at the return.
    it.each([
        ["has stopped", () => Object.assign(new Error("connect"), { code: "ECONNREFUSED" })],
        ["is silent", () => new HostCallError("outcome_unknown", "late", "request_deadline")],
        [
            "is lost behind the request",
            () => new HostCallError("outcome_unknown", "lost", "write_failed"),
        ],
        ["is starting", () => Object.assign(new Error("starting"), { code: "starting" })],
        [
            "does not start in time",
            () => Object.assign(new Error("startup_timeout"), { code: "startup_timeout" }),
        ],
        [
            "has no connection free",
            () => Object.assign(new Error("connections_full"), { code: "connections_full" }),
        ],
        ["answers that it is busy", () => undefined],
    ])("keeps the block of the last form while the daemon %s, but for a memory of it that was taken back, its project, and a list that tells nothing", async (outage, failure) => {
        const HISTORY = "<session-history>\n## 1-2 · A title\nTags ship.\n</session-history>";
        const SINCE = "## 3-3 · Another title\nThe tag shipped.";
        const [RULE, STAYS, NEW] = ["Deploy from main.", "Sign each tag.", "Deploy from release."];
        const block = (...rules: string[]) =>
            `\n\n<project-memory>\n<PROJECT_RULES>\n${rules.map((rule, at) => `mem_${at}: ${rule}`).join("\n")}\n</PROJECT_RULES>\n</project-memory>`;
        // The first 16 bytes of the SHA-256 of `mem_0`, `mem_1`, `mem_2` and `project:p`, by `printf '%s' <id> | sha256sum`.
        const [MEM_0, MEM_1, MEM_2, PROJECT] = [
            "425e47682203a530ab29cfd6de9854cf",
            "22132404d6ef307bd60429c0ba7289c5",
            "ba4e82bd10abb902b12bbe6f442152da",
            "003384bd1da12103c3c537c6d3e61343",
        ];
        // The block of the first answer less its first row, written out.
        const LEFT =
            "\n\n<project-memory>\n<PROJECT_RULES>\nmem_1: Sign each tag.\n</PROJECT_RULES>\n</project-memory>";
        const MADE = "1".repeat(32);
        const ahead = (text: string) => ({
            info: { role: "user", sessionID: "ses" },
            parts: [{ type: "text", text, synthetic: true }],
        });
        for (const [taken, behind, list, cut, named = {}] of [
            ["nothing", undefined, { made: MADE, since: [] }, undefined],
            ["a memory of another block", undefined, { made: MADE, since: [MEM_2] }, undefined],
            [
                "a rule of it, erased, rejected or marked",
                block(STAYS),
                { made: MADE, since: [MEM_2, MEM_0] },
                "less",
            ],
            ["a rule of it, corrected", block(NEW, STAYS), { made: MADE, since: [MEM_0] }, "less"],
            [
                "each rule of it, as where the project's memory was deleted",
                "",
                { made: MADE, since: [MEM_1, MEM_0] },
                "named",
            ],
            ["its project, archived", "", { made: MADE, since: [PROJECT] }, "named"],
            [
                "a memory, where no answer named the project",
                undefined,
                { made: MADE, since: [MEM_2] },
                "unread",
                { taken_back_project: null },
            ],
            [
                "nothing, where no answer named the project, as that of an earlier build",
                undefined,
                { made: MADE, since: [] },
                "unread",
                { taken_back_project: null },
            ],
            [
                "nothing, where the answer named the list of another store",
                undefined,
                { made: MADE, since: [] },
                "unread",
                { taken_back_list: "3".repeat(32) },
            ],
            [
                "nothing, where the answer named no row of the block, as that of an earlier build",
                undefined,
                { made: MADE, since: [] },
                "unread",
                { taken_back_rows: null },
            ],
            [
                "a rule of it, where the block has a row more than the answer named",
                block(STAYS),
                { made: MADE, since: [MEM_0] },
                "unread",
                { taken_back_rows: [[MEM_0]] },
            ],
            [
                "whatever a list that was made anew held",
                undefined,
                { made: "2".repeat(32), since: [] },
                "unread",
            ],
            ["whatever a list that cannot be read holds", undefined, undefined, "unread"],
        ] as const) {
            const sessionId = `rust-outage-${outage}-${taken}-${Date.now()}`;
            const rows = rawRows(7);
            let held: string | undefined = block(RULE, STAYS);
            let isOut = false;
            // The daemon names what each row of its block rests on: here its own memory alone.
            const rests = [[MEM_0], [MEM_1]];
            const project = { taken_back_project: PROJECT, taken_back_rows: rests, ...named };
            const { client } = recordingClient(
                (request) => {
                    const fault = isOut && failure();
                    if (fault) throw fault;
                    if (isOut) return { status: "session_busy" };
                    if (held !== undefined)
                        return recipeResponse(
                            request,
                            [ahead(`${HISTORY}${held}`), ahead(SINCE)],
                            project,
                        );
                    // Nothing was written, and the daemon keeps the front of its last answer as it was.
                    const kept = { op: "keep", source: "previous", start: 0, count: 2 };
                    const { previous_output_revision } = request;
                    return {
                        ...recipeResponse(request, [], project),
                        previous_output_revision,
                        operations: [kept],
                    };
                },
                undefined,
                () => {
                    const fault = isOut && failure();
                    if (fault) throw fault;
                    return { anchors: [] };
                },
            );
            // Ahead of a pass the list stands as it was made. At a failed one it holds what the case appended.
            client.takenBack = (from) =>
                from === undefined
                    ? { made: MADE, length: 16, since: [] }
                    : list && { ...list, length: 16 + 16 * list.since.length };
            const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
            const send = async (count: number) => {
                const own = rowMessages(sessionId, rows.slice(0, count));
                const output = { messages: [...own] as unknown[] };
                const outcome = await transform.run(sessionId, output);
                return { since: own.slice(3), sent: output.messages, outcome };
            };
            const first = ahead(`${HISTORY}${held}`);
            expect((await send(3)).sent).toEqual([first, ahead(SINCE)]);
            held = behind;
            isOut = true;
            for (const count of [5, 6]) {
                const { since, sent, outcome } = await send(count);
                const lost = cut === "less" ? LEFT : "";
                const front = cut ? ahead(`${HISTORY}${lost}`) : first;
                expect([taken, sent]).toEqual([taken, [front, ahead(SINCE), ...since]]);
                expect([taken, outcome]).toEqual([
                    taken,
                    {
                        kind: "declined",
                        servedLastApplied: true,
                        memory: cut ?? "kept",
                        ...(cut === "named" && count === 6 ? { isLessAgain: true } : {}),
                        // A daemon that gave no answer, or was lost behind the request.
                        ...(/^is (silent|lost)/.test(outage) ? { noAnswer: true } : {}),
                    },
                ]);
            }
            isOut = false;
            const back = behind === undefined ? first : ahead(`${HISTORY}${behind}`);
            expect([taken, (await send(7)).sent]).toEqual([taken, [back, ahead(SINCE)]]);
        }
    });

    // Rejects a last form that goes out with what a mask left of its block where the list has grown: no row of it can be
    // told from another, so a rule that was taken back could stand in it. With nothing appended the form is as it was.
    it("sends the harness's own messages where a mask took the end of the block and the list has grown", async () => {
        const masked =
            "<session-history>\nTags ship.\n</session-history>\n\n<project-memory>\n<PROJECT_RULES>\nmem_0: Deploy from main.\n[masked]";
        const ahead = { info: { role: "user" }, parts: [{ type: "text", text: masked }] };
        for (const [grown, isServed] of [
            [[], true],
            [["a".repeat(32)], false],
        ] as const) {
            const sessionId = `rust-masked-block-${grown.length}-${Date.now()}`;
            const rows = rawRows(5);
            let isBusy = false;
            const { client } = recordingClient((request) =>
                isBusy ? { status: "session_busy" } : recipeResponse(request, [ahead]),
            );
            client.takenBack = (from) =>
                from === undefined
                    ? NOTHING_TAKEN_BACK
                    : { ...NOTHING_TAKEN_BACK, length: 16 + 16 * grown.length, since: grown };
            const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
            const first = { messages: rowMessages(sessionId, rows.slice(0, 3)) as unknown[] };
            await transform.run(sessionId, first);
            expect(first.messages).toEqual([ahead]);
            isBusy = true;
            const own = rowMessages(sessionId, rows);
            const output = { messages: [...own] as unknown[] };
            await transform.run(sessionId, output);
            expect([grown, output.messages]).toEqual([
                grown,
                isServed ? [ahead, ...own.slice(3)] : own,
            ]);
        }
    });

    // Rejects a read of the list's file ahead of the look at what was captured: a last form that another plugin changed
    // goes nowhere, and up to 1 MiB of the list would be read for it at each failed pass.
    it("reads the list behind the length that it noted only for a last form that is as it was captured", async () => {
        const text =
            "<session-history>\nTags ship.\n</session-history>\n\n<project-memory>\n<PROJECT_RULES>\nmem_0: Deploy from main.\n</PROJECT_RULES>\n</project-memory>";
        const ahead = { info: { role: "user" }, parts: [{ type: "text", text }] };
        for (const isChanged of [false, true]) {
            const sessionId = `rust-list-read-${isChanged}-${Date.now()}`;
            const rows = rawRows(5);
            let isBusy = false;
            const { client } = recordingClient((request) =>
                isBusy ? { status: "session_busy" } : recipeResponse(request, [ahead]),
            );
            const readFrom: number[] = [];
            client.takenBack = (from) => {
                if (from !== undefined) readFrom.push(from);
                return NOTHING_TAKEN_BACK;
            };
            const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
            const first = { messages: rowMessages(sessionId, rows.slice(0, 3)) as unknown[] };
            await transform.run(sessionId, first);
            expect(first.messages).toEqual([ahead]);
            if (isChanged) {
                const served = first.messages[0] as { parts: { text: string }[] };
                served.parts[0].text = `${text} `;
            }
            isBusy = true;
            const own = rowMessages(sessionId, rows);
            const output = { messages: [...own] as unknown[] };
            await transform.run(sessionId, output);
            expect([isChanged, output.messages]).toEqual([
                isChanged,
                isChanged ? own : [ahead, ...own.slice(3)],
            ]);
            expect([isChanged, readFrom]).toEqual([isChanged, isChanged ? [] : [16]]);
        }
    });

    it("reads nothing of a history message that has changed since behind a refusal that stays", async () => {
        const sessionId = `rust-fail-open-changed-${Date.now()}`;
        const rows = rawRows(5);
        const first = { messages: rowMessages(sessionId, rows.slice(0, 3)) as unknown[] };
        const read = mock(() => ({ role: "user" }));
        const { client } = recordingClient((request, index) => {
            if (index > 0) {
                // Another plugin changes the message while the call is under way.
                Object.defineProperty(first.messages[0], "info", { get: read, enumerable: true });
                throw Object.assign(new Error("refused"), { code: "incompatible_daemon" });
            }
            return recipeResponse(request, [
                {
                    info: { id: "eidnara_m0", role: "user" },
                    parts: [
                        {
                            type: "text",
                            text: "<session-history></session-history>\n\n<project-memory>\nmem_1: a\n</project-memory>",
                        },
                    ],
                },
            ]);
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        await transform.run(sessionId, first);
        const [front] = first.messages;
        expect(front).toMatchObject({ info: { id: "eidnara_m0" } });
        const own = rowMessages(sessionId, rows);
        const output = { messages: [...own] as unknown[] };
        await transform.run(sessionId, output);
        expect(Object.getOwnPropertyDescriptor(front, "info")?.get).toBe(read);
        expect(output.messages).toEqual(own);
        expect(read).not.toHaveBeenCalled();
    });

    it("takes the daemon's messages that a plugin has put back out of the array, by their ids alone", async () => {
        const sessionId = `rust-put-back-${Date.now()}`;
        const MEMORY = "<project-memory>\nmem_1: an old rule\n</project-memory>";
        const ahead = (id: string, text: string): MessageLike => ({
            info: { id, role: "user", sessionID: sessionId, time: { created: 0 } },
            parts: [{ type: "text", text, synthetic: true }],
        });
        const front = ahead("eidnara_m0", "<session-history></session-history>");
        const old = ahead("eidnara_old", `<session-history></session-history>\n\n${MEMORY}`);
        const todo: MessageLike = {
            info: { id: "eidnara_todo", role: "assistant", sessionID: sessionId },
            parts: [{ type: "tool", callID: "synthetic_todo_1", tool: "todowrite", state: {} }],
        };
        const added = { ...front, parts: [...front.parts, { type: "text", text: "a reminder" }] };
        const { client, bodies } = recordingClient((request, index) => {
            if (index > 0)
                throw Object.assign(new Error("refused"), { code: "incompatible_daemon" });
            return recipeResponse(request, [
                structuredClone(front),
                ...(request.native_messages as unknown[]),
            ]);
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        // A person's own message stays, whatever it says.
        const own = rowMessages(sessionId, rawRows(5), (row) => `eidnara_${row.id}: ${MEMORY}`);
        const send = async (messages: unknown[]) => {
            const output = { messages: [...messages] };
            await transform.run(sessionId, output);
            return output.messages;
        };
        const first = [front, own[0], { ...front, parts: [] }, old, own[1], added, own[2], todo];
        expect(await send(first)).toEqual([front, ...own.slice(0, 3)]);
        expect(bodies[0]?.native_messages).toEqual(own.slice(0, 3));
        // A failed pass, which serves what went out last and the messages behind it.
        const second = [front, ...own.slice(0, 3), old, own[3], todo, own[4], front];
        expect(await send(second)).toEqual([front, ...own]);
        expect(bodies[1]?.native_messages).toEqual(own);
    });

    it.each([
        "",
        "\n\n<project-memory>\nmem_1: a\n</project-memory>",
    ])("serves the history again behind a plugin that adds to what a failed pass served: %j", async (memory) => {
        const sessionId = `rust-fail-open-edited-${crypto.randomUUID()}`;
        const rows = rawRows(5);
        const text = "<session-history></session-history>";
        const front = () => ({
            info: { id: "eidnara_m0", role: "user", sessionID: sessionId, time: { created: 0 } },
            parts: [{ type: "text", text: text + memory, synthetic: true }],
        });
        const { client } = recordingClient((request, index) => {
            if (index > 0)
                throw Object.assign(new Error("refused"), { code: "incompatible_daemon" });
            return recipeResponse(request, [front()]);
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        await transform.run(sessionId, { messages: rowMessages(sessionId, rows.slice(0, 3)) });
        for (const count of [4, 5]) {
            const own = rowMessages(sessionId, rows.slice(0, count));
            const output = { messages: [...own] as unknown[] };
            await transform.run(sessionId, output);
            const [served] = output.messages as MessageLike[];
            expect(output.messages.slice(1)).toEqual(own.slice(3));
            expect(served).toMatchObject({ info: { time: { created: 0 } }, parts: [{ text }] });
            served?.parts.push({ type: "text", text: "a reminder" });
            (served?.info.time as { created: number }).created = 1;
        }
    });

    it("serves the input unchanged after an in-place edit of an acknowledged message", async () => {
        const sessionId = `rust-fail-open-edit-${Date.now()}`;
        const rows = rawRows(4);
        installRawRows(sessionId, rows);
        const { client } = failAfterFirst(sessionId);
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const debugSpy = spyOn(logger.sessionLog, "debug");
        try {
            await transform.run(sessionId, { messages: rowMessages(sessionId, rows.slice(0, 3)) });

            const edited = rowMessages(sessionId, rows, (row) =>
                row.id === "m-1" ? "EDITED m-1" : `message ${row.id}`,
            );
            const output = { messages: [...edited] as unknown[] };
            await transform.run(sessionId, output);
            expect(output.messages).toEqual(edited);

            const removed = rowMessages(sessionId, [rows[0], rows[2], rows[3]] as RawRow[]);
            const removedOutput = { messages: [...removed] as unknown[] };
            await transform.run(sessionId, removedOutput);
            expect(removedOutput.messages).toEqual(removed);

            const passLines = sessionLogs(debugSpy, sessionId).filter((line) =>
                line.startsWith("rust pass:"),
            );
            expect(passLines[1]).toContain("served_from=raw in=4 out=4");
        } finally {
            debugSpy.mockRestore();
        }
    });

    it("serves the input unchanged when no output was applied", async () => {
        const sessionId = `rust-fail-open-none-${Date.now()}`;
        const rows = rawRows(2);
        installRawRows(sessionId, rows);
        const { client } = recordingClient(() => {
            throw new Error("module transport deadline expired while queued");
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const input = rowMessages(sessionId, rows);
        const output = { messages: [...input] as unknown[] };
        await transform.run(sessionId, output);
        expect(output.messages).toEqual(input);
        expect(transform.getState(sessionId).failureCount).toBe(1);
    });

    it("keeps a tool call and its result together at the boundary", async () => {
        const sessionId = `rust-fail-open-tool-${Date.now()}`;
        const rows = rawRows(4);
        installRawRows(sessionId, rows);
        const { client } = failAfterFirst(sessionId);
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const [user] = rowMessages(sessionId, rows.slice(0, 1));
        await transform.run(sessionId, {
            messages: [user, toolMessage(sessionId, "m-2", true)],
        });

        const appended = [
            toolMessage(sessionId, "m-3", true),
            ...rowMessages(sessionId, [rows[3] as RawRow]),
        ];
        const output = {
            messages: [user, toolMessage(sessionId, "m-2", true), ...appended] as unknown[],
        };
        await transform.run(sessionId, output);
        expect(output.messages).toEqual([folded(sessionId), ...appended]);
        expect((output.messages[1] as MessageLike).parts).toEqual(appended[0]?.parts);

        // A terminal tool call completed in place since the applied pass is not append-only.
        const pendingSession = `${sessionId}-pending`;
        installRawRows(pendingSession, rows);
        const pending = failAfterFirst(pendingSession);
        const pendingTransform = createRustModeTransform(makeDeps(), {
            moduleClient: pending.client,
        });
        const [pendingUser] = rowMessages(pendingSession, rows.slice(0, 1));
        await pendingTransform.run(pendingSession, {
            messages: [pendingUser, toolMessage(pendingSession, "m-2", false)],
        });
        const completed = [
            pendingUser,
            toolMessage(pendingSession, "m-2", true),
            ...rowMessages(pendingSession, [rows[2] as RawRow]),
        ];
        const completedOutput = { messages: [...completed] as unknown[] };
        await pendingTransform.run(pendingSession, completedOutput);
        expect(completedOutput.messages).toEqual(completed);
    });
});

describe("fail-open after an applied pass that kept its terminal raw", () => {
    const folded = (sessionId: string): MessageLike => ({
        info: { id: "fold-1", role: "user", sessionID: sessionId },
        parts: [{ type: "text", text: "folded history" }],
    });

    function toolMessage(sessionId: string, id: string, completed: boolean): MessageLike {
        return {
            info: { id, role: "assistant", sessionID: sessionId },
            parts: [
                {
                    type: "tool",
                    callID: `call-${id}`,
                    tool: "read",
                    state: completed
                        ? { status: "completed", input: { path: "a" }, output: "contents" }
                        : { status: "running", input: { path: "a" } },
                },
            ],
        };
    }

    function keepTerminalThenFail(sessionId: string) {
        return recordingClient((request, index) => {
            if (index > 0) throw new Error("request deadline expired after a possible send");
            const count = (request.native_messages as unknown[]).length;
            return {
                boundary: null,
                base_revision: request.base_revision,
                output_revision: "out-terminal",
                operations: [
                    { op: "insert", values: [folded(sessionId)] },
                    { op: "keep", source: "input", start: count - 1, count: 1 },
                ],
            };
        });
    }

    it("serves the applied prefix with the current copy of a terminal that grew in place", async () => {
        const sessionId = `rust-fail-open-terminal-${Date.now()}`;
        const rows = rawRows(3);
        installRawRows(sessionId, rows);
        const { client } = keepTerminalThenFail(sessionId);
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const [user] = rowMessages(sessionId, rows.slice(0, 1));
        await transform.run(sessionId, {
            messages: [user, toolMessage(sessionId, "m-2", false)],
        });

        const grown = toolMessage(sessionId, "m-2", true);
        const [next] = rowMessages(sessionId, [rows[2] as RawRow]);
        const output = { messages: [user, grown, next] as unknown[] };
        await transform.run(sessionId, output);
        expect(output.messages).toEqual([folded(sessionId), grown, next]);
        expect(output.messages[1]).toBe(grown);
        expect(transform.getState(sessionId).failureCount).toBe(1);
    });

    it("serves the applied prefix with a terminal object the host mutated in place", async () => {
        const sessionId = `rust-fail-open-terminal-mutated-${Date.now()}`;
        const rows = rawRows(3);
        installRawRows(sessionId, rows);
        const { client } = keepTerminalThenFail(sessionId);
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const [user] = rowMessages(sessionId, rows.slice(0, 1));
        const terminal = toolMessage(sessionId, "m-2", false);
        await transform.run(sessionId, { messages: [user, terminal] });

        (terminal.parts as Record<string, unknown>[])[0]!.state = {
            status: "completed",
            input: { path: "a" },
            output: "contents",
        };
        const [next] = rowMessages(sessionId, [rows[2] as RawRow]);
        const output = { messages: [user, terminal, next] as unknown[] };
        await transform.run(sessionId, output);
        expect(output.messages).toEqual([folded(sessionId), terminal, next]);
        expect(output.messages[1]).toBe(terminal);
        expect(transform.getState(sessionId).failureCount).toBe(1);
    });

    it("gates the fallback with the input lengths the failed pass measured", async () => {
        const sessionId = `rust-fail-open-terminal-lengths-${Date.now()}`;
        const rows = rawRows(3);
        installRawRows(sessionId, rows);
        const limitSpy = spyOn(eventResolvers, "resolveTrustedContextLimit").mockReturnValue(
            1_000_000,
        );
        const debugSpy = spyOn(logger.sessionLog, "debug");
        try {
            const { client } = keepTerminalThenFail(sessionId);
            const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
            const [user] = rowMessages(sessionId, rows.slice(0, 1)) as [MessageLike];
            (user.info as Record<string, unknown>).model = {
                providerID: "eidnara-test",
                modelID: "gated-window",
            };
            await transform.run(sessionId, {
                messages: [user, toolMessage(sessionId, "m-2", false)],
            });

            const grown = toolMessage(sessionId, "m-2", true);
            const [next] = rowMessages(sessionId, [rows[2] as RawRow]);
            const lengthSpy = spyOn(editRecipe, "canonicalJsonLength");
            try {
                const output = { messages: [user, grown, next] as unknown[] };
                await transform.run(sessionId, output);
                expect(output.messages).toEqual([folded(sessionId), grown, next]);
                const measured = lengthSpy.mock.calls
                    .map(([value]) => value)
                    .filter((value) => value === user || value === grown || value === next);
                expect(measured).toEqual([grown, next]);
            } finally {
                lengthSpy.mockRestore();
            }
            const passLines = sessionLogs(debugSpy, sessionId).filter((line) =>
                line.startsWith("rust pass:"),
            );
            expect(passLines[1]).toContain("served_from=last_applied in=3 out=3 applied=false");
            expect(passLines[1]).toContain("admission=fits");
        } finally {
            debugSpy.mockRestore();
            limitSpy.mockRestore();
        }
    });
});

describe("capture verified against the retained prefix", () => {
    const folded = (sessionId: string): MessageLike => ({
        info: { id: "fold-1", role: "user", sessionID: sessionId },
        parts: [{ type: "text", text: "folded history" }],
    });

    /** An admission that records each pass's lease charge at release. */
    function chargeRecordingAdmission(limits?: { maxPasses: number; maxBytes: number }) {
        const admission = new TransformCaptureAdmission(limits);
        const charges: number[] = [];
        const admit = admission.admit.bind(admission);
        admission.admit = (sessionId) => {
            const admitted = admit(sessionId);
            if ("lease" in admitted) {
                const lease = admitted.lease;
                const release = lease.release.bind(lease);
                lease.release = () => {
                    charges.push(lease.chargedBytes);
                    release();
                };
            }
            return admitted;
        };
        return { admission, charges };
    }

    function passLines(spy: Parameters<typeof sessionLogs>[0], sessionId: string): string[] {
        return sessionLogs(spy, sessionId).filter((line) => line.startsWith("rust pass:"));
    }

    /** Whether each pass's capture kept its verified members' tapes. */
    function tapedFlags(spy: Parameters<typeof sessionLogs>[0], sessionId: string): boolean[] {
        return sessionLogs(spy, sessionId).flatMap((line) => {
            const match = /phase=capture .* taped=(true|false)$/.exec(line);
            return match ? [match[1] === "true"] : [];
        });
    }

    /** Each pass's count of leading members its capture verified against the retained digest. */
    function verifiedCounts(spy: Parameters<typeof sessionLogs>[0], sessionId: string): number[] {
        return sessionLogs(spy, sessionId).flatMap((line) => {
            const match =
                /phase=capture boundary_index=\d+ verified=(\d+) taped=(?:true|false)$/.exec(line);
            return match ? [Number(match[1])] : [];
        });
    }

    it("detects an in-place edit of an old message and falls back to a full capture", async () => {
        const sessionId = `rust-delta-capture-edit-${Date.now()}`;
        const rows = rawRows(5);
        installRawRows(sessionId, rows);
        const { client, bodies } = recordingClient((request) =>
            recipeResponse(request, [folded(sessionId)]),
        );
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const debugSpy = spyOn(logger.sessionLog, "debug");
        try {
            const history = rowMessages(sessionId, rows.slice(0, 4));
            await transform.run(sessionId, { messages: [...history] });
            await transform.run(sessionId, { messages: [...history] });

            // The same object, edited in place, must not verify against its retained digest.
            (history[1] as { parts: Array<{ text: string }> }).parts[0].text = "EDITED m-2";
            const grown = [...history, ...rowMessages(sessionId, rows.slice(4))];
            await transform.run(sessionId, { messages: [...grown] });
            expect(bodies).toHaveLength(3);
            expect(bodies[2]?.native_messages).toEqual(grown);
            await transform.run(sessionId, { messages: [...grown] });
            expect(verifiedCounts(debugSpy, sessionId)).toEqual([0, 3, 0, 4]);
        } finally {
            debugSpy.mockRestore();
        }
    });

    it("rejects a verified prefix message edited while the pass awaits the daemon", async () => {
        const sessionId = `rust-delta-capture-mid-pass-${Date.now()}`;
        const rows = rawRows(4);
        installRawRows(sessionId, rows);
        const history = rowMessages(sessionId, rows);
        const { client, bodies } = recordingClient((request, index) => {
            if (index === 1)
                (history[0] as { parts: Array<{ text: string }> }).parts[0].text = "EDITED";
            return recipeResponse(request, [folded(sessionId)]);
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const debugSpy = spyOn(logger.sessionLog, "debug");
        try {
            await transform.run(sessionId, { messages: [...history] });
            const output = { messages: [...history] as unknown[] };
            await transform.run(sessionId, output);
            expect(bodies[1]?.previous_output_revision).toBeDefined();
            expect(output.messages).toEqual(history);
            expect(sessionLogs(debugSpy, sessionId)).toContain(
                `rust session ${sessionId} pass declined: source_changed (apply)`,
            );
        } finally {
            debugSpy.mockRestore();
        }
    });

    it("rejects a hook planted in a verified prefix message while the pass awaits the daemon, without running it", async () => {
        const sessionId = `rust-delta-capture-mid-pass-hook-${Date.now()}`;
        const rows = rawRows(4);
        installRawRows(sessionId, rows);
        const history = rowMessages(sessionId, rows);
        let reads = 0;
        const { client, bodies } = recordingClient((request, index) => {
            if (index === 1)
                Object.defineProperty((history[1] as { info: object }).info, "id", {
                    enumerable: true,
                    get: () => {
                        reads += 1;
                        return "hooked";
                    },
                });
            return recipeResponse(request, [folded(sessionId)]);
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const debugSpy = spyOn(logger.sessionLog, "debug");
        try {
            await transform.run(sessionId, { messages: [...history] });
            const output = { messages: [...history] as unknown[] };
            await transform.run(sessionId, output);
            expect(bodies[1]?.previous_output_revision).toBeDefined();
            expect(verifiedCounts(debugSpy, sessionId)).toEqual([0, 3]);
            expect(tapedFlags(debugSpy, sessionId)).toEqual([false, true]);
            expect(output.messages).toEqual(history);
            expect(sessionLogs(debugSpy, sessionId)).toContain(
                `rust session ${sessionId} pass declined: source_changed (apply)`,
            );
            expect(reads).toBe(0);
        } finally {
            debugSpy.mockRestore();
        }
    });

    it("still rejects a hostile message appended after a verified prefix", async () => {
        const sessionId = `rust-delta-capture-hostile-${Date.now()}`;
        const rows = rawRows(4);
        installRawRows(sessionId, rows);
        const { client, bodies } = recordingClient((request) =>
            recipeResponse(request, [folded(sessionId)]),
        );
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const history = rowMessages(sessionId, rows.slice(0, 3));
        await transform.run(sessionId, { messages: [...history] });
        let reads = 0;
        const accessor = rowMessages(sessionId, rows.slice(3))[0] as MessageLike;
        Object.defineProperty(accessor, "parts", {
            enumerable: true,
            get: () => {
                reads += 1;
                return [];
            },
        });
        const debugSpy = spyOn(logger.sessionLog, "debug");
        try {
            const cases: Array<[unknown[], string]> = [
                [
                    [...history, new Proxy(rowMessages(sessionId, rows.slice(3))[0] as object, {})],
                    "proxy at /3",
                ],
                [[...history, accessor], "accessor at /3/parts"],
                [[new Proxy(history[0] as object, {}), ...history.slice(1)], "proxy at /0"],
            ];
            for (const [messages, detail] of cases) {
                const output = { messages: [...messages] };
                await transform.run(sessionId, output);
                expect(output.messages).toEqual(messages);
                expect(sessionLogs(debugSpy, sessionId)).toContain(
                    `rust session ${sessionId} pass declined: unsupported_source (${detail})`,
                );
            }
        } finally {
            debugSpy.mockRestore();
        }
        expect(reads).toBe(0);
        expect(bodies).toHaveLength(1);
    });

    it("serves the last applied output plus the appended messages on a capture_bytes decline", async () => {
        const sessionId = `rust-delta-capture-bytes-${Date.now()}`;
        const rows = rawRows(4);
        installRawRows(sessionId, rows);
        const { client, bodies } = recordingClient((request) =>
            recipeResponse(request, [folded(sessionId)]),
        );
        const { admission } = chargeRecordingAdmission({ maxPasses: 64, maxBytes: 512 * 1024 });
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
            captureAdmission: admission,
        });
        const warnSpy = spyOn(logger.sessionLog, "warn");
        const debugSpy = spyOn(logger.sessionLog, "debug");
        try {
            await transform.run(sessionId, { messages: rowMessages(sessionId, rows.slice(0, 3)) });
            // The appended message fits its capture but not its four-fold wire projection.
            const grown = rowMessages(sessionId, rows, (row) =>
                row.id === "m-4" ? "y".repeat(100_000) : `message ${row.id}`,
            );
            const output = { messages: [...grown] as unknown[] };
            await transform.run(sessionId, output);
            expect(bodies).toHaveLength(1);
            expect(sessionLogs(warnSpy, sessionId)).toContain(
                `rust session ${sessionId} pass declined: capture_bytes (transform capture byte budget exceeded: wire projection)`,
            );
            expect(output.messages).toEqual([folded(sessionId), grown[3]]);
            expect(output.messages[1]).toBe(grown[3]);
            expect(passLines(debugSpy, sessionId)[1]).toContain(
                "decision=declined:capture_bytes reason=none served_from=last_applied in=4 out=2",
            );
            expect(transform.getState(sessionId).failureCount).toBe(0);

            // An edit of an acknowledged message leaves no append-only source; the input is served.
            const edited = rowMessages(sessionId, rows, (row) =>
                row.id === "m-4" ? "y".repeat(100_000) : `EDITED ${row.id}`,
            );
            const editedOutput = { messages: [...edited] as unknown[] };
            await transform.run(sessionId, editedOutput);
            expect(editedOutput.messages).toEqual(edited);
        } finally {
            warnSpy.mockRestore();
            debugSpy.mockRestore();
        }
    });

    it("keeps the basis without the applied output, then drops the record, as the budget tightens", async () => {
        const sessionId = `rust-delta-capture-retained-${Date.now()}`;
        const rows = rawRows(3);
        installRawRows(sessionId, rows);
        const { client, bodies } = recordingClient((request) =>
            recipeResponse(request, [folded(sessionId)]),
        );
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
            // Two messages' basis fits exactly; no applied output fits beside it.
            retainedOutputBudgetBytes: 2 * 16,
        });
        const debugSpy = spyOn(logger.sessionLog, "debug");
        try {
            await transform.run(sessionId, { messages: rowMessages(sessionId, rows.slice(0, 2)) });
            await transform.run(sessionId, { messages: rowMessages(sessionId, rows) });
            await transform.run(sessionId, { messages: rowMessages(sessionId, rows) });
            // The two-message basis verified the next capture; the three-message basis was refused.
            expect(verifiedCounts(debugSpy, sessionId)).toEqual([0, 1, 0]);
        } finally {
            debugSpy.mockRestore();
        }
        expect(bodies.map((body) => body.previous_output_revision)).toEqual([
            undefined,
            undefined,
            undefined,
        ]);
        expect(bodies[2]?.native_messages).toHaveLength(3);
    });

    it("charges retained symbol descriptions against the retained-output budget", async () => {
        const sessionId = `rust-delta-capture-retained-symbol-${Date.now()}`;
        const rows = rawRows(3);
        installRawRows(sessionId, rows);
        // The digest keeps the symbol, so its description stays retained with the wire cache.
        const key = Symbol("d".repeat(1_000));
        const withKey = (messages: MessageLike[]): unknown[] => {
            Object.defineProperty(messages[0], key, { value: 1, enumerable: true, writable: true });
            return messages;
        };
        const run = async (budget: number): Promise<number[]> => {
            const { client } = recordingClient((request) =>
                recipeResponse(request, [folded(sessionId)]),
            );
            const transform = createRustModeTransform(makeDeps(), {
                moduleClient: client,
                retainedOutputBudgetBytes: budget,
            });
            const debugSpy = spyOn(logger.sessionLog, "debug");
            try {
                await transform.run(sessionId, {
                    messages: withKey(rowMessages(sessionId, rows.slice(0, 2))),
                });
                await transform.run(sessionId, { messages: withKey(rowMessages(sessionId, rows)) });
                return verifiedCounts(debugSpy, sessionId);
            } finally {
                debugSpy.mockRestore();
            }
        };
        // Two messages, one symbol slot, and the description fit a generous budget.
        expect(await run(4_096)).toEqual([0, 1]);
        // Without the description, the same basis would fit 64 bytes; with it, the record is dropped.
        expect(await run(64)).toEqual([0, 0]);
    });

    it("charges a fallback capture once after the prefix fails to verify", async () => {
        const sessionId = `rust-delta-capture-fallback-charge-${Date.now()}`;
        const rows = rawRows(5);
        installRawRows(sessionId, rows);
        const { client, bodies } = recordingClient((request) =>
            recipeResponse(request, [folded(sessionId)]),
        );
        const admission = new TransformCaptureAdmission();
        const reservations: number[][] = [];
        const admit = admission.admit.bind(admission);
        admission.admit = (id) => {
            const admitted = admit(id);
            if ("lease" in admitted) {
                const pass: number[] = [];
                reservations.push(pass);
                const reserve = admitted.lease.reserve.bind(admitted.lease);
                admitted.lease.reserve = (bytes) => {
                    const reserved = reserve(bytes);
                    if (reserved) pass.push(bytes);
                    return reserved;
                };
            }
            return admitted;
        };
        const transform = createRustModeTransform(makeDeps(), {
            moduleClient: client,
            captureAdmission: admission,
        });
        const history = rowMessages(
            sessionId,
            rows.slice(0, 4),
            (row) => `${row.id} ${"x".repeat(4096)}`,
        );
        await transform.run(sessionId, { messages: [...history] });

        (history[1] as { parts: Array<{ text: string }> }).parts[0].text = "EDITED m-2";
        const grown = [...history, ...rowMessages(sessionId, rows.slice(4))];
        await transform.run(sessionId, { messages: [...grown] });
        expect(bodies[1]?.native_messages).toEqual(grown);
        const full = inspectReferenceableMessages(grown);
        if (!full.ok) throw new Error("valid source rejected");
        // After the window slots, the next two reservations are the partial inspection and its full fallback.
        const [, partial, fallback] = reservations[1] as [number, number, number];
        expect(partial).toBeLessThan(full.estimatedBytes);
        expect(partial + fallback).toBe(full.estimatedBytes);
    });
});

describe("the summaries' budget that OpenCode sends", () => {
    it("is counted behind the room that is kept for the answer", async () => {
        const sessionId = `rust-history-budget-${crypto.randomUUID()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(2));
        const model = { providerID: "fixture-provider", modelID: "wide-window" };
        const deps = makeDeps();
        const limits = createModelLimits();
        limits.table = new Map([
            ["fixture-provider/wide-window", { contextLimit: 200_000, outputLimit: 64_000 }],
        ]);
        deps.modelLimits = limits;
        deps.historyBudgetPercentage = 0.15;
        const { client, bodies } = recordingClient((request) => recipeResponse(request, []));
        const transform = createRustModeTransform(deps, { moduleClient: client });
        await transform.run(sessionId, {
            messages: [
                {
                    info: {
                        id: "m-1",
                        role: "user",
                        sessionID: sessionId,
                        time: { created: 1 },
                        model,
                    },
                    parts: [{ type: "text", text: "Continue." }],
                },
                {
                    info: { id: "m-2", role: "assistant", sessionID: sessionId, ...model },
                    parts: [{ type: "text", text: "Here is the answer." }],
                },
            ],
        });

        expect(bodies).toHaveLength(1);
        // A quarter of the window bounds the room for the answer: 150,000 x 0.65 x 0.15. Without the reserve it
        // would be 19,500.
        expect(bodies[0]).toMatchObject({
            geometry: { usable_soft: 150_000 },
            effective_execute_threshold: 65,
            history_budget_tokens: 14_625,
        });
    });
});

describe("a request that is too long, in a folder of a checkout", () => {
    it("goes out folded once the daemon has come up and has said whose the folder is", async () => {
        const tree = checkoutTree();
        const limitSpy = spyOn(eventResolvers, "resolveTrustedContextLimit").mockReturnValue(1_000);
        let isUp = false;
        const roots: string[] = [];
        const client = {
            hasSessionRoute: () => false,
            async call({ method, body, projectRoot }: Parameters<RustModeModuleClient["call"]>[0]) {
                if (!isUp) throw Object.assign(new Error("absent"), { code: "ECONNREFUSED" });
                if (asksOfFolder(method, body)) return folderCounts(method);
                if (method === "transform.boundary") return { anchors: [] };
                if (method !== "transform") return { ok: true };
                roots.push(projectRoot);
                const sent = body as { base_revision: string; native_messages: unknown[] };
                const count = sent.native_messages.length;
                return {
                    base_revision: sent.base_revision,
                    output_revision: "out-1",
                    operations: [{ op: "keep", source: "input", start: 0, count }],
                };
            },
        } as RustModeModuleClient;
        const directory = tree.below;
        const transform = createRustModeTransform(
            {
                client: { session: { get: async () => ({ data: { directory } }) } },
                contextUsageMap: new BoundedSessionMap(8),
                protectedTags: 4,
                clearReasoningAge: 50,
                cacheTtl: "5m",
                directory,
                sessionDirectoryBySession: new Map(),
                projectRootBySession: new Map(),
                isFolderUsed: folderUse(client),
                // The user is told of the wait behind the first try, so the daemon comes up for a later one.
                onSummaryWait: () => {
                    isUp = true;
                },
                isSubagentSession: () => false,
                systemPromptHashFor: () => "",
            } as never,
            { moduleClient: client },
        );
        const sessionID = "ses-too-long";
        const model = { providerID: "anthropic", modelID: "claude-sonnet-4-5" };
        const messages = Array.from({ length: 4 }, (_, i) => ({
            info: { id: `m-${i}`, role: "user", sessionID, ...(i === 3 && { model }) },
            parts: [{ type: "text", text: i === 1 ? "word ".repeat(1_100) : `message ${i}` }],
        }));
        try {
            await transform.run(sessionID, { messages });
            expect(roots).toEqual([tree.first]);
        } finally {
            limitSpy.mockRestore();
            tree.remove();
        }
    }, 20_000);
});

describe("a session that OpenCode compacted", () => {
    // Rejects an adapter by whose rows the two requests do not begin with the same row of OpenCode's compaction. By its
    // bytes, which are more than 28,571 tokens with the headroom, the second one stays without the block as well. A start
    // of the plugin, which knows of no request, leaves it out: that rejects an adapter that does not see the compaction.
    // OpenCode folds the session itself.
    it("puts the block back behind a compaction by the count of the request that went out without it", async () => {
        const sessionId = `rust-compacted-count-${Date.now()}`;
        installAvailabilityDb(sessionId, {});
        installRawRows(sessionId, rawRows(5));
        const row = (id: string, info: object, text: string): MessageLike => ({
            info: { id, sessionID: sessionId, ...info } as MessageLike["info"],
            parts: [{ type: "text", text }],
        });
        const model = { providerID: "eidnara-test", modelID: "gated-window" };
        const user = { role: "user", model };
        const answer = {
            role: "assistant",
            ...model,
            finish: "stop",
            time: { created: 2, completed: 3 },
            tokens: { input: 16_227, output: 5 },
        };
        const messages = [
            row("m-1", user, "What did we do so far?"),
            row("m-2", { ...answer, summary: true }, "The pier is painted."),
            row("m-3", user, "word ".repeat(16_000)),
        ];
        const block = {
            info: { id: "eidnara_m0", role: "user" },
            parts: [{ type: "text", text: "r".repeat(1_750) }],
        };
        const { client } = recordingClient((request) =>
            recipeResponse(request, [structuredClone(block), ...messages], LEFT_TO_OPENCODE),
        );
        const limitSpy = spyOn(eventResolvers, "resolveTrustedContextLimit").mockReturnValue(
            27_904,
        );
        try {
            const started = () => {
                const deps = { ...makeDeps(), compactionOff: true };
                const transform = createRustModeTransform(deps, { moduleClient: client });
                return async () => {
                    const output = { messages: [...messages] as unknown[] };
                    await transform.run(sessionId, output);
                    return output.messages;
                };
            };
            const send = started();
            expect(await send()).toEqual(messages);
            messages.push(row("m-4", answer, "ok"), row("m-5", user, "go on"));
            expect(await send()).toEqual([block, ...messages]);
            expect(await started()()).toEqual(messages);
        } finally {
            limitSpy.mockRestore();
        }
    });
});
