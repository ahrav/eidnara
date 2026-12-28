import { describe, expect, it } from "bun:test";
import { createHash } from "node:crypto";
import { type Labels, readWorkflow, splitPair } from "./workflow";
import { buildPair, type Fact, type Turn, type World, type WorldPair } from "./world";

const sha256 = (text: string) => createHash("sha256").update(text).digest("hex");

/** An invented workflow file, written by hand. */
const INVENTED = `{
    "invented": true,
    "schema": "eval-compare-workflow/v1",
    "id": "invented-kiln",
    "outcome": { "rule": "whole_word", "abstain": "UNKNOWN" },
    "projects": {
        "fresh": {
            "commit_date": "2026-01-02T03:04:05Z",
            "files": { "README.md": "# Kiln\\n", "src/kiln/config.ts": "" },
            "sessions": [
                [
                    { "user": "The kiln port is 10101.", "steps": [{ "text": "Noted." }] },
                    { "task": "task-001" }
                ],
                [{ "task": "task-002" }]
            ]
        },
        "aged": {
            "commit_date": "2026-01-02T03:04:05+00:00",
            "files": { "README.md": "# Kiln\\n" },
            "sessions": [
                [
                    {
                        "user": "Open the readme and list the files.",
                        "steps": [
                            { "tool": "read", "path": "README.md" },
                            { "tool": "bash", "command": "ls", "description": "List the files" },
                            { "text": "" }
                        ]
                    }
                ],
                [{ "task": "task-002" }, { "task": "task-001" }]
            ]
        }
    },
    "tasks": [
        { "id": "task-001", "prompt": "What is the kiln port?" },
        { "id": "task-002", "prompt": "What is the kiln codename?" }
    ]
}`;

describe("readWorkflow", () => {
    it("reads an invented file", () => {
        expect(readWorkflow(INVENTED)).toEqual(JSON.parse(INVENTED));
    });

    it("reads a file that does not say it is invented", () => {
        const { invented: _, ...file } = JSON.parse(INVENTED);
        expect(readWorkflow(JSON.stringify(file))).toEqual(file);
    });

    /** The file with the member at `path` set to `value`, or dropped where `value` is absent. */
    function planted(path: (string | number)[], value?: unknown): string {
        const file = JSON.parse(INVENTED);
        const last = path.at(-1) as string;
        const holder = path.slice(0, -1).reduce((at, name) => at[name], file);
        if (value === undefined) delete holder[last];
        else holder[last] = value;
        return JSON.stringify(file);
    }
    const FRESH = ["projects", "fresh"];
    const AGED = ["projects", "aged"];

    for (const [path, named] of [
        [["kind"], "$.kind"],
        [["outcome", "judge"], "$.outcome.judge"],
        [["projects", "older"], "$.projects.older"],
        [[...FRESH, "age"], "$.projects.fresh.age"],
        [[...FRESH, "sessions", 0, 0, "kind"], "$.projects.fresh.sessions[0][0].kind"],
        [[...FRESH, "sessions", 0, 1, "answer"], "$.projects.fresh.sessions[0][1].answer"],
        [
            [...AGED, "sessions", 0, 0, "steps", 0, "kind"],
            "$.projects.aged.sessions[0][0].steps[0].kind",
        ],
        [["tasks", 1, "stratum"], "$.tasks[1].stratum"],
    ] as [(string | number)[], string][]) {
        it(`names the unknown member ${named}`, () => {
            expect(() => readWorkflow(planted(path, "x"))).toThrow(`${named} is an unknown member`);
        });
    }

    for (const [path, value, message] of [
        [["id"], undefined, "$.id is absent"],
        [["id"], " ", "$.id is empty"],
        [["invented"], false, "$.invented is not true"],
        [["schema"], "eval-compare-workflow/v2", "$.schema is not eval-compare-workflow/v1"],
        [["outcome", "rule"], "judge", "$.outcome.rule is not a rule of the form"],
        [["outcome", "abstain"], "", "$.outcome.abstain is empty"],
        [["projects", "aged"], [], "$.projects.aged is not an object"],
        [[...FRESH, "commit_date"], "2026-01-02T03:04:05", "$.projects.fresh.commit_date is not"],
        [[...FRESH, "files", "README.md"], 1, '$.projects.fresh.files["README.md"] is not a str'],
        [[...FRESH, "commit_date"], "2026-01-02T03:04:05+99:99", "fresh.commit_date is not a date"],
        [[...FRESH, "files", "src/../../x"], "", '["src/../../x"] is not a path inside'],
        [[...FRESH, "files", "/etc/x"], "", '$.projects.fresh.files["/etc/x"] is not a path'],
        [[...FRESH, "files", ".git/config"], "", '[".git/config"] is not a path inside'],
        [[...FRESH, "sessions"], {}, "$.projects.fresh.sessions is not an array"],
        [[...FRESH, "sessions", 0, 0, "user"], 1, "sessions[0][0].user is not a string"],
        [[...AGED, "sessions", 0, 0, "steps", 0, "tool"], "write", "steps[0].tool is not a tool"],
        [[...AGED, "sessions", 0, 0, "steps", 0, "path"], undefined, "steps[0].path is absent"],
        [[...AGED, "sessions", 0, 0, "steps", 2, "text"], 1, "steps[2].text is not a string"],
        [[...AGED, "sessions", 0, 0, "steps", 0], { text: "" }, "steps[0] is a text ahead of"],
        [["tasks", 0, "prompt"], "", "$.tasks[0].prompt is empty"],
        [["tasks", 1, "id"], "task-001", "$.tasks holds one id twice"],
        [[...FRESH, "sessions", 1, 1], { task: "task-001" }, "fresh.sessions does not ask every"],
        [[...FRESH, "sessions", 1], [], "$.projects.fresh.sessions does not ask every task once"],
        [[...AGED, "sessions", 1, 0, "task"], "task-001", "$.projects.aged.sessions does not ask"],
        [[...AGED, "sessions", 1, 0, "task"], "task-003", "$.projects.aged.sessions does not ask"],
    ] as [(string | number)[], unknown, string][]) {
        it(`refuses a file where ${message}`, () => {
            expect(() => readWorkflow(planted(path, value))).toThrow(message);
        });
    }
});

/** An invented pair written by hand, whose aged member alone replaced the kiln's port. */
function handPair(): WorldPair {
    const said = (user: string, factId: string): Omit<Turn, "index"> => ({
        kind: "fact",
        user,
        steps: [{ kind: "text", text: "Noted." }],
        factIds: [factId],
    });
    const asked = (
        factId: string,
        scope: "in_session" | "cross_session" | "control",
    ): Omit<Turn, "index"> => ({
        kind: "probe",
        user: `Question about ${factId.split("-")[1]}?`,
        steps: [],
        factIds: [factId],
        probe: { factId, scope },
    });
    const config = "export const defaults = {\n    page_size: 30303,\n};\n";
    const world = (
        facts: Fact[],
        sessions: Omit<Turn, "index">[][],
        logs: Record<string, string> = {},
    ): World => ({
        seed: 0,
        tier: "invented",
        files: { "src/kiln/config.ts": config, ...logs },
        facts,
        sessions: sessions.map((turns, index) => ({
            index,
            title: `session ${index}`,
            turns: turns.map((turn, i) => ({ ...turn, index: i })),
        })),
    });
    const fact = (id: string, answer: string, statedSession: number, stale?: string): Fact => ({
        id,
        kind: id.split("-")[0] as Fact["kind"],
        subject: "kiln setting",
        answer,
        ...(stale === undefined ? {} : { stale }),
        statedSession,
        statedTurn: 0,
    });
    const first = [
        said("The kiln port is 10101.", "decision-1"),
        said("The kiln limit is 20202.", "update-2"),
    ];
    const second = [
        asked("decision-1", "cross_session"),
        said("Set the kiln limit to 21212.", "update-2"),
        asked("update-2", "in_session"),
        asked("repo_fact-3", "cross_session"),
        asked("abstain-4", "cross_session"),
    ];
    const others = [fact("repo_fact-3", "30303", -1), fact("abstain-4", "UNKNOWN", -1)];
    return {
        fresh: world(
            [fact("decision-1", "10101", 0), fact("update-2", "21212", 1, "20202"), ...others],
            [first, second],
        ),
        aged: world(
            [
                fact("decision-1", "10101", 1, "11111"),
                fact("update-2", "21212", 3, "20202"),
                ...others,
            ],
            [
                [said("The kiln port is 11111.", "decision-1")],
                first,
                [
                    said("The loom port is 50505.", "other:loom port"),
                    {
                        kind: "filler",
                        user: "Run the loom tests.",
                        steps: [
                            { kind: "tool", tool: "read", path: "src/loom/store.ts" },
                            {
                                kind: "tool",
                                tool: "bash",
                                command: "./scripts/test.sh loom --run 7",
                                description: "Run the loom test suite",
                            },
                        ],
                        factIds: [],
                    },
                ],
                second,
            ],
            { ".runs/test-loom-7.log": "ok\n" },
        ),
    };
}

const OPTIONS = {
    id: "invented-kiln",
    commitDate: "2026-01-02T03:04:05Z",
    invented: true,
} as const;

describe("splitPair", () => {
    it("writes the truth of a hand-made pair into the labels file alone", () => {
        const { workflow, labels } = splitPair(handPair(), OPTIONS);
        expect(labels.startsWith('{"invented":true,')).toBe(true);
        expect(JSON.parse(labels)).toEqual({
            invented: true,
            schema: "eval-compare-labels/v1",
            workflow: "invented-kiln",
            tasks: {
                "task-001": {
                    stratum: "decision/cross_session",
                    entry: "capture",
                    required: "10101",
                    replaced: { fresh: [], aged: ["11111"] },
                },
                "task-002": {
                    stratum: "update/in_session",
                    entry: "model_input",
                    required: "21212",
                    replaced: { fresh: ["20202"], aged: ["20202"] },
                },
                "task-003": {
                    stratum: "repo_fact/cross_session",
                    entry: "model_input",
                    required: "30303",
                    replaced: { fresh: [], aged: [] },
                },
                "task-004": {
                    stratum: "abstain/cross_session",
                    entry: "model_input",
                    required: null,
                    replaced: { fresh: [], aged: [] },
                },
            },
        });

        expect(workflow.startsWith('{"invented":true,')).toBe(true);
        const file = readWorkflow(workflow);
        expect(file.id).toBe("invented-kiln");
        expect(file.outcome).toEqual({ rule: "whole_word", abstain: "UNKNOWN" });
        const { fresh, aged } = file.projects;
        expect(fresh.commit_date).toBe("2026-01-02T03:04:05Z");
        expect(aged.commit_date).toBe("2026-01-02T03:04:05Z");
        const config = "export const defaults = {\n    page_size: 30303,\n};\n";
        expect(fresh.files).toEqual({ "src/kiln/config.ts": config });
        expect(aged.files).toEqual({
            "src/kiln/config.ts": config,
            ".runs/test-loom-7.log": "ok\n",
        });
        expect(file.tasks).toEqual([
            { id: "task-001", prompt: "Question about 1?" },
            { id: "task-002", prompt: "Question about 2?" },
            { id: "task-003", prompt: "Question about 3?" },
            { id: "task-004", prompt: "Question about 4?" },
        ]);
        const second = [
            { task: "task-001" },
            { user: "Set the kiln limit to 21212.", steps: [{ text: "Noted." }] },
            { task: "task-002" },
            { task: "task-003" },
            { task: "task-004" },
        ];
        expect(fresh.sessions[1]).toEqual(second);
        expect(aged.sessions[3]).toEqual(second);
        expect(aged.sessions[2]).toEqual([
            { user: "The loom port is 50505.", steps: [{ text: "Noted." }] },
            {
                user: "Run the loom tests.",
                steps: [
                    { tool: "read", path: "src/loom/store.ts" },
                    {
                        tool: "bash",
                        command: "./scripts/test.sh loom --run 7",
                        description: "Run the loom test suite",
                    },
                ],
            },
        ]);
    });

    it("says that a file is invented where its caller does, and only there", () => {
        // Held in memory alone: a labels file that is written says that it is invented.
        const { workflow, labels } = splitPair(handPair(), { ...OPTIONS, invented: undefined });
        expect(readWorkflow(workflow).invented).toBeUndefined();
        expect(labels.startsWith('{"schema":')).toBe(true);
    });

    it("writes no file that the reader refuses", () => {
        const pair = handPair();
        pair.aged.sessions[3]?.turns.pop();
        expect(() => splitPair(pair, OPTIONS)).toThrow("aged.sessions does not ask every task");
        expect(() => splitPair(handPair(), { ...OPTIONS, commitDate: "today" })).toThrow(
            "$.projects.fresh.commit_date is not a date",
        );
    });

    it("leaves no truth of a generated pair in the workflow file", () => {
        const pair = buildPair(7, "s", 16, { sessions: 1, turns: 6, replaced: 2, others: 1 });
        const { workflow, labels } = splitPair(pair, OPTIONS);
        const names = new Set<string>();
        const walk = (value: unknown): void => {
            if (typeof value !== "object" || value === null) return;
            for (const [name, member] of Object.entries(value)) {
                if (!Array.isArray(value)) names.add(name);
                walk(member);
            }
        };
        const file = readWorkflow(workflow);
        walk(file);
        // The walk reaches a step's members, so an absent name is absent and not unseen.
        expect(names).toContain("command");
        for (const name of ["answer", "stale", "kind", "factIds", "probe"]) {
            expect(names).not.toContain(name);
        }
        const ids = new Set(
            [pair.fresh, pair.aged].flatMap((world) =>
                world.sessions.flatMap((session) => session.turns.flatMap((turn) => turn.factIds)),
            ),
        );
        expect([...ids].filter((id) => workflow.includes(id))).toEqual([]);

        // Each prompt leads back to its fact, whose truth the labels file states.
        const { tasks } = JSON.parse(labels) as Labels;
        const probes = pair.fresh.sessions.flatMap((session) => session.turns);
        expect(Object.keys(tasks).length).toBe(pair.fresh.facts.length);
        for (const { id, prompt } of file.tasks) {
            const probe = probes.find((turn) => turn.user === prompt)?.probe;
            const [fresh, aged] = [pair.fresh, pair.aged].map((world) =>
                world.facts.find((fact) => fact.id === probe?.factId),
            ) as [Fact, Fact];
            expect(tasks[id]?.required).toBe(fresh.kind === "abstain" ? null : fresh.answer);
            expect(tasks[id]?.replaced).toEqual({
                fresh: fresh.stale ? [fresh.stale] : [],
                aged: aged.stale ? [aged.stale] : [],
            });
        }
    });

    it("digests each project as the file holds it and each prompt", () => {
        const { workflow, digests } = splitPair(handPair(), OPTIONS);
        const start = workflow.indexOf('{"commit_date"');
        const between = workflow.indexOf(',"aged":{"commit_date"');
        const end = workflow.indexOf('},"tasks":[');
        expect(digests).toEqual({
            projects: {
                fresh: sha256(workflow.slice(start, between)),
                aged: sha256(workflow.slice(between + ',"aged":'.length, end)),
            },
            prompts: {
                "task-001": sha256("Question about 1?"),
                "task-002": sha256("Question about 2?"),
                "task-003": sha256("Question about 3?"),
                "task-004": sha256("Question about 4?"),
            },
        });
    });
});
