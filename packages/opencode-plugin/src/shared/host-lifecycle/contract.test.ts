import { describe, expect, test } from "bun:test";
import { execFileSync } from "node:child_process";
import {
    chmodSync,
    lstatSync,
    mkdirSync,
    mkdtempSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import hostRelease from "../../../../../release/host-release.json";
import {
    ContractViolation,
    classifyPreNativeRoots,
    exitAgreesWithResult,
    harnessRemediationFor,
    parseDaemonResult,
    preNativeState,
    probeFallbackVerdict,
    reasonPrecedence,
    remediationForReason,
} from "./contract";

function validResult(overrides: Record<string, unknown> = {}): Record<string, unknown> {
    return {
        schema: "eidnara.daemon/v1",
        command: "status",
        ok: true,
        state: "running",
        reason: "healthy",
        remediation: null,
        effects: null,
        readiness: {
            transport: { state: "ready", reason: "healthy" },
            storage: { state: "ready", reason: "healthy" },
            local_embeddings: { state: "ready", reason: "healthy" },
        },
        shared_memory: null,
        checks: [
            { id: "compatibility.daemon", status: "pass", reason: "healthy", remediation: null },
            { id: "lifecycle.publication", status: "pass", reason: "healthy", remediation: null },
        ],
        versions: {
            release: "0.38.0",
            proof: null,
            daemon: "eidnara-host/0.1.0",
            context: "0.1.0",
            local_embeddings: "0.1.0",
            model_execution: "0.1.0",
        },
        ...overrides,
    };
}

describe("parseDaemonResult", () => {
    test("accepts a fully populated conforming result", () => {
        const parsed = parseDaemonResult(JSON.stringify(validResult()));
        expect(parsed.command).toBe("status");
        expect(parsed.state).toBe("running");
        expect(parsed.reason).toBe("healthy");
        expect(parsed.checks.length).toBe(2);
        expect(parsed.versions.daemon).toBe("eidnara-host/0.1.0");
    });

    test("takes the versions with and without the daemon's wire word", () => {
        const { versions } = validResult() as { versions: Record<string, unknown> };
        const parsed = (wire: unknown) =>
            parseDaemonResult(JSON.stringify(validResult({ versions: { ...versions, wire } })));
        expect(parsed(undefined).versions).toEqual(versions as never);
        for (const wire of [null, "ab".repeat(32)]) expect(parsed(wire).versions.wire).toBe(wire);
        for (const wire of [7, "", "unknown", "AB".repeat(32), "zz".repeat(32)])
            expect(() => parsed(wire)).toThrow(ContractViolation);
    });

    test("accepts a closed aws_credentials observation and refuses any other shape", () => {
        const block = {
            kind: "profile",
            state: "cooldown",
            next_retry_in_seconds: 30,
            consecutive_failures: 2,
        };
        expect(
            parseDaemonResult(JSON.stringify(validResult({ aws_credentials: block })))
                .aws_credentials,
        ).toEqual(block as never);
        expect(parseDaemonResult(JSON.stringify(validResult())).aws_credentials).toBeUndefined();
        for (const bad of [
            null,
            { ...block, profile: "canary" },
            { ...block, state: "expired" },
            { kind: "profile", state: "ready" },
        ]) {
            expect(() =>
                parseDaemonResult(JSON.stringify(validResult({ aws_credentials: bad }))),
            ).toThrow(ContractViolation);
        }
    });

    test("accepts the daemon's summarizer failures and refuses any other shape", () => {
        const failures = {
            pi: {
                model_chain_digest: "0a".repeat(32),
                models: [{ position: 1, cause: "refused" }],
            },
        };
        expect(
            parseDaemonResult(JSON.stringify(validResult({ summarizer_failures: failures })))
                .summarizer_failures,
        ).toEqual(failures);
        expect(
            parseDaemonResult(JSON.stringify(validResult())).summarizer_failures,
        ).toBeUndefined();
        for (const bad of [null, {}, [failures.pi], { pi: { models: failures.pi.models } }]) {
            expect(() =>
                parseDaemonResult(JSON.stringify(validResult({ summarizer_failures: bad }))),
            ).toThrow(ContractViolation);
        }
    });

    test("accepts the daemon's capture queue and refuses a part of it", () => {
        const queue = {
            waiting: 3,
            leased: 1,
            retrying: 2,
            paused: 1,
            prepared: 0,
            oldest_pending_age_ms: 93_600_000,
            next_pause_end_in_ms: 1_767_000,
            stored: 12,
            given_up: 1,
            ended: 0,
            refused: 16,
            sampled_at_ms: 1_798_337_218_984,
        };
        const parsed = (memory_capture: unknown) =>
            parseDaemonResult(JSON.stringify(validResult({ memory_capture }))).memory_capture;
        expect(parsed(queue)).toEqual(queue);
        expect(parseDaemonResult(JSON.stringify(validResult())).memory_capture).toBeUndefined();
        for (const bad of [null, {}, [queue], { ...queue, waiting: "3" }]) {
            expect(() => parsed(bad)).toThrow(ContractViolation);
        }
    });

    test("accepts a limit on open files that is too low and refuses any other shape", () => {
        const files = { limit: 700, needed: 864 };
        const parsed = (open_files: unknown) =>
            parseDaemonResult(JSON.stringify(validResult({ open_files }))).open_files;
        expect(parsed(files)).toEqual(files);
        expect(parseDaemonResult(JSON.stringify(validResult())).open_files).toBeUndefined();
        for (const bad of [
            null,
            {},
            { limit: 864, needed: 864 },
            { limit: -1, needed: 864 },
            { limit: "700", needed: 864 },
            { ...files, pid: 1 },
        ])
            expect(() => parsed(bad)).toThrow(ContractViolation);
    });

    test("accepts the shown form of the Bedrock address and refuses one that can hold a key", () => {
        const parse = (value: unknown) =>
            parseDaemonResult(JSON.stringify(validResult({ bedrock_endpoint: value })));
        for (const told of ["https://gw.corp:8443", null]) {
            expect(parse(told).bedrock_endpoint).toBe(told);
        }
        expect("bedrock_endpoint" in parseDaemonResult(JSON.stringify(validResult()))).toBe(false);
        for (const bad of ["https://user:canary@gw.corp", { address: "https://gw.corp" }]) {
            expect(() => parse(bad)).toThrow(ContractViolation);
        }
    });

    test("accepts the names of the daemon's network settings and refuses anything beside them", () => {
        const network = { taken: ["HTTPS_PROXY"], left_out: { NO_PROXY: "value_too_long" } };
        const parse = (value: unknown) =>
            parseDaemonResult(JSON.stringify(validResult({ network: value }))).network;
        expect(parse(network)).toEqual(network as never);
        expect(parseDaemonResult(JSON.stringify(validResult())).network).toBeUndefined();
        for (const bad of [null, { ...network, taken: ["http://user:canary@proxy"] }]) {
            expect(() => parse(bad)).toThrow(ContractViolation);
        }
    });

    test("normalizes the native shared-memory readiness name", () => {
        const parsed = parseDaemonResult(
            JSON.stringify(
                validResult({
                    readiness: {
                        shared_memory: { state: "ready", reason: "healthy" },
                    },
                }),
            ),
        );
        expect(parsed.readiness).toEqual({
            transport: { state: "ready", reason: "healthy" },
        });
    });

    test("accepts the key set the eidnara-host binary emits, which omits readiness and shared_memory", () => {
        // Output serialized by `DaemonResult` in `crates/daemon/src/bin/eidnara-host.rs`.
        const stdout =
            '{"schema":"eidnara.daemon/v1","command":"status","ok":false,"state":"wedged","reason":"wedged","remediation":"inspect_daemon_process","effects":null,"checks":[{"id":"lifecycle.fences","status":"fail","reason":"wedged","remediation":"inspect_daemon_process"},{"id":"lifecycle.publication","status":"fail","reason":"wedged","remediation":"inspect_daemon_process"}],"versions":{"release":"0.1.0","proof":null,"daemon":null,"context":"0.1.0","local_embeddings":"0.1.0","model_execution":"0.1.0"}}';
        const parsed = parseDaemonResult(stdout);
        expect(parsed.state).toBe("wedged");
        expect(parsed.reason).toBe("wedged");
        expect(parsed.readiness).toBeNull();
        expect(parsed.checks.map((check) => check.id)).toEqual([
            "lifecycle.fences",
            "lifecycle.publication",
        ]);
        const withNull = { ...(JSON.parse(stdout) as Record<string, unknown>), readiness: null };
        expect(parseDaemonResult(JSON.stringify(withNull))).toEqual(parsed);
        const withoutVersions = JSON.parse(stdout) as Record<string, unknown>;
        delete withoutVersions.versions;
        expect(() => parseDaemonResult(JSON.stringify(withoutVersions))).toThrow(
            /result has an unexpected key set/,
        );
    });

    test("rejects a probe command in a result and accepts the status it really emits", () => {
        // `probe` is accepted in argv but not in result payloads.
        // Result commands are `start`, `stop`, `restart`, `status`, or `doctor`.
        // `probe` results must use `status`.
        expect(() =>
            parseDaemonResult(
                JSON.stringify(
                    validResult({
                        command: "probe",
                        ok: false,
                        state: "stopped",
                        reason: "not_running",
                        remediation: "run_daemon_start",
                        readiness: null,
                        checks: [],
                    }),
                ),
            ),
        ).toThrow(/command is outside the closed union/);
        const parsed = parseDaemonResult(
            JSON.stringify(
                validResult({
                    command: "status",
                    ok: false,
                    state: "stopped",
                    reason: "not_running",
                    remediation: "run_daemon_start",
                    readiness: null,
                    checks: [],
                }),
            ),
        );
        expect(parsed.command).toBe("status");
        expect(parsed.readiness).toBeNull();
    });

    test("readiness may not be ready with a failing reason", () => {
        const withReadiness = (readiness: unknown) =>
            JSON.stringify(
                validResult({
                    command: "start",
                    ok: true,
                    state: "running",
                    reason: "started",
                    remediation: null,
                    readiness,
                    checks: [],
                    versions: { ...(validResult().versions as object), proof: "current" },
                }),
            );
        expect(() =>
            parseDaemonResult(
                withReadiness({ transport: { state: "ready", reason: "internal_error" } }),
            ),
        ).toThrow(/readiness\.transport is ready with a failing reason/);
        // The converse stays legal, and must: `unsupported` with
        // `local_embeddings_unsupported` is a non-failing pairing for a non-ready state,
        // and every `starting` reason is a failing one.
        const legal = parseDaemonResult(
            withReadiness({
                transport: { state: "ready", reason: "healthy" },
                storage: { state: "starting", reason: "storage_starting" },
                local_embeddings: { state: "unsupported", reason: "local_embeddings_unsupported" },
            }),
        );
        expect(legal.readiness?.transport?.state).toBe("ready");
        expect(legal.readiness?.local_embeddings?.reason).toBe("local_embeddings_unsupported");
    });

    test("an idle embedding lane is healthy, and no other component is idle", () => {
        const withReadiness = (readiness: Record<string, unknown>) =>
            JSON.stringify(validResult({ readiness }));
        const idle = { state: "idle", reason: "healthy" };
        const parsed = parseDaemonResult(withReadiness({ local_embeddings: idle }));
        expect(parsed.readiness?.local_embeddings?.state).toBe("idle");
        expect(() =>
            parseDaemonResult(
                withReadiness({
                    local_embeddings: { state: "idle", reason: "local_embeddings_starting" },
                }),
            ),
        ).toThrow(/readiness\.local_embeddings/);
        expect(() => parseDaemonResult(withReadiness({ storage: idle }))).toThrow(
            /readiness\.storage\.state is outside its closed set/,
        );
    });

    test("kernel readiness admits its warn-class ready reasons and rejects contradictions", () => {
        const withKernel = (kernel: unknown) =>
            JSON.stringify(
                validResult({
                    readiness: {
                        transport: { state: "ready", reason: "healthy" },
                        kernel,
                    },
                }),
            );
        for (const [state, reason] of [
            ["ready", "healthy"],
            ["ready", "kernel_commit_refused_for_storage"],
            ["ready", "kernel_lagging"],
            ["ready", "kernel_capacity_warn"],
            ["ready", "no_required_consumer"],
            ["starting", "kernel_starting"],
            ["starting", "starting"],
            ["unavailable", "kernel_unavailable"],
        ] as const) {
            const parsed = parseDaemonResult(withKernel({ state, reason }));
            expect(parsed.readiness?.kernel).toEqual({ state, reason });
        }
        expect(() =>
            parseDaemonResult(withKernel({ state: "ready", reason: "kernel_unavailable" })),
        ).toThrow(/readiness\.kernel is ready with a failing reason/);
        expect(() =>
            parseDaemonResult(withKernel({ state: "unavailable", reason: "kernel_lagging" })),
        ).toThrow(/readiness\.kernel state contradicts its reason/);
        expect(() =>
            parseDaemonResult(withKernel({ state: "degraded", reason: "kernel_lagging" })),
        ).toThrow(/readiness\.kernel\.state is outside its closed set/);
    });

    test("component-only non-failing reasons are rejected as top-level verdicts", () => {
        // `ok: true` and the paired remediation are valid for each reason.
        for (const [reason, remediation] of [
            ["kernel_lagging", "inspect_kernel_projector"],
            ["kernel_capacity_warn", "inspect_storage"],
            ["kernel_commit_refused_for_storage", "inspect_storage"],
            ["no_required_consumer", null],
            ["local_embeddings_unsupported", null],
        ] as const) {
            for (const state of ["running", "stopped"] as const) {
                expect(() =>
                    parseDaemonResult(
                        JSON.stringify(
                            validResult({ ok: true, state, reason, remediation, checks: [] }),
                        ),
                    ),
                ).toThrow(/a component-only reason is not a top-level verdict/);
            }
        }
    });

    test("binds pass and fail checks to their reason classes, leaving warn and skip free", () => {
        const withCheck = (status: string, reason: string, remediation: string | null) =>
            JSON.stringify(
                validResult({
                    command: "doctor",
                    ok: false,
                    state: "wedged",
                    reason: "wedged",
                    remediation: "inspect_daemon_process",
                    readiness: null,
                    checks: [{ id: "platform.support", status, reason, remediation }],
                }),
            );
        expect(() => parseDaemonResult(withCheck("pass", "internal_error", "report_bug"))).toThrow(
            /passing check carries a failing reason/,
        );
        expect(() => parseDaemonResult(withCheck("fail", "healthy", null))).toThrow(
            /failing check carries a non-failing reason/,
        );
        // `warn` means degraded but usable, and `skip` means absent evidence, so neither status constrains the reason class.
        for (const status of ["warn", "skip"]) {
            const parsed = parseDaemonResult(withCheck(status, "internal_error", "report_bug"));
            expect(parsed.checks[0]?.status).toBe(status);
            const nonFailing = parseDaemonResult(withCheck(status, "healthy", null));
            expect(nonFailing.checks[0]?.reason).toBe("healthy");
        }
        expect(parseDaemonResult(withCheck("pass", "healthy", null)).checks[0]?.status).toBe(
            "pass",
        );
        expect(
            parseDaemonResult(withCheck("fail", "internal_error", "report_bug")).checks[0]?.status,
        ).toBe("fail");
    });

    test("rejects a successful restart carrying no effects at all", () => {
        // A successful restart requires `effects.start_committed: true`.
        expect(() =>
            parseDaemonResult(
                JSON.stringify(
                    validResult({
                        command: "restart",
                        ok: true,
                        state: "running",
                        reason: "started",
                        remediation: null,
                        readiness: null,
                        checks: [],
                        effects: null,
                    }),
                ),
            ),
        ).toThrow(/successful restart must carry its effects/);
        // A failed restart may omit `effects` because a killed transaction's outcome is unknown.
        // The policy reports `effects: null` rather than claiming that either operation committed.
        // nothing committed.
        const killed = parseDaemonResult(
            JSON.stringify(
                validResult({
                    command: "restart",
                    ok: false,
                    state: "wedged",
                    reason: "internal_error",
                    remediation: "report_bug",
                    readiness: null,
                    checks: [],
                    effects: null,
                }),
            ),
        );
        expect(killed.effects).toBeNull();
    });

    test("rejects a successful restart that committed no start", () => {
        // `ok: true` requires `effects.start_committed: true` because restart success is the successor start's outcome.
        // `ok: true` produces exit code 0.
        expect(() =>
            parseDaemonResult(
                JSON.stringify(
                    validResult({
                        command: "restart",
                        ok: true,
                        state: "running",
                        reason: "started",
                        remediation: null,
                        readiness: null,
                        checks: [],
                        effects: { stop_committed: true, start_committed: false },
                    }),
                ),
            ),
        ).toThrow(/successful restart must report a committed start/);
        // `ok: false` may coexist with `effects.start_committed: true`.
        // `effects.start_committed: true` records a committed effect, not a contradiction.
        const partial = parseDaemonResult(
            JSON.stringify(
                validResult({
                    command: "restart",
                    ok: false,
                    state: "wedged",
                    reason: "wedged",
                    remediation: "inspect_daemon_process",
                    readiness: null,
                    checks: [],
                    effects: { stop_committed: true, start_committed: true },
                }),
            ),
        );
        expect(partial.effects).toEqual({ stop_committed: true, start_committed: true });
    });

    test("rejects a remediation borrowed from another reason", () => {
        // State the exact invalid `state` and `reason` values.
        // Accepting the invalid pair would instruct an operator to free storage when the native payload is absent.
        expect(() =>
            parseDaemonResult(
                JSON.stringify(
                    validResult({
                        command: "start",
                        ok: false,
                        state: "stopped",
                        reason: "native_payload_missing",
                        remediation: "free_storage",
                        readiness: null,
                        checks: [],
                    }),
                ),
            ),
        ).toThrow(/remediation does not match its reason/);
        // A success carries no remediation at all.
        expect(() =>
            parseDaemonResult(
                JSON.stringify(
                    validResult({
                        command: "start",
                        ok: true,
                        state: "running",
                        reason: "started",
                        remediation: "wait_and_retry",
                        readiness: null,
                        checks: [],
                    }),
                ),
            ),
        ).toThrow(/remediation does not match its reason/);
    });

    // The advice beside a running daemon of another build names the restart. Behind a restart, or where no daemon runs, the
    // same reason is of a damaged package, which only a new install ends.
    test("a refusal for the build admits the restart as its remediation beside a running daemon alone", () => {
        const [reason, remediation] = ["native_payload_invalid", "run_daemon_restart"];
        const read = (command: string, state: string) => () =>
            parseDaemonResult(
                JSON.stringify(
                    validResult({
                        ...{ command, ok: false, state, reason, remediation, readiness: null },
                        effects:
                            command === "restart"
                                ? { stop_committed: false, start_committed: false }
                                : null,
                        checks: [
                            {
                                id: "artifact.current_generation",
                                status: "fail",
                                reason,
                                remediation,
                            },
                        ],
                    }),
                ),
            );
        for (const command of ["start", "status", "doctor"])
            expect(read(command, "running")().remediation).toBe(remediation);
        for (const [command, state] of [
            ["restart", "running"],
            ["restart", "stopped"],
            ["start", "stopped"],
        ] as const)
            expect(read(command, state)).toThrow(/remediation does not match its reason/);
    });

    test("a harness_unavailable check admits only its subreason remediations", () => {
        // Checks omit the subreason, so `harness_unavailable` permits only `null` or `restart_with_supported_harness`.
        const withCheck = (remediation: string | null) =>
            JSON.stringify(
                validResult({
                    command: "start",
                    ok: false,
                    state: "stopped",
                    reason: "harness_unavailable",
                    remediation: "restart_with_supported_harness",
                    readiness: null,
                    checks: [
                        {
                            id: "credentials.model_execution",
                            status: "fail",
                            reason: "harness_unavailable",
                            remediation,
                        },
                    ],
                }),
            );
        for (const legal of [null, "restart_with_supported_harness"]) {
            expect(parseDaemonResult(withCheck(legal)).checks[0]?.remediation).toBe(legal);
        }
        expect(() => parseDaemonResult(withCheck("free_storage"))).toThrow(
            /check remediation contradicts its reason/,
        );
    });

    test("rejects every malformed shape fail-closed", () => {
        const cases: Record<string, Record<string, unknown>> = {
            wrong_schema: validResult({ schema: "eidnara.daemon/v2" }),
            unknown_command: validResult({ command: "reload" }),
            unknown_state: validResult({ state: "paused" }),
            unknown_reason: validResult({ reason: "mystery" }),
            unknown_remediation: validResult({ remediation: "reboot" }),
            unavailable_without_no_data_dir: validResult({ state: "unavailable" }),
            ok_reason_mismatch: validResult({
                ok: false,
                reason: "healthy",
            }),
            state_reason_mismatch: validResult({
                state: "wedged",
            }),
            wrong_remediation_for_reason: validResult({
                ok: false,
                state: "stopped",
                reason: "not_running",
                remediation: "free_storage",
                readiness: null,
                checks: [],
            }),
            restart_without_effects: validResult({
                command: "restart",
                reason: "started",
            }),
            readiness_reason_mismatch: validResult({
                readiness: {
                    transport: { state: "ready", reason: "not_running" },
                },
            }),
            successful_result_with_failed_check: validResult({
                checks: [
                    {
                        id: "lifecycle.fences",
                        status: "fail",
                        reason: "wedged",
                        remediation: "inspect_daemon_process",
                    },
                ],
            }),
            effects_on_non_restart: validResult({
                effects: { stop_committed: true, start_committed: true },
            }),
            extra_top_level_field: validResult({ extra: 1 }),
            unknown_readiness_component: validResult({
                readiness: {
                    transport: { state: "ready", reason: "healthy" },
                    gpu: { state: "ready", reason: "healthy" },
                },
            }),
            readiness_state_outside_component_set: validResult({
                readiness: { storage: { state: "degraded", reason: "healthy" } },
            }),
            unknown_check_id: validResult({
                checks: [
                    { id: "custom.check", status: "pass", reason: "healthy", remediation: null },
                ],
            }),
            unsorted_checks: validResult({
                checks: [
                    {
                        id: "lifecycle.publication",
                        status: "pass",
                        reason: "healthy",
                        remediation: null,
                    },
                    {
                        id: "compatibility.daemon",
                        status: "pass",
                        reason: "healthy",
                        remediation: null,
                    },
                ],
            }),
            duplicate_checks: validResult({
                checks: [
                    {
                        id: "compatibility.daemon",
                        status: "pass",
                        reason: "healthy",
                        remediation: null,
                    },
                    {
                        id: "compatibility.daemon",
                        status: "pass",
                        reason: "healthy",
                        remediation: null,
                    },
                ],
            }),
            missing_versions_key: validResult({
                versions: {
                    release: "0.38.0",
                    proof: null,
                    daemon: null,
                    context: null,
                    local_embeddings: null,
                },
            }),
            non_boolean_ok: validResult({ ok: "yes" }),
            ok_true_with_failing_reason: validResult({ reason: "internal_error" }),
            ok_false_with_non_failing_reason: validResult({
                ok: false,
                state: "stopped",
                readiness: null,
                checks: [],
            }),
        };
        for (const [name, body] of Object.entries(cases)) {
            let rejected = false;
            try {
                parseDaemonResult(JSON.stringify(body));
            } catch (error) {
                rejected = error instanceof ContractViolation;
            }
            expect({ name, rejected }).toEqual({ name, rejected: true });
        }
    });

    test("rejects non-single-object output: empty, trailing bytes, arrays", () => {
        expect(() => parseDaemonResult("")).toThrow(ContractViolation);
        expect(() => parseDaemonResult("[]")).toThrow(ContractViolation);
        expect(() => parseDaemonResult(`${JSON.stringify(validResult())}{"second":1}`)).toThrow(
            ContractViolation,
        );
    });

    test("valid restart effects parse for failed restarts", () => {
        const restart = parseDaemonResult(
            JSON.stringify(
                validResult({
                    command: "restart",
                    ok: false,
                    state: "unavailable",
                    reason: "no_data_dir",
                    remediation: "set_data_directory",
                    readiness: null,
                    checks: [],
                    effects: { stop_committed: false, start_committed: false },
                }),
            ),
        );
        expect(restart.effects).toEqual({ stop_committed: false, start_committed: false });

        for (const outcome of [
            {
                state: "stopped",
                reason: "internal_error",
                remediation: "report_bug",
            },
            {
                state: "stopping",
                reason: "shutdown_timeout",
                remediation: "inspect_daemon_process",
            },
        ] as const) {
            const committedFailure = parseDaemonResult(
                JSON.stringify(
                    validResult({
                        command: "restart",
                        ok: false,
                        ...outcome,
                        readiness: null,
                        checks: [],
                        effects: { stop_committed: true, start_committed: true },
                    }),
                ),
            );
            expect(committedFailure.effects).toEqual({
                stop_committed: true,
                start_committed: true,
            });
        }
    });

    test("shutdown_timeout admits the running state the stop phase reports for an uncertain commit", () => {
        const withState = (state: string) =>
            JSON.stringify(
                validResult({
                    command: "stop",
                    ok: false,
                    state,
                    reason: "shutdown_timeout",
                    remediation: "inspect_daemon_process",
                    readiness: null,
                    checks: [],
                }),
            );
        for (const state of ["running", "stopping"]) {
            expect(parseDaemonResult(withState(state)).state).toBe(state);
        }
        expect(() => parseDaemonResult(withState("stopped"))).toThrow(
            /state contradicts the selected reason/,
        );
    });

    test("unavailable admits the reasons the binary pairs with an unresolved data root", () => {
        const withReason = (reason: string, remediation: string | null, state = "unavailable") =>
            JSON.stringify(
                validResult({
                    command: "start",
                    ok: false,
                    state,
                    reason,
                    remediation,
                    readiness: null,
                    checks: [],
                }),
            );
        for (const [reason, remediation] of [
            ["no_data_dir", "set_data_directory"],
            ["data_dir_too_long", "set_data_directory"],
            ["data_dir_insecure", "secure_data_directory"],
            ["harness_unavailable", "restart_with_supported_harness"],
            ["harness_unavailable", null],
            ["internal_error", "report_bug"],
        ] as const) {
            const parsed = parseDaemonResult(withReason(reason, remediation));
            expect(parsed.state).toBe("unavailable");
            expect(parsed.reason).toBe(reason);
            expect(parsed.remediation).toBe(remediation);
        }
        for (const [reason, remediation] of [
            ["data_dir_too_long", "set_data_directory"],
            ["data_dir_insecure", "secure_data_directory"],
        ] as const) {
            expect(() => parseDaemonResult(withReason(reason, remediation, "stopped"))).toThrow(
                /state contradicts the selected reason/,
            );
        }
        expect(() => parseDaemonResult(withReason("not_running", "run_daemon_start"))).toThrow(
            ContractViolation,
        );
        // This reason pins no state of its own, so the list of `unavailable` alone refuses it.
        expect(() =>
            parseDaemonResult(withReason("native_payload_missing", "install_native_payload")),
        ).toThrow(/unavailable is legal only with/);
    });

    test("a successful verdict must be one its command can produce", () => {
        const success = (command: string, state: string, reason: string) =>
            JSON.stringify(
                validResult({
                    command,
                    ok: true,
                    state,
                    reason,
                    remediation: null,
                    effects:
                        command === "restart"
                            ? { stop_committed: true, start_committed: true }
                            : null,
                    readiness: null,
                    checks: [],
                }),
            );
        const legal: ReadonlyArray<readonly [string, string, string]> = [
            ["start", "running", "started"],
            ["start", "running", "already_running"],
            ["restart", "running", "started"],
            ["stop", "stopped", "stopped"],
            ["stop", "stopped", "already_stopped"],
            ["status", "running", "healthy"],
            ["doctor", "running", "healthy"],
        ];
        for (const [command, state, reason] of legal) {
            const parsed = parseDaemonResult(success(command, state, reason));
            expect(parsed.command).toBe(command);
            expect(exitAgreesWithResult(0, parsed)).toBe(true);
        }
        const borrowed: ReadonlyArray<readonly [string, string, string]> = [
            ["stop", "running", "started"],
            ["stop", "running", "already_running"],
            ["start", "stopped", "stopped"],
            ["start", "running", "healthy"],
            ["restart", "running", "already_running"],
            ["status", "running", "started"],
            ["status", "stopped", "already_stopped"],
            ["doctor", "stopped", "stopped"],
        ];
        for (const [command, state, reason] of borrowed) {
            expect(() => parseDaemonResult(success(command, state, reason))).toThrow(
                /verdict its command cannot produce/,
            );
        }
    });

    test("versions.proof is current only from a successful start or restart", () => {
        const withProof = (
            command: string,
            ok: boolean,
            state: string,
            reason: string,
            proof: string | null,
        ) =>
            JSON.stringify(
                validResult({
                    command,
                    ok,
                    state,
                    reason,
                    remediation: ok ? null : "run_daemon_start",
                    effects:
                        command === "restart" && ok
                            ? { stop_committed: true, start_committed: true }
                            : null,
                    readiness: null,
                    checks: [],
                    versions: {
                        release: "0.1.0",
                        proof,
                        daemon: "eidnara-host/0.1.0",
                        context: "0.1.0",
                        local_embeddings: "0.1.0",
                        model_execution: "0.1.0",
                    },
                }),
            );
        for (const [command, reason] of [
            ["start", "started"],
            ["start", "already_running"],
            ["restart", "started"],
        ] as const) {
            const parsed = parseDaemonResult(
                withProof(command, true, "running", reason, "current"),
            );
            expect(parsed.versions.proof).toBe("current");
            expect(
                parseDaemonResult(withProof(command, true, "running", reason, null)).versions.proof,
            ).toBeNull();
        }
        expect(() =>
            parseDaemonResult(withProof("status", true, "running", "healthy", "current")),
        ).toThrow(/cannot authenticate/);
        expect(() =>
            parseDaemonResult(withProof("stop", true, "stopped", "stopped", "current")),
        ).toThrow(/cannot authenticate/);
        expect(() =>
            parseDaemonResult(withProof("start", false, "stopped", "not_running", "current")),
        ).toThrow(/cannot authenticate/);
        expect(() =>
            parseDaemonResult(withProof("start", true, "running", "started", "stale")),
        ).toThrow(/outside its closed literal/);
        expect(
            parseDaemonResult(withProof("status", true, "running", "healthy", null)).versions.proof,
        ).toBeNull();
    });

    test("schema violations never echo oversized native text", () => {
        const long = validResult({ reason: "x".repeat(10_000) });
        try {
            parseDaemonResult(JSON.stringify(long));
            throw new Error("expected rejection");
        } catch (error) {
            expect(error).toBeInstanceOf(ContractViolation);
            expect((error as Error).message.length).toBeLessThan(300);
        }
    });

    test("versions.daemon is bounded by the authentication frame, not the generic string cap", () => {
        // The widest `ServerProof` frame with an empty `daemon_ver` is 385 bytes, so 3711 ASCII bytes fit a 4096-byte frame and 3712 do not.
        const withDaemon = (daemon: string | null) =>
            JSON.stringify(
                validResult({
                    command: "status",
                    ok: false,
                    state: "running",
                    reason: "incompatible_daemon",
                    remediation: "align_versions",
                    readiness: null,
                    checks: [],
                    versions: {
                        release: "0.1.0",
                        proof: null,
                        daemon,
                        context: "0.1.0",
                        local_embeddings: "0.1.0",
                        model_execution: "0.1.0",
                    },
                }),
            );
        const prefix = "eidnara-host/";
        const fits = prefix + "9".repeat(3711 - prefix.length);
        const overflows = prefix + "9".repeat(3712 - prefix.length);
        const parsed = parseDaemonResult(withDaemon(fits));
        expect(parsed.reason).toBe("incompatible_daemon");
        expect(parsed.versions.daemon).toBe(fits);
        expect(() => parseDaemonResult(withDaemon(overflows))).toThrow(
            /does not fit the authentication frame/,
        );
        // Escaped quotes consume two bytes each in the authentication frame.
        const escaped = `${prefix}${'"'.repeat(1856)}`;
        expect(() => parseDaemonResult(withDaemon(escaped))).toThrow(
            /does not fit the authentication frame/,
        );
        expect(() => parseDaemonResult(withDaemon(""))).toThrow(
            /does not fit the authentication frame/,
        );
        expect(parseDaemonResult(withDaemon(null)).versions.daemon).toBeNull();
    });
});

describe("exit/result agreement", () => {
    test("exit 0 requires ok:true, exit 1 requires ok:false, others disagree", () => {
        const okResult = parseDaemonResult(JSON.stringify(validResult()));
        const failResult = parseDaemonResult(
            JSON.stringify(
                validResult({
                    ok: false,
                    state: "stopped",
                    reason: "not_running",
                    remediation: "run_daemon_start",
                    readiness: null,
                    checks: [],
                }),
            ),
        );
        expect(exitAgreesWithResult(0, okResult)).toBe(true);
        expect(exitAgreesWithResult(1, okResult)).toBe(false);
        expect(exitAgreesWithResult(0, failResult)).toBe(false);
        expect(exitAgreesWithResult(1, failResult)).toBe(true);
        expect(exitAgreesWithResult(2, okResult)).toBe(false);
    });
});

describe("reason vocabulary pins", () => {
    test("remediation and precedence mirror the generated contract exactly", () => {
        hostRelease.cli.reasons.failing_by_precedence.forEach((entry, index) => {
            expect(reasonPrecedence(entry.id)).toBe(index + 1);
            expect(remediationForReason(entry.id)).toBe(entry.remediation ?? null);
        });
        const warnRemediations: Record<string, string> = hostRelease.cli.reasons.warn_remediations;
        for (const reason of hostRelease.cli.reasons.non_failing) {
            expect(reasonPrecedence(reason)).toBeNull();
            expect(remediationForReason(reason)).toBe(warnRemediations[reason] ?? null);
        }
        expect(remediationForReason("kernel_lagging")).toBe("inspect_kernel_projector");
        expect(remediationForReason("kernel_capacity_warn")).toBe("inspect_storage");
        expect(remediationForReason("no_required_consumer")).toBeNull();
    });

    test("harness subreason remediation is closed and unknown values fail", () => {
        expect(harnessRemediationFor("provider_unsupported")).toBeNull();
        expect(harnessRemediationFor("auth_mechanism_unsupported")).toBeNull();
        expect(harnessRemediationFor("descriptor_absent")).toBe("restart_with_supported_harness");
        // No harness is at fault here, and the notice of a route's differences has the steps.
        expect(harnessRemediationFor("credential_snapshot_mismatch")).toBeNull();
        expect(() => harnessRemediationFor("novel_reason")).toThrow(ContractViolation);
    });
});

describe("pre-native root classifier", () => {
    function tempRoot(): string {
        // The classifier walks every ancestor without following links, so the temp root must not sit behind one.
        return mkdtempSync(path.join(realpathSync(os.tmpdir()), "eidnara-lifecycle-classifier-"));
    }

    test("definitely absent coordination and managed roots classify stopped", () => {
        const root = tempRoot();
        try {
            const classification = classifyPreNativeRoots(root);
            expect(classification).toEqual({ kind: "absent" });
            expect(preNativeState(classification)).toBe("stopped");
            expect(probeFallbackVerdict(classification)).toEqual({
                state: "stopped",
                reason: "not_running",
            });
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("residual coordination evidence is wedged / native_probe_unavailable", () => {
        const root = tempRoot();
        try {
            mkdirSync(path.join(root, ".eidnara-coordination"));
            const classification = classifyPreNativeRoots(root);
            expect(classification).toEqual({ kind: "residual" });
            expect(preNativeState(classification)).toBe("wedged");
            expect(probeFallbackVerdict(classification)).toEqual({
                state: "wedged",
                reason: "native_probe_unavailable",
            });
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a residual daemon runtime directory alone is also wedged", () => {
        const root = tempRoot();
        try {
            mkdirSync(path.join(root, "eidnara", "run"), { recursive: true });
            expect(classifyPreNativeRoots(root).kind).toBe("residual");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("the shared eidnara subtree alone is not daemon residue", () => {
        const root = tempRoot();
        try {
            // `data-path.ts` creates the application SQLite store on every installation, so the store's presence does not imply that a daemon ran.
            // The application SQLite store's presence does not imply that a daemon ran.
            mkdirSync(path.join(root, "eidnara", "context"), { recursive: true });
            const classification = classifyPreNativeRoots(root);
            expect(classification).toEqual({ kind: "absent" });
            expect(preNativeState(classification)).toBe("stopped");
            expect(probeFallbackVerdict(classification)).toEqual({
                state: "stopped",
                reason: "not_running",
            });
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a symlinked root is a hazard, never stopped", () => {
        const root = tempRoot();
        try {
            const target = path.join(root, "elsewhere");
            mkdirSync(target);
            mkdirSync(path.join(root, "eidnara"));
            symlinkSync(target, path.join(root, "eidnara", "run"));
            const classification = classifyPreNativeRoots(root);
            expect(classification).toEqual({ kind: "hazard", hazard: "symlink" });
            expect(probeFallbackVerdict(classification)).toEqual({
                state: "wedged",
                reason: "native_probe_unavailable",
            });
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a regular file at the root or on any traversed path is a hazard, never stopped", () => {
        const root = tempRoot();
        try {
            const fileRoot = path.join(root, "data-root");
            writeFileSync(fileRoot, "not a directory");
            expect(classifyPreNativeRoots(fileRoot)).toEqual({ kind: "hazard", hazard: "special" });
            expect(probeFallbackVerdict(classifyPreNativeRoots(fileRoot))).toEqual({
                state: "wedged",
                reason: "native_probe_unavailable",
            });
            writeFileSync(path.join(root, "eidnara"), "not a directory");
            expect(classifyPreNativeRoots(root)).toEqual({ kind: "hazard", hazard: "special" });
            rmSync(path.join(root, "eidnara"));
            writeFileSync(path.join(root, ".eidnara-coordination"), "not a directory");
            expect(classifyPreNativeRoots(root)).toEqual({ kind: "hazard", hazard: "special" });
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a symlinked ancestor is a hazard even when its target lacks the leaf", () => {
        const root = tempRoot();
        try {
            const emptyTarget = path.join(root, "empty-target");
            mkdirSync(emptyTarget);
            const linkedRoot = path.join(root, "linked-root");
            symlinkSync(emptyTarget, linkedRoot);
            expect(classifyPreNativeRoots(linkedRoot)).toEqual({
                kind: "hazard",
                hazard: "symlink",
            });
            const dataRoot = path.join(root, "data-root");
            mkdirSync(dataRoot);
            symlinkSync(emptyTarget, path.join(dataRoot, "eidnara"));
            expect(classifyPreNativeRoots(dataRoot)).toEqual({
                kind: "hazard",
                hazard: "symlink",
            });
            const residueTarget = path.join(root, "residue-target");
            mkdirSync(path.join(residueTarget, "run"), { recursive: true });
            rmSync(path.join(dataRoot, "eidnara"));
            symlinkSync(residueTarget, path.join(dataRoot, "eidnara"));
            expect(classifyPreNativeRoots(dataRoot)).toEqual({
                kind: "hazard",
                hazard: "symlink",
            });
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a symlink above the data root is a hazard even when the root itself is a real directory", () => {
        const root = tempRoot();
        try {
            mkdirSync(path.join(root, "real", "data"), { recursive: true });
            symlinkSync(path.join(root, "real"), path.join(root, "link"));
            expect(classifyPreNativeRoots(path.join(root, "real", "data"))).toEqual({
                kind: "absent",
            });
            expect(classifyPreNativeRoots(path.join(root, "link", "data"))).toEqual({
                kind: "hazard",
                hazard: "symlink",
            });
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a group- or world-writable ancestor is a hazard unless it is sticky", () => {
        const root = tempRoot();
        try {
            const dataRoot = path.join(root, "data-root");
            mkdirSync(dataRoot, { mode: 0o777 });
            chmodSync(dataRoot, 0o777);
            expect(classifyPreNativeRoots(dataRoot)).toEqual({
                kind: "hazard",
                hazard: "unsafe_ancestor",
            });
            // Bun's `chmodSync` masks the sticky bit, so the positive control sets it through chmod(1).
            execFileSync("chmod", ["1777", dataRoot]);
            expect(lstatSync(dataRoot).mode & 0o1000).not.toBe(0);
            expect(classifyPreNativeRoots(dataRoot)).toEqual({ kind: "absent" });
            chmodSync(dataRoot, 0o755);
            mkdirSync(path.join(dataRoot, "eidnara"), { mode: 0o775 });
            chmodSync(path.join(dataRoot, "eidnara"), 0o775);
            expect(classifyPreNativeRoots(dataRoot)).toEqual({
                kind: "hazard",
                hazard: "unsafe_ancestor",
            });
            chmodSync(path.join(dataRoot, "eidnara"), 0o755);
            expect(classifyPreNativeRoots(dataRoot)).toEqual({ kind: "absent" });
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a group-writable data root is a hazard but for a user with a private group", () => {
        const root = tempRoot();
        try {
            const dataRoot = path.join(root, "data-root");
            mkdirSync(dataRoot);
            chmodSync(dataRoot, 0o775);
            // The ids of the account that runs the test decide which answer is right.
            const uid = process.geteuid?.();
            const privateGroup =
                uid !== 0 &&
                uid !== 65_534 &&
                uid === process.getegid?.() &&
                uid === lstatSync(dataRoot).gid;
            expect(classifyPreNativeRoots(dataRoot)).toEqual(
                privateGroup ? { kind: "absent" } : { kind: "hazard", hazard: "unsafe_ancestor" },
            );
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a parent component in the data root is a hazard before any path is probed", () => {
        const root = tempRoot();
        try {
            const withParent = `${root}${path.sep}..${path.sep}${path.basename(root)}`;
            expect(classifyPreNativeRoots(withParent)).toEqual({
                kind: "hazard",
                hazard: "parent_component",
            });
            expect(classifyPreNativeRoots(root)).toEqual({ kind: "absent" });
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("an access error is a hazard and never authorizes mutation", () => {
        if (process.getuid?.() === 0) return;
        const root = tempRoot();
        const guarded = path.join(root, "guarded");
        mkdirSync(guarded);
        mkdirSync(path.join(guarded, ".eidnara-coordination"));
        chmodSync(guarded, 0o000);
        try {
            expect(classifyPreNativeRoots(guarded)).toEqual({
                kind: "hazard",
                hazard: "access_error",
            });
        } finally {
            chmodSync(guarded, 0o700);
            rmSync(root, { recursive: true, force: true });
        }
    });
});
