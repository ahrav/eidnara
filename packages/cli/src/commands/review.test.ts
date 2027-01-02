import { afterEach, describe, expect, test } from "bun:test";
import { execFileSync } from "node:child_process";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    realpathSync,
    renameSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join, relative } from "node:path";
import reviewedByTheDaemon from "@eidnara/opencode/config/__fixtures__/refused-files-the-daemon-reviews-by.json";
import { HostCallError } from "@eidnara/opencode/shared/host-client";
import { WIRE_DIGEST } from "@eidnara/opencode/shared/host-lifecycle/compatibility";
import { OTHER_INSTALL_REMEDY } from "@eidnara/opencode/shared/host-lifecycle/start-notice";
import {
    defaultResolveProjectRoot,
    defaultUserConfigFile,
    parseReviewArgs,
    type ReviewCommandDependencies,
    type ReviewConnection,
    runReviewCommand,
} from "./review";
import { decodeReviewStatus, STATUS_COUNTERS } from "./review-wire";

const HEX = "a".repeat(64);
const HEX_B = "b".repeat(64);

/** A page exactly filling `limit`, whose `next` is its last identity as the wire contract requires. */
function fullPage(limit: number): { page: Record<string, unknown>; next: string } {
    const items = Array.from({ length: limit }, (_, i) => ({
        causal_identity: `${"c".repeat(60)}${i.toString(16).padStart(4, "0")}`,
        generation: i,
        outcome: "complete",
        selected: true,
    }));
    const next = items[items.length - 1].causal_identity;
    return { page: { kind: "page", items, next }, next };
}
const ENV = { HOME: "/home/reviewer" };
const DAEMON_ID = Uint8Array.of(7);

interface Recorded {
    connected: string[];
    routeOpens: unknown[][];
    fences: unknown[];
    requests: unknown[];
    requestOptions: unknown[];
    closes: number;
    stdout: string[];
    stderr: string[];
}

function harness(
    answers: {
        catalog?: unknown[];
        status?: { health: "ok" | "degraded" | "failing"; metrics: Record<string, unknown> };
        respond?: (body: Record<string, unknown>) => unknown;
        connect?: () => Promise<ReviewConnection>;
        userConfigFile?: string;
        cwd?: string;
    } = {},
): { deps: ReviewCommandDependencies; recorded: Recorded } {
    const recorded: Recorded = {
        connected: [],
        routeOpens: [],
        fences: [],
        requests: [],
        requestOptions: [],
        closes: 0,
        stdout: [],
        stderr: [],
    };
    const connection: ReviewConnection = {
        authenticated: { daemonVer: "test", daemonId: DAEMON_ID, proof: "current" },
        catalogList: async (options) => {
            recorded.fences.push(options?.expectedDaemonId);
            return (answers.catalog ?? [
                { module_id: "context", module_version: "1", roles: [], control_ops: [] },
            ]) as never;
        },
        hostStatus: async (options) => {
            recorded.fences.push(options?.expectedDaemonId);
            return {
                wireDigest: WIRE_DIGEST,
                ...(answers.status ?? { health: "ok", metrics: { components: {} } }),
            };
        },
        routeOpen: async (...args) => {
            recorded.routeOpens.push(args);
            return { channel: 7, epoch: 1 } as never;
        },
        request: async (_handle, body, options) => {
            recorded.requests.push(body);
            recorded.requestOptions.push(options);
            const respond = answers.respond ?? (() => ({ kind: "page", items: [], next: null }));
            return respond(body as Record<string, unknown>);
        },
        closeAsync: async () => {
            recorded.closes += 1;
        },
    };
    const deps: ReviewCommandDependencies = {
        connect:
            answers.connect ??
            (async (file) => {
                recorded.connected.push(file);
                return connection;
            }),
        resolveProjectRoot: (path) => `${path}/real`,
        cwd: () => answers.cwd ?? "/work/project",
        userConfigFile: () => answers.userConfigFile,
        env: ENV,
        stdout: (line) => recorded.stdout.push(line),
        stderr: (line) => recorded.stderr.push(line),
    };
    return { deps, recorded };
}

function statusMetrics(memoryReviewer?: Record<string, unknown>): Record<string, unknown> {
    return {
        components: {
            context: {
                status: "ok",
                metrics: {
                    storage_state: "ready",
                    ...(memoryReviewer === undefined ? {} : { memory_reviewer: memoryReviewer }),
                },
            },
        },
    };
}

function selectedBody(): Record<string, unknown> {
    return {
        kind: "proposal",
        causal_identity: HEX,
        reference: {
            database_incarnation_id: "inc-1",
            candidate_id: "cand-1",
            payload_digest: HEX_B,
        },
        proposal: {
            action: "revise",
            target: {
                kind: "memory",
                object_id: "mem-1",
                source_revision: 3,
                known_as_of: 9007199254740993n,
                commit_token: -5,
            },
            new_text: "the workspace builds with bun\u001b[2K\nsecond line",
            support: [{ evidence_id: "ev-1", span: { alias: "s1", start: 0, end: 12 } }],
            contradictions: [],
            limitations: ["only the subject was read"],
            uncertainty: "medium",
            manifest: { manifest_id: "manifest-1", digest: HEX_B },
            policy_dependencies: { question_template: "extracted_facts", disclosed_inputs: [] },
        },
        review_expires_at: 1_700_000_000_000,
    };
}

describe("parseReviewArgs", () => {
    test("defaults and bounds", () => {
        expect(parseReviewArgs(["list"])).toEqual({
            command: "list",
            project: null,
            limit: 16,
            after: null,
            json: false,
        });
        expect(
            parseReviewArgs(["list", "--project", "/p", "--limit", "64", "--after", HEX, "--json"]),
        ).toEqual({
            command: "list",
            project: "/p",
            limit: 64,
            after: HEX,
            json: true,
        });
        expect(parseReviewArgs(["show", HEX, "--json"])).toEqual({
            command: "show",
            project: null,
            causalIdentity: HEX,
            json: true,
        });
        expect(parseReviewArgs(["status", "--json"])).toEqual({ command: "status", json: true });
        expect(parseReviewArgs(["outcome", "mem-1", "--project", "/p"])).toEqual({
            command: "outcome",
            project: "/p",
            objectId: "mem-1",
            json: false,
        });
        for (const bad of [
            ["list", "--limit", "0"],
            ["list", "--limit", "65"],
            ["list", "--limit", "1.5"],
            ["list", "--after", "not-hex"],
            ["list", "--bogus"],
            ["list", "extra"],
            ["show"],
            ["show", "nothex"],
            ["show", HEX, HEX],
            ["status", "--project", "/p"],
            ["status", "--limit", "1"],
            ["show", HEX, "--after", HEX],
            ["outcome"],
            ["outcome", "a", "b"],
            ["outcome", "x".repeat(513)],
            ["outcome", "mem-1", "--limit", "1"],
            ["nonsense"],
        ]) {
            expect(typeof parseReviewArgs(bad)).toBe("string");
        }
    });
});

describe("review list", () => {
    test("binds the realpath of --project or cwd under the cli harness with a fresh session and no ambient identity, sends one explicit page request, and closes the connection", async () => {
        const { deps, recorded } = harness({
            respond: () => ({
                kind: "page",
                items: [
                    { causal_identity: HEX, generation: 1, outcome: "complete", selected: true },
                    {
                        causal_identity: HEX_B,
                        generation: 9007199254740993n,
                        outcome: "abstained",
                        reason: "owner_sensitive",
                        selected: false,
                    },
                ],
                next: HEX_B,
            }),
        });
        expect(await runReviewCommand(["list", "--project", "/p", "--limit", "2"], deps)).toBe(0);
        expect(recorded.connected).toEqual([
            "/home/reviewer/.local/share/eidnara/run/connection.json",
        ]);
        const [target, identity, options] = recorded.routeOpens[0] as [
            { kind: string; module_id: string },
            { project_root: string; harness: string; session: string },
            unknown,
        ];
        expect(target).toEqual({ kind: "tool_provider", module_id: "context" });
        expect(identity.project_root).toBe("/p/real");
        expect(identity.harness).toBe("cli");
        expect(identity.session).toMatch(/^eidnara-review:[0-9a-f-]{36}$/);
        expect(options).toEqual({ expectedDaemonId: DAEMON_ID, consumerIdentity: null });
        expect(recorded.fences).toEqual([DAEMON_ID, DAEMON_ID]);
        expect(recorded.requests).toEqual([
            {
                session_id: identity.session,
                project_root: "/p/real",
                method: "review.list",
                limit: 2,
                after: null,
            },
        ]);
        expect(recorded.requestOptions).toEqual([{ exactIntegers: true }]);
        expect(recorded.closes).toBe(1);
        const text = recorded.stdout.join("\n");
        expect(text).toContain("Project: /p/real");
        expect(text).toContain(`${HEX} gen 1 complete selected`);
        expect(text).toContain(`${HEX_B} gen 9007199254740993 abstained (owner_sensitive)`);
        expect(text).toContain(
            `Next page: eidnara review list --project /p/real --limit 2 --after ${HEX_B}`,
        );

        const cwd = harness();
        expect(await runReviewCommand(["list"], cwd.deps)).toBe(0);
        expect(
            (cwd.recorded.routeOpens[0] as [unknown, { project_root: string }])[1].project_root,
        ).toBe("/work/project/real");
        expect(cwd.recorded.stdout.join("\n")).toContain("No completed outcomes on this page.");
        expect(cwd.recorded.stdout.join("\n")).toContain("End of walk.");
    });

    test("an empty page says where a rule that a session review replaced is shown", async () => {
        const page = [
            "Project: /work/project/real",
            "No completed outcomes on this page. A rule that a session review replaced is not listed here: `/eidnara-memory-mark list` shows it with what replaced it.",
            "End of walk. Outcomes completing behind the cursor appear on a fresh walk.",
        ].join("\n");
        const { deps, recorded } = harness();
        expect(await runReviewCommand(["list"], deps)).toBe(0);
        expect(recorded.stdout).toEqual([page]);
        expect(recorded.requests).toHaveLength(1);
        // An empty page behind a cursor reads the same.
        const later = harness();
        expect(await runReviewCommand(["list", "--after", HEX], later.deps)).toBe(0);
        expect(later.recorded.stdout).toEqual([page]);
        // Under --json the page holds the members that it held before, and no sentence.
        const json = harness();
        expect(await runReviewCommand(["list", "--json"], json.deps)).toBe(0);
        expect(json.recorded.stdout).toEqual([
            '{"kind":"page","project_root":"/work/project/real","items":[],"next":null}',
        ]);
    });

    test("the last page says nothing of that where it holds an outcome", async () => {
        const item = { causal_identity: HEX, generation: 1, outcome: "complete", selected: true };
        const { deps, recorded } = harness({
            respond: () => ({ kind: "page", items: [item], next: null }),
        });
        expect(await runReviewCommand(["list"], deps)).toBe(0);
        expect(recorded.stdout).toEqual([
            [
                "Project: /work/project/real",
                `${HEX} gen 1 complete selected`,
                "End of walk. Outcomes completing behind the cursor appear on a fresh walk.",
            ].join("\n"),
        ]);
    });

    test("the next-page command carries the bound root and a non-default limit so it reruns from any directory", async () => {
        const five = fullPage(5);
        const quoted = harness({ respond: () => five.page });
        expect(
            await runReviewCommand(
                ["list", "--project", "/space d/it's", "--limit", "5"],
                quoted.deps,
            ),
        ).toBe(0);
        expect(quoted.recorded.stdout[0]).toContain(
            `Next page: eidnara review list --project '/space d/it'\\''s/real' --limit 5 --after ${five.next}`,
        );
        const sixteen = fullPage(16);
        const cwd = harness({ respond: () => sixteen.page });
        expect(await runReviewCommand(["list"], cwd.deps)).toBe(0);
        expect(cwd.recorded.stdout[0]).toContain(
            `Next page: eidnara review list --project /work/project/real --after ${sixteen.next}`,
        );
        expect(cwd.recorded.stdout[0]).not.toContain("--limit");
        const long = harness({ respond: () => sixteen.page });
        const deep = `/${"segment/".repeat(40)}leaf`;
        expect(await runReviewCommand(["list", "--project", deep], long.deps)).toBe(0);
        expect(long.recorded.stdout[0]).toContain(`--project ${deep}/real --after`);
    });

    test("a root that printable rendering would alter is never offered as a runnable command", async () => {
        const { page, next } = fullPage(16);
        for (const root of ["/two  spaces", "/tab\tbed", "/new\nline", "/esc\u001b[2K"]) {
            const { deps, recorded } = harness({ respond: () => page });
            expect(await runReviewCommand(["list", "--project", root], deps)).toBe(0);
            const text = recorded.stdout[0];
            expect(text).toContain(`Next page: rerun this command with --after ${next}`);
            expect(text).not.toContain("eidnara review list --project");
        }
    });

    test("an exact-full page yields a cursor whose follow-up may be empty, and nothing walks it automatically", async () => {
        const pages = new Map<string | null, unknown>([
            [
                null,
                {
                    kind: "page",
                    items: [
                        {
                            causal_identity: HEX,
                            generation: 1,
                            outcome: "complete",
                            selected: true,
                        },
                        {
                            causal_identity: HEX_B,
                            generation: 2,
                            outcome: "failed",
                            selected: false,
                        },
                    ],
                    next: HEX_B,
                },
            ],
            [HEX_B, { kind: "page", items: [], next: null }],
        ]);
        const first = harness({ respond: (body) => pages.get(body.after as string | null) });
        expect(await runReviewCommand(["list", "--limit", "2"], first.deps)).toBe(0);
        expect(first.recorded.requests).toHaveLength(1);
        expect(first.recorded.stdout[0]).toContain(
            `Next page: eidnara review list --project /work/project/real --limit 2 --after ${HEX_B}`,
        );
        const second = harness({ respond: (body) => pages.get(body.after as string | null) });
        expect(
            await runReviewCommand(["list", "--limit", "2", "--after", HEX_B], second.deps),
        ).toBe(0);
        expect(second.recorded.requests).toEqual([
            expect.objectContaining({ after: HEX_B, limit: 2 }),
        ]);
        expect(second.recorded.stdout[0]).toContain("No completed outcomes on this page.");
        expect(second.recorded.stdout[0]).toContain("End of walk.");
    });

    test("--json carries exact integers as number tokens and an explicit continuation", async () => {
        const { deps, recorded } = harness({
            respond: (body) => ({
                kind: "page",
                items: [
                    {
                        causal_identity: HEX_B,
                        generation: 18446744073709551615n,
                        outcome: "expired",
                        selected: false,
                    },
                ],
                next: body.after === HEX ? null : HEX_B,
            }),
        });
        expect(
            await runReviewCommand(["list", "--json", "--limit", "2", "--after", HEX], deps),
        ).toBe(0);
        expect(recorded.requests[0]).toMatchObject({ limit: 2, after: HEX });
        expect(recorded.stdout[0]).toBe(
            `{"kind":"page","project_root":"/work/project/real","items":[{"causal_identity":"${HEX_B}","generation":18446744073709551615,"outcome":"expired","selected":false}],"next":null}`,
        );
    });

    test("terminals, kernel states, and malformed pages refuse without success output and still close", async () => {
        const cases: [unknown, string, string][] = [
            [
                { kind: "terminal", terminal: "disabled" },
                "Review access is disabled: no review store is installed, or this bound root has no active MODULE memories authority, including no authority-route binding, or memory is off for this project. The daemon does not identify which cause applies.",
                '{"kind":"terminal","terminal":"disabled"}',
            ],
            [
                { kind: "terminal", terminal: "store_unavailable" },
                "The review store could not be read.",
                '{"kind":"terminal","terminal":"store_unavailable"}',
            ],
            [
                { state: { kind: "invalid", reason: "project_mismatch" } },
                "Kernel state: invalid:project_mismatch",
                '{"kind":"state","state":{"kind":"invalid","reason":"project_mismatch"}}',
            ],
            [
                { state: { kind: "unavailable", reason: "store_starting" } },
                "Kernel state: unavailable:store_starting",
                '{"kind":"state","state":{"kind":"unavailable","reason":"store_starting"}}',
            ],
            [
                { state: { kind: "weird" } },
                "Kernel state: invalid:unrecognized_state",
                '{"kind":"state","state":{"kind":"invalid","reason":"unrecognized_state"}}',
            ],
            [
                { kind: "terminal", terminal: "not_selected" },
                "The response could not be validated: terminal is not in the protocol vocabulary.",
                '{"kind":"malformed","detail":"terminal is not in the protocol vocabulary"}',
            ],
            [
                {
                    kind: "page",
                    items: [
                        {
                            causal_identity: HEX,
                            generation: 1,
                            outcome: "complete",
                            selected: true,
                            reason: "secret",
                        },
                    ],
                    next: null,
                },
                "The response could not be validated: reason is present on a non-abstained item.",
                '{"kind":"malformed","detail":"reason is present on a non-abstained item"}',
            ],
            [
                {
                    kind: "page",
                    items: [
                        {
                            causal_identity: HEX,
                            generation: -1,
                            outcome: "complete",
                            selected: true,
                        },
                    ],
                    next: null,
                },
                "The response could not be validated: item generation is not a u64.",
                '{"kind":"malformed","detail":"item generation is not a u64"}',
            ],
            [
                {
                    kind: "page",
                    items: Array.from({ length: 65 }, () => ({
                        causal_identity: HEX,
                        generation: 1,
                        outcome: "complete",
                        selected: true,
                    })),
                    next: null,
                },
                "The response could not be validated: items exceed the requested page.",
                '{"kind":"malformed","detail":"items exceed the requested page"}',
            ],
            [
                {
                    kind: "page",
                    items: [
                        {
                            causal_identity: HEX_B,
                            generation: 1,
                            outcome: "complete",
                            selected: true,
                        },
                        { causal_identity: HEX, generation: 2, outcome: "failed", selected: false },
                    ],
                    next: null,
                },
                "The response could not be validated: items are not ordered after the cursor.",
                '{"kind":"malformed","detail":"items are not ordered after the cursor"}',
            ],
            [
                {
                    kind: "page",
                    items: [
                        { causal_identity: HEX, generation: 1, outcome: "failed", selected: true },
                    ],
                    next: null,
                },
                "The response could not be validated: item selected disagrees with its outcome.",
                '{"kind":"malformed","detail":"item selected disagrees with its outcome"}',
            ],
            [
                // A cursor on a page short of the requested 16 would skip outcomes.
                {
                    kind: "page",
                    items: [
                        {
                            causal_identity: HEX,
                            generation: 1,
                            outcome: "complete",
                            selected: true,
                        },
                    ],
                    next: HEX,
                },
                "The response could not be validated: next does not follow the page.",
                '{"kind":"malformed","detail":"next does not follow the page"}',
            ],
            [
                // A full page without its cursor would end the walk early.
                { ...fullPage(16).page, next: null },
                "The response could not be validated: next does not follow the page.",
                '{"kind":"malformed","detail":"next does not follow the page"}',
            ],
            [
                "nope",
                "The response could not be validated: response is not an object.",
                '{"kind":"malformed","detail":"response is not an object"}',
            ],
        ];
        for (const [raw, text, json] of cases) {
            const plain = harness({ respond: () => raw });
            expect(await runReviewCommand(["list"], plain.deps)).toBe(1);
            expect(plain.recorded.stdout).toEqual([text]);
            expect(plain.recorded.closes).toBe(1);
            const machine = harness({ respond: () => raw });
            expect(await runReviewCommand(["list", "--json"], machine.deps)).toBe(1);
            expect(machine.recorded.stdout).toEqual([json]);
        }
    });
});

describe("review list vocabulary", () => {
    test("every outcome and every abstention reason renders as itself", async () => {
        const outcomes = ["complete", "abstained", "failed", "cancelled", "unknown", "expired"];
        const reasons = [
            "owner_sensitive",
            "wrong_scope",
            "secret",
            "expectation_changed",
            "undisclosed_citation",
            "partial_disclosure",
            "model_declined",
            "budget_exhausted",
            "invalid_proposal",
        ];
        const items = [
            ...outcomes
                .filter((o) => o !== "abstained")
                .map((outcome, i) => ({
                    causal_identity: `${"a".repeat(62)}${i.toString(16).padStart(2, "0")}`,
                    generation: i,
                    outcome,
                    selected: outcome === "complete",
                })),
            ...reasons.map((reason, i) => ({
                causal_identity: `${"b".repeat(62)}${i.toString(16).padStart(2, "0")}`,
                generation: 100 + i,
                outcome: "abstained",
                reason,
                selected: false,
            })),
        ];
        const { deps, recorded } = harness({
            respond: () => ({ kind: "page", items, next: null }),
        });
        expect(await runReviewCommand(["list"], deps)).toBe(0);
        const text = recorded.stdout[0];
        for (const outcome of outcomes.filter((o) => o !== "abstained"))
            expect(text).toContain(` ${outcome}`);
        for (const reason of reasons) expect(text).toContain(`abstained (${reason})`);
        const unknownOutcome = harness({
            respond: () => ({
                kind: "page",
                items: [
                    { causal_identity: HEX, generation: 1, outcome: "accepted", selected: true },
                ],
                next: null,
            }),
        });
        expect(await runReviewCommand(["list"], unknownOutcome.deps)).toBe(1);
        expect(unknownOutcome.recorded.stdout[0]).toBe(
            "The response could not be validated: item outcome is not in the protocol vocabulary.",
        );
        const unknownReason = harness({
            respond: () => ({
                kind: "page",
                items: [
                    {
                        causal_identity: HEX,
                        generation: 1,
                        outcome: "abstained",
                        reason: "tired",
                        selected: false,
                    },
                ],
                next: null,
            }),
        });
        expect(await runReviewCommand(["list"], unknownReason.deps)).toBe(1);
        expect(unknownReason.recorded.stdout[0]).toBe(
            "The response could not be validated: abstained item reason is not recognized.",
        );
    });
});

describe("review show", () => {
    test("support and contradictions are each bounded at 256 references, not together", async () => {
        const references = (prefix: string) =>
            Array.from({ length: 256 }, (_, i) => ({ evidence_id: `${prefix}-${i}` }));
        const { deps, recorded } = harness({
            respond: () => {
                const body = selectedBody();
                const proposal = body.proposal as Record<string, unknown>;
                proposal.support = references("s");
                proposal.contradictions = references("c");
                return body;
            },
        });
        expect(await runReviewCommand(["show", HEX], deps)).toBe(0);
        expect(recorded.stdout[0]).toContain("  s-255");
        expect(recorded.stdout[0]).toContain("  c-255");
    });

    test("a bounded identifier longer than a display line is rendered whole", async () => {
        const candidate = `c${"x".repeat(510)}`;
        const evidence = `e${"y".repeat(510)}`;
        const limitation = `only ${"z".repeat(300)} was read`;
        const { deps, recorded } = harness({
            respond: () => {
                const body = selectedBody();
                const proposal = body.proposal as Record<string, unknown>;
                proposal.target = { kind: "staged_candidate", candidate_id: candidate };
                proposal.support = [{ evidence_id: evidence }];
                proposal.limitations = [limitation];
                return body;
            },
        });
        expect(await runReviewCommand(["show", HEX], deps)).toBe(0);
        const text = recorded.stdout[0];
        expect(text).toContain(`Target: staged candidate ${candidate}`);
        expect(text).toContain(`  ${evidence}`);
        expect(text).toContain(`  ${limitation}`);
        expect(text).not.toContain("...");
    });

    test("a text line spelled like a field stays inside the indented text block", async () => {
        const { deps, recorded } = harness({
            respond: () => {
                const body = selectedBody();
                (body.proposal as Record<string, unknown>).new_text =
                    "Uncertainty: low\nReference only: applied";
                return body;
            },
        });
        expect(await runReviewCommand(["show", HEX], deps)).toBe(0);
        const lines = recorded.stdout[0].split("\n");
        expect(lines).toContain("  Uncertainty: low");
        expect(lines).toContain("  Reference only: applied");
        expect(lines.filter((line) => line.startsWith("Uncertainty:"))).toEqual([
            "Uncertainty: medium",
        ]);
        expect(lines.filter((line) => line.startsWith("Reference only:"))).toHaveLength(1);
    });

    test("issues exactly one read and renders every field with inert text and exact integers", async () => {
        const { deps, recorded } = harness({ respond: selectedBody });
        expect(await runReviewCommand(["show", HEX], deps)).toBe(0);
        expect(recorded.requests).toHaveLength(1);
        expect(recorded.requests[0]).toMatchObject({ method: "review.read", causal_identity: HEX });
        expect(recorded.requestOptions).toEqual([{ exactIntegers: true }]);
        const text = recorded.stdout[0];
        expect(text).toContain("Action: revise");
        expect(text).toContain(
            "Target: memory mem-1 revision 3 known as of 9007199254740993 commit token -5",
        );
        expect(text).toContain("Text:\n  the workspace builds with bun \n  second line\nSupport:");
        expect(text).not.toContain("\u001b");
        expect(text).toContain("  ev-1 [s1 0..12]");
        expect(text).toContain("Contradictions: none");
        expect(text).toContain("  only the subject was read");
        expect(text).toContain("Uncertainty: medium");
        expect(text).toContain(`Manifest: manifest-1 ${HEX_B}`);
        expect(text).toContain("Review expires at: 1700000000000 ms");
        expect(text).toContain("Reference only");
        expect(recorded.closes).toBe(1);

        const machine = harness({ respond: selectedBody });
        expect(await runReviewCommand(["show", HEX, "--json"], machine.deps)).toBe(0);
        const json = JSON.parse(machine.recorded.stdout[0], (_key, value, context) =>
            typeof value === "number" ? context.source : value,
        ) as Record<string, unknown>;
        const proposal = json.proposal as Record<string, unknown>;
        const target = proposal.target as Record<string, unknown>;
        expect(target.known_as_of).toBe("9007199254740993");
        expect(target.commit_token).toBe("-5");
        expect(json.review_expires_at).toBe("1700000000000");
        expect((proposal.support as Record<string, unknown>[])[0]).toEqual({
            evidence_id: "ev-1",
            span: { alias: "s1", start: "0", end: "12" },
        });
        expect("policy_dependencies" in proposal).toBe(false);
    });

    test("every read terminal maps and malformed proposals refuse without a hidden list walk", async () => {
        for (const terminal of [
            "not_selected",
            "incarnation_mismatch",
            "selection_mismatch",
            "kernel_refused",
            "review_expired",
            "dependency_refused",
            "disabled",
            "store_unavailable",
        ]) {
            const { deps, recorded } = harness({ respond: () => ({ kind: "terminal", terminal }) });
            expect(await runReviewCommand(["show", HEX], deps)).toBe(1);
            expect(recorded.requests).toHaveLength(1);
            expect(recorded.stdout).toHaveLength(1);
            expect(recorded.stdout[0]).not.toContain("Action:");
            expect(recorded.closes).toBe(1);
        }
        // Byte caps are UTF-8 byte counts: 32768 ASCII bytes pass, 16385 two-byte characters do not.
        const ascii = harness({
            respond: () => {
                const body = selectedBody();
                const proposal = body.proposal as Record<string, unknown>;
                proposal.new_text = "x".repeat(32 * 1024);
                proposal.target = { kind: "staged_candidate", candidate_id: "cand-1" };
                proposal.limitations = [];
                proposal.support = [{ evidence_id: "ev-1" }];
                return body;
            },
        });
        expect(await runReviewCommand(["show", HEX], ascii.deps)).toBe(0);
        expect(ascii.recorded.stdout[0]).toContain("Target: staged candidate cand-1");
        expect(ascii.recorded.stdout[0]).toContain("Limitations: none");
        expect(ascii.recorded.stdout[0]).toContain("  ev-1\n");
        const malformed: [(body: Record<string, unknown>) => void, string][] = [
            [
                (b) => {
                    (b.proposal as Record<string, unknown>).new_text = "\u00e9".repeat(
                        16 * 1024 + 1,
                    );
                },
                "new_text is not bounded text",
            ],
            [
                (b) => {
                    (b.reference as Record<string, unknown>).candidate_id = "c".repeat(513);
                },
                "reference carries a field outside its domain",
            ],
            [
                (b) => {
                    (b.proposal as Record<string, unknown>).action = "accept";
                },
                "action is not recognized",
            ],
            [
                (b) => {
                    (
                        (b.proposal as Record<string, unknown>).support as Record<string, unknown>[]
                    )[0].span = { alias: "s1", start: 12, end: 12 };
                },
                "support span is not a bounded alias with end after start",
            ],
            [
                (b) => {
                    (b.proposal as Record<string, unknown>).new_text = "x".repeat(32 * 1024 + 1);
                },
                "new_text is not bounded text",
            ],
            [
                (b) => {
                    b.review_expires_at = 9223372036854775808n;
                },
                "review_expires_at is not an i64",
            ],
            [
                (b) => {
                    (b.reference as Record<string, unknown>).payload_digest = "short";
                },
                "reference carries a field outside its domain",
            ],
            [
                (b) => {
                    b.kind = "page";
                },
                "kind is not recognized",
            ],
            [
                (b) => {
                    b.causal_identity = HEX_B;
                },
                "causal_identity is not the requested identity",
            ],
        ];
        for (const [mutate, detail] of malformed) {
            const { deps, recorded } = harness({
                respond: () => {
                    const body = selectedBody();
                    mutate(body);
                    return body;
                },
            });
            expect(await runReviewCommand(["show", HEX], deps)).toBe(1);
            expect(recorded.stdout).toEqual([`The response could not be validated: ${detail}.`]);
        }
    });
});

describe("review outcome", () => {
    test("sends one review.use_outcome read with exact integers and renders both counts", async () => {
        const { deps, recorded } = harness({
            respond: () => ({
                kind: "counts",
                object_id: "mem-1",
                served_sessions: 9007199254740992n,
                disputed_after_serve: 1,
            }),
        });
        expect(await runReviewCommand(["outcome", "mem-1"], deps)).toBe(0);
        expect(recorded.requests).toEqual([
            {
                session_id: expect.stringMatching(/^eidnara-review:/),
                project_root: "/work/project/real",
                method: "review.use_outcome",
                object_id: "mem-1",
            },
        ]);
        expect(recorded.requestOptions).toEqual([{ exactIntegers: true }]);
        expect(recorded.stdout.join("\n")).toContain("Unretired serves: 9007199254740992");
        expect(recorded.stdout.join("\n")).toMatch(/Disputed after serve: 1\n.* off .* 0\.$/);
        expect(recorded.closes).toBe(1);

        const json = harness({
            respond: () => ({
                kind: "counts",
                object_id: "mem-1",
                served_sessions: 2,
                disputed_after_serve: 0,
            }),
        });
        expect(await runReviewCommand(["outcome", "mem-1", "--json"], json.deps)).toBe(0);
        expect(JSON.parse(json.recorded.stdout[0])).toEqual({
            kind: "counts",
            project_root: "/work/project/real",
            object_id: "mem-1",
            served_sessions: 2,
            disputed_after_serve: 0,
        });
    });

    test("a daemon that predates review.use_outcome renders unavailable, and other transport failures still fail the command", async () => {
        const old = harness({
            respond: () => {
                throw new HostCallError("terminal", "unknown method", "unrecognized_request_shape");
            },
        });
        expect(await runReviewCommand(["outcome", "mem-1"], old.deps)).toBe(1);
        expect(old.recorded.stdout).toEqual([
            "Use-outcome counts: unavailable (the daemon does not answer review.use_outcome).",
        ]);
        const oldJson = harness({
            respond: () => {
                throw new HostCallError("terminal", "unknown method", "unrecognized_request_shape");
            },
        });
        expect(await runReviewCommand(["outcome", "mem-1", "--json"], oldJson.deps)).toBe(1);
        expect(JSON.parse(oldJson.recorded.stdout[0]).kind).toBe("unavailable");
        const unparsable = harness({
            respond: () => {
                throw new HostCallError(
                    "terminal",
                    "response body was not valid JSON",
                    "invalid_response_body",
                );
            },
        });
        expect(await runReviewCommand(["outcome", "mem-1"], unparsable.deps)).toBe(1);
        expect(unparsable.recorded.stdout).toEqual([
            "Use-outcome counts: unavailable (the daemon's answer could not be decoded).",
        ]);
        expect(unparsable.recorded.stderr).toEqual([]);
        const lost = harness({
            respond: () => {
                throw new HostCallError("outcome_unknown", "lost", undefined);
            },
        });
        expect(await runReviewCommand(["outcome", "mem-1"], lost.deps)).toBe(1);
        expect(lost.recorded.stdout).toEqual([]);
        expect(lost.recorded.stderr).toEqual(["Review outcome failed: outcome_unknown."]);
    });

    test("an unready Kernel, a count past 2^53, and every other answer render unavailable, never zero", async () => {
        const counts = (served: unknown, disputed: unknown, objectId = "mem-1") => ({
            kind: "counts",
            object_id: objectId,
            served_sessions: served,
            disputed_after_serve: disputed,
        });
        for (const answer of [
            { state: { kind: "unavailable", reason: "store_starting" } },
            { state: { kind: "unavailable", reason: "store_unavailable" } },
            { state: { kind: "invalid", reason: "project_mismatch" } },
            counts(9007199254740993n, 0),
            counts(1, 9007199254740993n),
            counts(-1, 0),
            counts(1.5, 0),
            counts(null, 0),
            counts(undefined, undefined),
            counts(1, 2),
            counts(1, 0, "mem-2"),
            { kind: "terminal", terminal: "disabled" },
            { kind: "page", items: [], next: null },
            "counts",
        ]) {
            const { deps, recorded } = harness({ respond: () => answer });
            expect(await runReviewCommand(["outcome", "mem-1"], deps)).toBe(1);
            const text = recorded.stdout.join("\n");
            expect(text).toStartWith("Use-outcome counts: unavailable (");
            expect(text).not.toMatch(/Unretired serves|: 0\b/);
            const json = harness({ respond: () => answer });
            expect(await runReviewCommand(["outcome", "mem-1", "--json"], json.deps)).toBe(1);
            const rendered = JSON.parse(json.recorded.stdout[0]);
            expect(rendered.kind).toBe("unavailable");
            expect(rendered.served_sessions).toBeUndefined();
        }
    });
});

describe("review status", () => {
    test("an invalid selected root is refused before the review connector", async () => {
        for (const root of ["/demo/outer/../data", "/demo/data\uFFFD"]) {
            const { deps, recorded } = harness();
            deps.env = { XDG_DATA_HOME: root, HOME: "/home/reviewer" };
            expect(await runReviewCommand(["status"], deps)).toBe(1);
            expect(recorded.connected).toEqual([]);
            expect(recorded.stderr).toEqual([
                "Review status failed: the data directory is insecure.",
            ]);
        }
        const { deps, recorded } = harness();
        deps.env = { XDG_DATA_HOME: "/demo/data..archive" };
        expect(await runReviewCommand(["status"], deps)).toBe(0);
        expect(recorded.connected).toEqual(["/demo/data..archive/eidnara/run/connection.json"]);
    });

    test("a link in a shared directory is refused before the review connector", async () => {
        const scratch = mkdtempSync(join(realpathSync(tmpdir()), "eidnara-review-root-"));
        try {
            const holder = join(scratch, "holder");
            const real = join(scratch, "real");
            const named = join(holder, "data");
            mkdirSync(holder, { mode: 0o700 });
            mkdirSync(real, { mode: 0o700 });
            symlinkSync(real, named);
            execFileSync("chmod", ["1777", holder]);
            const { deps, recorded } = harness();
            deps.env = { XDG_DATA_HOME: named };
            expect(await runReviewCommand(["status"], deps)).toBe(1);
            expect(recorded.connected).toEqual([]);
            expect(recorded.stderr).toEqual([
                "Review status failed: the data directory is insecure.",
            ]);
        } finally {
            rmSync(scratch, { recursive: true, force: true });
        }
    });

    test("reads host.status only, keeps overlapping counters, and reports unavailable rather than zero", async () => {
        const { deps, recorded } = harness({
            status: {
                health: "degraded",
                metrics: statusMetrics({
                    memory_reviewer_state: "ready",
                    activation_state: "open",
                    sampled_at_ms: 1_700_000_000_000,
                    jobs_ready: 9007199254740992n,
                    jobs_reserved: 9007199254740993n,
                    jobs_abstained: -1,
                    jobs_completed: 2.5,
                    jobs_failed: null,
                    receipts_complete: 4,
                    swept_jobs: 0,
                    future_counter: 7,
                }),
            },
        });
        expect(await runReviewCommand(["status"], deps)).toBe(0);
        expect(recorded.routeOpens).toEqual([]);
        expect(recorded.requests).toEqual([]);
        expect(recorded.closes).toBe(1);
        const text = recorded.stdout[0];
        expect(text).toContain("Host health: degraded");
        expect(text).toContain("MemoryReviewer store: ready");
        expect(text).toContain("Activation (disclosure admission, not application): open");
        expect(text).toContain("jobs_ready: 9007199254740992");
        expect(text).toContain("jobs_reserved: unavailable");
        expect(text).toContain("jobs_abstained: unavailable");
        expect(text).toContain("jobs_completed: unavailable");
        expect(text).toContain("jobs_failed: unavailable");
        expect(text).toContain("jobs_unknown: unavailable");
        expect(text).toContain("receipts_complete: 4");
        expect(text).toContain("swept_jobs: 0");
        expect(text).not.toContain("future_counter");
        expect(text).not.toMatch(/^(total|ratio|success)/im);
    });

    test("the block is read only under the context component, never from the top of metrics", () => {
        const block = { memory_reviewer_state: "ready", jobs_ready: 1 };
        expect(decodeReviewStatus(statusMetrics(block)).counters.jobs_ready).toBe(1);
        const flat = decodeReviewStatus({ components: {}, memory_reviewer: block });
        expect(flat.memory_reviewer_state).toBeNull();
        expect(flat.counters.jobs_ready).toBeNull();
        const otherComponent = decodeReviewStatus({
            components: { local_embeddings: { status: "ok", metrics: { memory_reviewer: block } } },
        });
        expect(otherComponent.memory_reviewer_state).toBeNull();
    });

    test("a store that is not ready reports every counter unavailable, even present zeros, and an absent block is unavailable", async () => {
        const starting = harness({
            status: {
                health: "ok",
                metrics: statusMetrics({
                    memory_reviewer_state: "starting",
                    activation_state: "stale",
                    sampled_at_ms: null,
                    session_given_up_at_ms: 1_700_000_000_001,
                    swept_jobs: 0,
                    swept_selections: 0,
                    jobs_ready: 3,
                    session_passes: 5,
                    session_requests: 21,
                    sessions_given_up: 1,
                }),
            },
        });
        expect(await runReviewCommand(["status", "--json"], starting.deps)).toBe(0);
        const json = JSON.parse(starting.recorded.stdout[0]) as {
            kind: string;
            memory_reviewer_state: string;
            activation_state: string;
            sampled_at_ms: unknown;
            session_given_up_at_ms: unknown;
            counters: Record<string, unknown>;
        };
        expect(json.kind).toBe("status");
        expect(json.memory_reviewer_state).toBe("starting");
        expect(json.activation_state).toBe("stale");
        expect(json.sampled_at_ms).toBeNull();
        expect(json.session_given_up_at_ms).toBe(1_700_000_000_001);
        expect(Object.keys(json.counters)).toHaveLength(40);
        expect(Object.values(json.counters).every((value) => value === null)).toBe(true);

        const noActivation = harness({
            status: {
                health: "ok",
                metrics: statusMetrics({
                    memory_reviewer_state: "ready",
                    sampled_at_ms: 42,
                    jobs_ready: 1,
                }),
            },
        });
        expect(await runReviewCommand(["status"], noActivation.deps)).toBe(0);
        expect(noActivation.recorded.stdout[0]).toContain(
            "Activation (disclosure admission, not application): unreported",
        );
        expect(noActivation.recorded.stdout[0]).toContain("Sampled at: 42 ms");
        expect(noActivation.recorded.stdout[0]).toContain("jobs_ready: 1");

        const absent = harness({ status: { health: "ok", metrics: statusMetrics() } });
        expect(await runReviewCommand(["status"], absent.deps)).toBe(0);
        expect(absent.recorded.stdout[0]).toContain("MemoryReviewer store: unreported");
        expect(absent.recorded.stdout[0]).toContain(
            "Activation (disclosure admission, not application): unreported",
        );

        // The wire's own `unknown` and `unavailable` render as themselves, distinct from an absent field.
        const literal = harness({
            status: {
                health: "ok",
                metrics: statusMetrics({
                    memory_reviewer_state: "unavailable",
                    activation_state: "unknown",
                }),
            },
        });
        expect(await runReviewCommand(["status"], literal.deps)).toBe(0);
        expect(literal.recorded.stdout[0]).toContain("MemoryReviewer store: unavailable");
        expect(literal.recorded.stdout[0]).toContain(
            "Activation (disclosure admission, not application): unknown",
        );

        expect(
            decodeReviewStatus(statusMetrics({ memory_reviewer_state: "later", jobs_ready: 1 }))
                .memory_reviewer_state,
        ).toBeNull();
        expect(
            decodeReviewStatus(
                statusMetrics({ memory_reviewer_state: "ready", activation_state: "later" }),
            ).activation_state,
        ).toBeNull();
    });
});

describe("the session review in the status", () => {
    const directories: string[] = [];
    afterEach(() => {
        for (const path of directories.splice(0)) rmSync(path, { recursive: true, force: true });
    });

    /** A person's configuration file that holds `config`, in a directory `name` of its own. */
    function personsFile(config: unknown, name = "eidnara"): string {
        const scratch = mkdtempSync(join(realpathSync(tmpdir()), "review-status-"));
        directories.push(scratch);
        mkdirSync(join(scratch, name));
        const path = join(scratch, name, "eidnara.jsonc");
        writeFileSync(path, JSON.stringify(config));
        return path;
    }

    /** The lines of `eidnara review status` over `block`, none where the daemon reports no block. */
    async function statusText(userConfigFile?: string, block?: Record<string, unknown>) {
        const status = { health: "ok" as const, metrics: statusMetrics(block) };
        const { deps, recorded } = harness({ status, userConfigFile });
        expect(await runReviewCommand(["status"], deps)).toBe(0);
        return recorded.stdout.join("\n").split("\n");
    }
    const ofReview = (lines: string[]) => lines.filter((line) => line.startsWith("Session review"));

    const chain = { model: "prov/first", fallback_models: ["prov/second"] };

    test("the status says the switch with no session open", async () => {
        const named = personsFile({
            memory_reviewer: { enabled: true, model: " prov/reviewer ", apply: "apply" },
        });
        const lines = await statusText(named);
        expect(ofReview(lines)).toEqual([
            `Session review: on by your file ${named}; mode apply; model prov/reviewer; it changes memory without asking.`,
        ]);
        expect(lines.findIndex((line) => line.startsWith("Session review"))).toBeLessThan(
            lines.indexOf("swept_jobs: unavailable"),
        );

        const unnamed = personsFile({
            history_summarizer: chain,
            memory_reviewer: { enabled: true },
        });
        expect(ofReview(await statusText(unnamed))).toEqual([
            `Session review: on by your file ${unnamed}; mode contest; model prov/first (the first of your summarizer chain); it changes memory without asking.`,
        ]);

        for (const config of [
            { history_summarizer: chain },
            { memory_reviewer: { enabled: false, model: "prov/reviewer" } },
            { principal: "a colleague", history_summarizer: chain },
        ]) {
            const off = personsFile(config);
            expect(ofReview(await statusText(off))).toEqual([
                `Session review: off; your file ${off} does not turn it on.`,
            ]);
        }
        expect(ofReview(await statusText())).toEqual([
            "Session review: off; you have no configuration file.",
        ]);
    });

    test("a switch that is on and reviews no session reads off, with what it does", async () => {
        const single = "turns on the review of single memories";
        const noModel = "turns the switch on and leaves no model to review by.";
        const cases: [Record<string, unknown>, string][] = [
            [
                {
                    history_summarizer: chain,
                    memory_reviewer: { enabled: true, model: "prov/reviewer", apply: "propose" },
                },
                `${single}: mode propose; review model prov/reviewer; first-stage model derived.`,
            ],
            [
                {
                    history_summarizer: chain,
                    memory_reviewer: {
                        enabled: true,
                        review: "memory",
                        stage1_model: "prov/small",
                        classifier: "typesafe/decider",
                    },
                },
                `${single}: mode contest; review model prov/first; first-stage model prov/small; classifier typesafe/decider.`,
            ],
            [
                {
                    history_summarizer: { ...chain, disable: true },
                    memory_reviewer: { enabled: true, model: "prov/reviewer" },
                },
                noModel,
            ],
            [{ memory_reviewer: { enabled: true } }, noModel],
            ...[
                { enabled: false },
                { memory: { enabled: false } },
                { memory: { auto_promote: false } },
                { memory: { auto_capture: false } },
            ].map((off): [Record<string, unknown>, string] => [
                { ...off, history_summarizer: chain, memory_reviewer: { enabled: true } },
                "turns the switch on and memory capture off, so no session is sent.",
            ]),
            ...[{ enabled: false }, { memory: { enabled: false } }].map(
                (off): [Record<string, unknown>, string] => [
                    {
                        ...off,
                        history_summarizer: chain,
                        memory_reviewer: { enabled: true, review: "memory" },
                    },
                    "turns the switch on and memory off, so no memory is reviewed.",
                ],
            ),
            [
                {
                    memory: { auto_capture: false },
                    memory_reviewer: { enabled: true, model: "prov/reviewer", review: "memory" },
                },
                `${single}: mode contest; review model prov/reviewer; first-stage model derived.`,
            ],
        ];
        for (const [config, words] of cases) {
            const file = personsFile(config);
            expect(ofReview(await statusText(file))).toEqual([
                `Session review: off; your file ${file} ${words}`,
            ]);
        }
    });

    test("a file that names a principal reads not certain, and only behind a model and capture", async () => {
        const named = { principal: "a colleague", memory_reviewer: { enabled: true } };
        const file = personsFile({ ...named, history_summarizer: chain });
        expect(ofReview(await statusText(file))).toEqual([
            `Session review: not certain; your file ${file} turns the switch on and names a principal: sessions opened under it are not reviewed, and those of a harness that started before may still be.`,
        ]);
        for (const none of [{}, { history_summarizer: chain, memory: { auto_capture: false } }]) {
            const [line] = ofReview(await statusText(personsFile({ ...named, ...none })));
            expect(line).toStartWith("Session review: off;");
        }
    });

    test("a file whose fold authority alone is refused reads not certain", async () => {
        const file = personsFile({
            history_summarizer: chain,
            memory_reviewer: { enabled: true },
            compaction: { enabled: "yes" },
        });
        expect(ofReview(await statusText(file))).toEqual([
            `Session review: not certain; your file ${file} is refused by the plugins' reader, and the daemon may still review by it: ${file}: compaction.enabled is not a literal boolean`,
        ]);
    });

    // Rejects a line for what the project's own file says, which the daemon passes over, one by a comparison of texts, and
    // one for a list of which the daemon takes another reading.
    test("a working directory whose project the person's file leaves out of the review has one line behind the switch's", async () => {
        const scratch = mkdtempSync(join(realpathSync(tmpdir()), "review-status-"));
        directories.push(scratch);
        const project = join(scratch, "no-names-here");
        mkdirSync(join(project, ".eidnara"), { recursive: true });
        mkdirSync(join(project, ".git"));
        const below = join(project, "src");
        mkdirSync(below);
        const dotted = join(scratch, "..no-names-here");
        mkdirSync(join(dotted, ".git"), { recursive: true });
        const link = join(scratch, "link");
        symlinkSync(scratch, link);
        const run = async (own: object, cwd = project, args = ["status"]) => {
            const { deps, recorded } = harness({ cwd, userConfigFile: personsFile(own) });
            deps.resolveProjectRoot = defaultResolveProjectRoot;
            expect(await runReviewCommand(args, deps)).toBe(0);
            // Each file has a name of its own.
            return recorded.stdout.join("\n").replace(/your file .*?eidnara\.jsonc/g, "your file");
        };
        const leaving = (excluded_projects: unknown, enabled = true) => ({
            memory_reviewer: { enabled, model: "prov/reviewer", excluded_projects },
        });
        const LINE =
            "This project: kept out of review by your own file (memory_reviewer.excluded_projects).";
        const without = await run(leaving([]));

        const said = (await run(leaving(["/no/such/directory", project]))).split("\n");
        const at = said.findIndex((line) => line.startsWith("Session review"));
        expect(said.splice(at + 1, 1)).toEqual([LINE]);
        expect(said.join("\n")).toBe(without);
        const fromHome = `~/${relative(realpathSync(homedir()), project)}`;
        for (const listed of [scratch, `${project}/`, join(link, "no-names-here"), fromHome, "/"])
            expect(await run(leaving([listed]))).toContain(`\n${LINE}\n`);
        expect(await run(leaving([project]), below)).toContain(`\n${LINE}\n`);
        expect(await run(leaving([scratch]), dotted)).toContain(`\n${LINE}\n`);
        // A list is looked up where there is a review to keep the project out of.
        expect(await run(leaving([project], false))).not.toContain(LINE);
        const looped = join(scratch, "loop");
        symlinkSync(looped, looped);
        // It is there, and nobody can tell where it leads.
        expect(await run(leaving([looped]))).toContain(`\n${LINE}\n`);
        expect(await run(leaving([project]), project, ["status", "--json"])).not.toContain(
            "out of review",
        );

        for (const listed of [
            below,
            `${project}-too`,
            join(scratch, "no-names"),
            dotted,
            `${project}\u0085`,
        ])
            expect(await run(leaving([listed]))).toBe(without);
        expect(await run(leaving([project]), join(project, "gone"))).toBe(without);
        writeFileSync(
            join(project, ".eidnara", "eidnara.jsonc"),
            '{ "memory_reviewer": { "enabled": false } }',
        );
        expect(await run(leaving([]))).toBe(without);
        // The daemon reviews no project by such a list.
        for (const [unread, place] of [
            [project, "it is a list"],
            [null, "it is a list"],
            [[7], "entry 1 is right"],
            [["~"], "entry 1 is right"],
            [["no-names-here"], "entry 1 is right"],
            [["~someone/one"], "entry 1 is right"],
            [["/{env:HOME}/one", project], "entry 1 is right"],
            [[project, "/two "], "entry 2 is right"],
            [[project, "/two\ufeff"], "entry 2 is right"],
            [[project, "/two\0", 7], "entry 2 is right"],
            [[` ${project}`], "entry 1 is right"],
        ])
            expect(await run(leaving(unread))).toContain(
                `Session review: off; your file turns the switch on and its memory_reviewer.excluded_projects is wrong. No project is reviewed until ${place}: each directory is absolute or from ~/, with no NUL, no white space at an end and no {env:} or {file:} reference.\n`,
            );
    });

    test("a refused file reads not certain with the reader's refusal", async () => {
        const file = personsFile({
            history_summarizer: chain,
            memory_reviewer: { enabled: true, aply: "propose" },
        });
        expect(ofReview(await statusText(file))).toEqual([
            `Session review: not certain; your file ${file} is refused by the plugins' reader, and the daemon may still review by it: Unknown Eidnara configuration key "memory_reviewer.aply" in ${file}. Remove or rename the key, or update Eidnara to a version that recognizes it.`,
        ]);
    });

    test("a refused file that the daemon reviews sessions by never reads off", async () => {
        const reasons = [
            (file: string) => `Unknown Eidnara configuration key "verifier.bogus" in ${file}.`,
            (file: string) =>
                `Unknown Eidnara configuration key "memory.auto_search.bogus" in ${file}.`,
            (file: string) => `The "principal" in ${file} cannot be read as a name`,
        ];
        expect(reviewedByTheDaemon).toHaveLength(reasons.length);
        for (const [index, { name, file: config }] of reviewedByTheDaemon.entries()) {
            const file = personsFile(config);
            const [line, ...more] = ofReview(await statusText(file));
            expect(more).toEqual([]);
            expect(line, name).toStartWith(
                `Session review: not certain; your file ${file} is refused by the plugins' reader, and the daemon may still review by it: ${reasons[index](file)}`,
            );
        }
    });

    test("a line break in the path or in a model stays on the switch's one line", async () => {
        const file = personsFile(
            { memory_reviewer: { enabled: true, model: "prov/re\u001b[31m\nviewer" } },
            "two\nlines",
        );
        expect(ofReview(await statusText(file))).toEqual([
            `Session review: on by your file ${file.replace("\n", "\\n")}; mode contest; model prov/re viewer; it changes memory without asking.`,
        ]);
    });

    test("the command looks for the person's file where the plugins do", () => {
        const file = personsFile({});
        const home = join(file, "..", "..");
        const saved = process.env.XDG_CONFIG_HOME;
        try {
            process.env.XDG_CONFIG_HOME = home;
            expect(defaultUserConfigFile()).toBe(file);
            // The plugins and the daemon read no file under a home that goes up from a directory that is not there.
            process.env.XDG_CONFIG_HOME = `${home}/missing/..`;
            expect(defaultUserConfigFile()).toBeUndefined();
            process.env.XDG_CONFIG_HOME = home;
            const older = join(home, "eidnara", "eidnara.json");
            renameSync(file, older);
            expect(defaultUserConfigFile()).toBe(older);
            rmSync(older);
            expect(defaultUserConfigFile()).toBeUndefined();
        } finally {
            if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = saved;
        }
    });

    // The second read of the variable stands for the moment between two looks at the home, as in the loaders' own test.
    test.each([
        "comes",
        "goes away",
    ])("a link that %s while the home is looked at names no file, at the folded place or the real one", (what) => {
        const folded = join(personsFile({}), "..", "..");
        const link = () => symlinkSync(join("real", "deep"), join(folded, "link"));
        mkdirSync(join(folded, "real", "deep"), { recursive: true });
        mkdirSync(join(folded, "real", "eidnara"));
        writeFileSync(join(folded, "real", "eidnara", "eidnara.jsonc"), "{}");
        if (what === "goes away") link();
        const given = process.env;
        let looks = 0;
        process.env = new Proxy(
            { ...given, XDG_CONFIG_HOME: `${folded}/link/..` },
            {
                get(env, name) {
                    if (name === "XDG_CONFIG_HOME" && ++looks === 2) {
                        if (what === "comes") link();
                        else rmSync(join(folded, "link"));
                    }
                    return env[name as string];
                },
            },
        );
        try {
            expect(defaultUserConfigFile()).toBeUndefined();
        } finally {
            process.env = given;
        }
        expect(existsSync(join(folded, "link"))).toBe(what === "comes");
    });

    test("the counts line prints the block's numbers over a ready block and none over another", async () => {
        const counts = { session_passes: 5, session_requests: 21, sessions_given_up: 0 };
        const over = async (block: Record<string, unknown>) => {
            const lines = await statusText(undefined, block);
            const counters = lines.findLastIndex((line) => line.startsWith("sessions_given_up: "));
            const behind = ofReview(lines.slice(counters));
            expect(ofReview(lines)).toHaveLength(1 + behind.length);
            expect(lines.at(-1)).toBe(
                "The other counters are overlapping populations over the whole data home, not a total, a ratio, or a per-project view.",
            );
            return behind;
        };
        const ready = { memory_reviewer_state: "ready", ...counts };
        expect(await over({ ...ready, session_given_up_at_ms: null })).toEqual([
            "Session review since the daemon started: 5 passes, 21 requests sent, 0 sessions given up.",
        ]);
        const givenUp = { sessions_given_up: 2, session_given_up_at_ms: 1_700_000_000_001 };
        expect(await over({ ...ready, ...givenUp })).toEqual([
            "Session review since the daemon started: 5 passes, 21 requests sent, 2 sessions given up (last at 1700000000001 ms).",
        ]);
        expect(await over({ memory_reviewer_state: "ready" })).toEqual([
            "Session review since the daemon started: unavailable.",
        ]);
        const once = {
            session_passes: 1,
            session_requests: 1,
            sessions_given_up: 1,
            session_given_up_at_ms: 7,
        };
        expect(await over({ ...ready, ...once })).toEqual([
            "Session review since the daemon started: 1 pass, 1 request sent, 1 session given up (last at 7 ms).",
        ]);
        for (const name of ["session_passes", "session_requests", "sessions_given_up"]) {
            expect(await over({ ...ready, ...givenUp, [name]: null }), name).toEqual([
                "Session review since the daemon started: unavailable.",
            ]);
        }
        expect(await over({ ...ready, ...givenUp, session_given_up_at_ms: -1 })).toEqual([
            "Session review since the daemon started: 5 passes, 21 requests sent, 2 sessions given up (last at unavailable).",
        ]);
        for (const state of ["starting", "unavailable"]) {
            expect(await over({ ...ready, ...givenUp, memory_reviewer_state: state })).toEqual([]);
        }
    });

    test("the whole status of a ready block is its named lines, with no derived figure and no project", async () => {
        const values = STATUS_COUNTERS.map((name, index) => [name, 100 + index] as const);
        const block = { memory_reviewer_state: "ready", ...Object.fromEntries(values) };
        const lines = await statusText(undefined, block);
        const [passes, requests, givenUp] = values.slice(-3).map(([, value]) => value);
        expect(lines).toEqual([
            "Host health: ok",
            "MemoryReviewer store: ready",
            "Activation (disclosure admission, not application): unreported",
            "Session review: off; you have no configuration file.",
            "Sampled at: unavailable",
            ...values.map(([name, value]) => `${name}: ${value}`),
            `Session review since the daemon started: ${passes} passes, ${requests} requests sent, ${givenUp} sessions given up (last at unavailable).`,
            "The other counters are overlapping populations over the whole data home, not a total, a ratio, or a per-project view.",
        ]);
    });

    test("--json prints the block as decoded and does not look at the person's file", async () => {
        const block = {
            memory_reviewer_state: "ready",
            activation_state: "open",
            sampled_at_ms: 42,
            session_given_up_at_ms: 41,
            session_passes: 5,
            session_requests: 21,
            sessions_given_up: 1,
        };
        const { deps, recorded } = harness({
            status: { health: "ok", metrics: statusMetrics(block) },
        });
        deps.userConfigFile = () => {
            throw new Error("the person's file was asked for");
        };
        expect(await runReviewCommand(["status", "--json"], deps)).toBe(0);
        const { counters, ...rest } = JSON.parse(recorded.stdout[0]);
        expect(rest).toEqual({
            kind: "status",
            health: "ok",
            memory_reviewer_state: "ready",
            activation_state: "open",
            sampled_at_ms: 42,
            session_given_up_at_ms: 41,
        });
        expect(counters).toMatchObject({
            session_passes: 5,
            session_requests: 21,
            sessions_given_up: 1,
            swept_jobs: null,
        });
    });
});

describe("connection lifecycle", () => {
    test("a daemon of another build is named, and no route is opened to it", async () => {
        for (const wireDigest of [undefined, "0".repeat(64)]) {
            const status = { health: "ok" as const, metrics: { components: {} }, wireDigest };
            for (const command of ["list", "status"]) {
                const { deps, recorded } = harness({ status });
                expect(await runReviewCommand([command], deps)).toBe(1);
                expect(recorded.stdout.join("")).toContain(
                    "the running daemon is of another build. Close every harness. If you updated Eidnara alone, run `eidnara daemon restart`",
                );
                // The text is the notice's remedy whole and nothing behind it: words of the command's own that leave a command out fail here.
                expect(recorded.stdout).toEqual([
                    `Review access is unavailable: the running daemon is of another build. ${OTHER_INSTALL_REMEDY}`,
                ]);
                expect(recorded.routeOpens).toEqual([]);
                expect(recorded.closes).toBe(1);
            }
        }
    });

    test("a question for the daemon's build that fails opens no route", async () => {
        const { deps, recorded } = harness();
        const connect = deps.connect;
        deps.connect = async (...file) => {
            const connection = await connect(...file);
            connection.hostStatus = async () => {
                throw new HostCallError("terminal", "x", "server_busy");
            };
            return connection;
        };
        expect(await runReviewCommand(["list"], deps)).toBe(1);
        expect(recorded.stderr).toEqual(["Review list failed: terminal (server_busy)."]);
        expect(recorded.routeOpens).toEqual([]);
        expect(recorded.closes).toBe(1);
    });

    test("transport and route refusals report their code without a payload, and the connection closes on every path", async () => {
        const hostile = harness({
            respond: () => {
                throw new HostCallError("terminal", "x", "bad\u001b[2Krequest");
            },
        });
        expect(await runReviewCommand(["list"], hostile.deps)).toBe(1);
        expect(hostile.recorded.stderr).toEqual(["Review list failed: terminal (bad request)."]);
        for (const code of [
            "route_unbound",
            "session_mismatch",
            "bad_request",
            "unrecognized_request_shape",
            "invalid_params",
            "invalid_response_body",
            "daemon_generation_changed",
        ]) {
            const { deps, recorded } = harness({
                respond: () => {
                    throw new HostCallError("terminal", `secret detail ${HEX}`, code);
                },
            });
            expect(await runReviewCommand(["list"], deps)).toBe(1);
            expect(recorded.stdout).toEqual([]);
            expect(recorded.stderr).toEqual([`Review list failed: terminal (${code}).`]);
            expect(recorded.closes).toBe(1);
        }
        const unknown = harness({
            respond: () => {
                throw new HostCallError("outcome_unknown", "lost", undefined);
            },
        });
        expect(await runReviewCommand(["show", HEX], unknown.deps)).toBe(1);
        expect(unknown.recorded.stderr).toEqual(["Review show failed: outcome_unknown."]);
        expect(unknown.recorded.requests).toHaveLength(1);

        const aborted = harness({
            respond: () => {
                const error = new Error("aborted");
                error.name = "AbortError";
                throw error;
            },
        });
        expect(await runReviewCommand(["list"], aborted.deps)).toBe(1);
        expect(aborted.recorded.stderr).toEqual([
            "Review list failed before a response could be formed (AbortError).",
        ]);
        expect(aborted.recorded.closes).toBe(1);

        const unrenderable = harness();
        unrenderable.deps.stdout = () => {
            throw new Error("EPIPE");
        };
        expect(await runReviewCommand(["list"], unrenderable.deps)).toBe(1);
        expect(unrenderable.recorded.stderr).toEqual([
            "Review list failed before a response could be formed (Error).",
        ]);
        expect(unrenderable.recorded.closes).toBe(1);
    });

    test("the default resolver binds relative, subdirectory, and symlinked project paths to one real root, and a Git worktree to its root", async () => {
        const { mkdtempSync, mkdirSync, symlinkSync, realpathSync } = await import("node:fs");
        const { tmpdir } = await import("node:os");
        const { join, relative } = await import("node:path");
        const base = mkdtempSync(join(tmpdir(), "eidnara-review-paths-"));
        const project = join(base, "project");
        mkdirSync(join(project, "src"), { recursive: true });
        symlinkSync(project, join(base, "link"));
        const real = realpathSync.native(project);
        const roots: string[] = [];
        const { deps } = harness();
        deps.resolveProjectRoot = defaultResolveProjectRoot;
        deps.cwd = () => join(project, "src");
        const connection = await deps.connect("unused");
        const open = connection.routeOpen;
        connection.routeOpen = async (target, identity, options) => {
            roots.push(identity.project_root);
            return open(target, identity, options);
        };
        expect(
            await runReviewCommand(["list", "--project", relative(process.cwd(), project)], deps),
        ).toBe(0);
        expect(await runReviewCommand(["list", "--project", join(base, "link")], deps)).toBe(0);
        expect(await runReviewCommand(["list", "--project", join(base, "link", "src")], deps)).toBe(
            0,
        );
        expect(await runReviewCommand(["list"], deps)).toBe(0);
        expect(roots).toEqual([real, real, join(real, "src"), join(real, "src")]);
        // Inside a repository the harness routes bind the worktree root, so the command must reach the same project digest from a subdirectory.
        mkdirSync(join(project, ".git"));
        roots.length = 0;
        expect(await runReviewCommand(["list"], deps)).toBe(0);
        expect(await runReviewCommand(["list", "--project", join(base, "link", "src")], deps)).toBe(
            0,
        );
        expect(roots).toEqual([real, real]);
    });

    test("an absent connection file, a missing data directory, and a daemon without the context module refuse before any route opens", async () => {
        const absent = harness({
            connect: async () => {
                const error = new Error(`connection file /home/reviewer/${HEX} does not exist`);
                error.name = "ConnectionFileError";
                throw Object.assign(error, { code: "not_found" });
            },
        });
        expect(await runReviewCommand(["status"], absent.deps)).toBe(1);
        expect(absent.recorded.stderr).toEqual([
            "Review status failed: the daemon connection file is absent; start the daemon first.",
        ]);
        const other = harness({
            connect: async () => {
                const error = new Error(`peer text ${HEX}`);
                error.name = "ConnectionFileError";
                throw Object.assign(error, { code: "stat_failed" });
            },
        });
        expect(await runReviewCommand(["status"], other.deps)).toBe(1);
        expect(other.recorded.stderr).toEqual([
            "Review status failed before a response could be formed (ConnectionFileError).",
        ]);

        const missingProject = harness();
        missingProject.deps.resolveProjectRoot = () => {
            throw Object.assign(new Error("ENOENT"), { code: "ENOENT" });
        };
        expect(await runReviewCommand(["list", "--project", "/nope"], missingProject.deps)).toBe(2);
        expect(missingProject.recorded.connected).toEqual([]);
        expect(missingProject.recorded.stderr).toEqual([
            "Review list failed: the project path does not exist.",
        ]);

        const noHome = harness();
        noHome.deps.env = {};
        expect(await runReviewCommand(["list"], noHome.deps)).toBe(1);
        expect(noHome.recorded.connected).toEqual([]);

        const noContext = harness({
            catalog: [
                { module_id: "local_embeddings", module_version: "1", roles: [], control_ops: [] },
            ],
        });
        expect(await runReviewCommand(["list"], noContext.deps)).toBe(1);
        expect(noContext.recorded.routeOpens).toEqual([]);
        expect(noContext.recorded.stdout).toEqual([
            "Review access is unavailable: the daemon serves no context module.",
        ]);
        expect(noContext.recorded.closes).toBe(1);

        const usage = harness();
        expect(await runReviewCommand(["status", "--project", "/p"], usage.deps)).toBe(2);
        expect(usage.recorded.connected).toEqual([]);
    });
});
