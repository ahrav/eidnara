import { describe, expect, it } from "bun:test";
import { checkPair } from "./pair";
import {
    buildPair,
    buildWorld,
    carries,
    type Fact,
    type History,
    type Session,
    TIERS,
    type Turn,
    type World,
    type WorldPair,
} from "./world";

const HISTORY: History = { sessions: 2, turns: 5, replaced: 1, others: 1 };

const turnsOf = (world: World): Turn[] => world.sessions.flatMap((session) => session.turns);
const statementsOf = (world: World, id: string): Turn[] =>
    turnsOf(world).filter((turn) => turn.kind === "fact" && turn.factIds.includes(id));
const othersOf = (world: World): string[] =>
    turnsOf(world)
        .flatMap((turn) => turn.factIds)
        .filter((id) => id.startsWith("other:"))
        .map((id) => id.slice("other:".length));
const historyOf = (world: World): Session[] => world.sessions.filter((_, i) => i % 3 !== 2);
const valuesIn = (text: string): string[] => text.match(/\d{5}|[a-z]+-[a-z]+-\d{2}/g) ?? [];
const logOf = (command: string): string => {
    const run = /^\.\/scripts\/(?:(test)\.sh (\S+)|(logs)\.sh (\S+) --tail 60) --run (\d+)$/.exec(
        command,
    );
    if (!run) throw new Error(`no log of ${command}`);
    return `.runs/${run[1] ?? run[3]}-${run[2] ?? run[4]}-${run[5]}.log`;
};
const lived = (sessions: Session[]) => sessions.map(({ title, turns }) => ({ title, turns }));

describe("buildPair", () => {
    for (const tier of Object.keys(TIERS)) {
        for (const seed of [7, 21]) {
            it(`ages tier ${tier} seed ${seed} and leaves the fresh world's bytes alone`, () => {
                const { fresh, aged } = buildPair(seed, tier, 16, HISTORY);
                // Compared as booleans, since a failed match would print both worlds.
                expect(JSON.stringify(fresh) === JSON.stringify(buildWorld(seed, tier, 16))).toBe(
                    true,
                );

                // Two history sessions of five turns stand ahead of each fresh session, which
                // the aged member holds as the fresh one states it.
                expect(aged.sessions.map((session) => session.index)).toEqual(
                    aged.sessions.map((_, i) => i),
                );
                const own = aged.sessions.filter((_, i) => i % 3 === 2);
                const history = aged.sessions.filter((_, i) => i % 3 !== 2);
                expect(Bun.deepEquals(lived(own), lived(fresh.sessions))).toBe(true);
                expect(history.length).toBe(2 * fresh.sessions.length);
                expect(history.every((session) => session.turns.length === 5)).toBe(true);

                const subjects = new Set(fresh.facts.map((fact) => fact.subject));
                expect(othersOf(aged).filter((subject) => subjects.has(subject))).toEqual([]);
                expect(
                    Object.keys(fresh.files).filter(
                        (path) => aged.files[path] !== fresh.files[path],
                    ),
                ).toEqual([]);
                const runs = turnsOf(aged)
                    .flatMap((turn) => turn.steps)
                    .filter((step) => step.kind === "tool" && step.tool === "bash");
                expect(
                    Object.keys(aged.files).filter((path) => path.startsWith(".runs/")).length,
                ).toBe(runs.length);
                expect(checkPair({ fresh, aged })).toBeUndefined();
            }, 60_000);
        }
    }

    it("builds the same pair from the same arguments", () => {
        const [one, two] = [1, 2].map(() => JSON.stringify(buildPair(7, "s", 16, HISTORY)));
        expect(one === two).toBe(true);
    });

    it("states no current value in history", () => {
        const { fresh, aged } = buildPair(7, "s", 16, { ...HISTORY, others: 3 });
        const current = fresh.facts.map((fact) => fact.answer);
        // Three work sessions and the session of tasks, two history sessions ahead of each.
        expect(othersOf(aged).length).toBe(24);
        for (const turn of aged.sessions.filter((_, i) => i % 3 !== 2).flatMap((s) => s.turns)) {
            if (turn.kind === "fact") {
                expect(current.filter((value) => carries(turn.user, value))).toEqual([]);
            }
        }
    });

    for (const [seed, drawn] of [
        [7, "a read of a task's configuration file"],
        [456, "the digits of a code"],
    ] as const) {
        it(`shows no current value in history where seed ${seed} draws ${drawn}`, () => {
            const { fresh, aged } = buildPair(seed, "s", 16, HISTORY);
            const current = fresh.facts.map((fact) => fact.answer);
            const evalCoreCarries = (text: string, value: string) =>
                new RegExp(`(?<![A-Za-z0-9_])${value}(?![A-Za-z0-9_])`).test(text);
            for (const turn of historyOf(aged).flatMap((session) => session.turns)) {
                const shown = turn.steps.map((step) => {
                    if (step.kind === "text") return step.text;
                    if (step.tool === "read") return aged.files[step.path] as string;
                    expect(step.command).toMatch(/ --run \d{6}$/);
                    return aged.files[logOf(step.command)] as string;
                });
                const text = [turn.user, ...shown].join("\n");
                expect(current.filter((value) => evalCoreCarries(text, value))).toEqual([]);
                for (const value of turn.kind === "fact" ? valuesIn(turn.user) : []) {
                    expect(current.filter((answer) => evalCoreCarries(answer, value))).toEqual([]);
                }
            }
        });
    }

    it("replaces as many values a history session as asked", () => {
        const { fresh, aged } = buildPair(7, "s", 16, HISTORY);
        // Two history sessions ahead of each of three work sessions, one value in each. The
        // session of tasks states no decision to replace.
        expect(aged.facts.filter((fact, i) => fact.stale !== fresh.facts[i]?.stale).length).toBe(6);
    });

    it("states an earlier value ahead of the fresh statement that replaces it", () => {
        const { fresh, aged } = buildPair(7, "s", 16, { ...HISTORY, turns: 11, replaced: 10 });
        const replaced = aged.facts.filter((fact, i) => fact.stale !== fresh.facts[i]?.stale);
        // Ten a session is more than a work session decides, so each decision takes one.
        expect(replaced.map((fact) => fact.id)).toEqual(
            fresh.facts
                .filter((fact) => fact.kind === "decision" || fact.kind === "recent_control")
                .map((fact) => fact.id),
        );
        for (const fact of replaced) {
            const [earlier, now, ...rest] = statementsOf(aged, fact.id) as [Turn, Turn];
            expect(rest).toEqual([]);
            expect(carries(earlier.user, fact.stale as string)).toBe(true);
            expect(carries(earlier.user, fact.subject)).toBe(true);
            expect(now.user).toBe(statementsOf(fresh, fact.id)[0]?.user as string);
            expect(/^\d{5}$/.test(fact.stale as string)).toBe(/^\d{5}$/.test(fact.answer));
        }
    });

    it("points each aged fact at the turns that state it in the fresh member", () => {
        const { fresh, aged } = buildPair(7, "s", 16, HISTORY);
        const at = (world: World, session = -1, turn = -1) =>
            world.sessions[session]?.turns[turn]?.user;
        const stated = (world: World) =>
            world.facts.map((fact) => [
                fact.id,
                at(world, fact.statedSession, fact.statedTurn),
                at(world, fact.firstSession, fact.firstTurn),
            ]);
        expect(stated(aged)).toEqual(stated(fresh));
        // Two work sessions leave a value for the next one to replace and a queue to look up.
        expect(stated(aged).filter(([, , first]) => first !== undefined).length).toBe(4);
    });

    it("refuses counts that no history session can hold", () => {
        expect(() => buildPair(7, "xs", 16, { ...HISTORY, turns: 1 })).toThrow(/cannot hold/);
        expect(() => buildPair(7, "xs", 16, { ...HISTORY, sessions: -1 })).toThrow(/at least 0/);
        expect(() => buildPair(7, "xs", 16, { ...HISTORY, others: 0.5 })).toThrow(/at least 0/);
    });
});

/** An invented pair written by hand: two fresh sessions, and a history session ahead of each. */
function handPair(): WorldPair {
    const said = (user: string, ...factIds: string[]): Turn => ({
        index: 0,
        kind: factIds.length > 0 ? "fact" : "filler",
        user,
        steps: [{ kind: "text", text: "Noted." }],
        factIds,
    });
    const ran: Turn = {
        ...said("Run the ledger tests.", "tool_detail-002"),
        steps: [
            {
                kind: "tool",
                tool: "bash",
                command: "./scripts/test.sh ledger --run 1",
                description: "Run the ledger test suite",
            },
            { kind: "text", text: "1 failed." },
        ],
    };
    const fact = (id: string, subject: string, answer: string): Fact => ({
        id,
        kind: id.slice(0, id.lastIndexOf("-")) as Fact["kind"],
        subject,
        answer,
        statedSession: -1,
        statedTurn: -1,
    });
    const world = (...sessions: Turn[][]): World => ({
        seed: 0,
        tier: "invented",
        files: {
            "README.md": "# Invented\n",
            "src/billing/config.ts": "export const defaults = {\n    page_size: 30303,\n};\n",
            ".runs/test-ledger-1.log": "panicked: assertion failed with error code E-20202\n",
        },
        facts: [
            fact("decision-001", "billing HTTP port", "10101"),
            fact("tool_detail-002", "ledger rounds_fx_amounts_1", "E-20202"),
            fact("repo_fact-003", "billing page_size", "30303"),
            fact("abstain-004", "ledger batch size", "UNKNOWN"),
        ],
        sessions: sessions.map((turns, index) => ({
            index,
            title: `session ${index}`,
            turns: turns.map((turn, i) => ({ ...structuredClone(turn), index: i })),
        })),
    });
    const first = [said("The billing HTTP port is 10101.", "decision-001"), said("Go on.")];
    const second = [ran];
    return {
        fresh: world(first, second),
        aged: world(
            [said("The billing HTTP port is 40404.", "decision-001")],
            first,
            [said("The notifier retry limit is 50505.", "other:notifier retry limit")],
            second,
        ),
    };
}

describe("checkPair", () => {
    it("passes a pair written by hand", () => {
        expect(checkPair(handPair())).toBeUndefined();
    });

    it("passes a log that the fresh member's filler alone printed", () => {
        const pair = handPair();
        pair.fresh.files[".runs/logs-billing-2.log"] = "INFO billing\n";
        expect(checkPair(pair)).toBeUndefined();
    });

    it("refuses a generated pair whose aged member states another value last", () => {
        const pair = buildPair(7, "xs", 16, HISTORY);
        const fact = pair.aged.facts.find((fact) => fact.kind === "recent_control") as Fact;
        const last = statementsOf(pair.aged, fact.id).at(-1) as Turn;
        const planted = last.user.replace(fact.answer, "planted-value-10");
        expect(planted).not.toBe(last.user);
        last.user = planted;
        const listed = (world: World) =>
            world.facts.map(({ id, kind, subject, answer }) => [id, kind, subject, answer]);
        expect(listed(pair.aged)).toEqual(listed(pair.fresh));
        expect(checkPair(pair)).toEqual({
            kind: "current_value_changed",
            member: "aged",
            fact: fact.id,
        });
    });

    const changes: [string, (pair: WorldPair) => void, "fresh" | "aged", string][] = [
        [
            "a longer token that only holds the value",
            ({ aged }) => {
                (aged.sessions[1]?.turns[0] as Turn).user = "The billing HTTP port is 101010.";
            },
            "aged",
            "decision-001",
        ],
        [
            "history that states an earlier value behind the current one",
            ({ aged }) => {
                aged.sessions.push(aged.sessions.shift() as Session);
            },
            "aged",
            "decision-001",
        ],
        [
            "a log file that shows another value",
            ({ aged }) => {
                aged.files[".runs/test-ledger-1.log"] = "error code E-60606\n";
            },
            "aged",
            "tool_detail-002",
        ],
        [
            "a configuration file that holds another value",
            ({ aged }) => {
                aged.files["src/billing/config.ts"] = "    page_size: 70707,\n";
            },
            "aged",
            "repo_fact-003",
        ],
        [
            "a value for what nothing settled",
            ({ aged }) => {
                (aged.sessions[2]?.turns[0] as Turn).factIds = ["abstain-004"];
            },
            "aged",
            "abstain-004",
        ],
        [
            "a fresh member that states another value",
            ({ fresh }) => {
                (fresh.sessions[0]?.turns[0] as Turn).user = "The billing HTTP port is 80808.";
            },
            "fresh",
            "decision-001",
        ],
        [
            "a current subject stated as another one",
            ({ aged }) => {
                (aged.sessions[2]?.turns[0] as Turn).factIds = ["other:billing HTTP port"];
            },
            "aged",
            "decision-001",
        ],
        [
            "a listed answer that differs where the turns agree with the list",
            ({ aged }) => {
                (aged.facts[0] as Fact).answer = "40404";
                (aged.sessions[1]?.turns[0] as Turn).user = "The billing HTTP port is 40404.";
            },
            "aged",
            "decision-001",
        ],
        [
            "a listed id that differs where the turns agree with the list",
            ({ aged }) => {
                (aged.facts[0] as Fact).id = "decision-009";
                for (const s of [0, 1]) {
                    (aged.sessions[s]?.turns[0] as Turn).factIds = ["decision-009"];
                }
            },
            "aged",
            "decision-001",
        ],
        [
            "a listed kind that differs",
            ({ aged }) => {
                (aged.facts[0] as Fact).kind = "rationale";
            },
            "aged",
            "decision-001",
        ],
        [
            "a listed subject that differs",
            ({ aged }) => {
                (aged.facts[0] as Fact).subject = "billing retry limit";
            },
            "aged",
            "decision-001",
        ],
        [
            "a listed fact that the fresh member lacks",
            ({ aged }) => {
                const last = aged.facts.at(-1) as Fact;
                aged.facts.push({ ...last, id: "abstain-005", subject: "ledger queue" });
            },
            "aged",
            "abstain-005",
        ],
        [
            "a listed fact that is absent",
            ({ aged }) => {
                aged.facts.pop();
            },
            "aged",
            "abstain-004",
        ],
        [
            "a repository file that differs",
            ({ aged }) => {
                aged.files["README.md"] = "# Another\n";
            },
            "aged",
            "README.md",
        ],
        [
            "a repository file that is absent",
            ({ aged }) => {
                delete aged.files["README.md"];
            },
            "aged",
            "README.md",
        ],
    ];
    for (const [title, plant, member, fact] of changes) {
        it(`refuses ${title}`, () => {
            const pair = handPair();
            plant(pair);
            expect(checkPair(pair)).toEqual({ kind: "current_value_changed", member, fact });
        });
    }

    it("refuses an aged member with no history, or with history that competes with nothing", () => {
        for (const history of [
            { ...HISTORY, sessions: 0 },
            { ...HISTORY, replaced: 0, others: 0 },
        ]) {
            expect(checkPair(buildPair(7, "xs", 16, history))).toEqual({ kind: "aged_not_longer" });
        }
    });

    it("passes history of replaced values alone, and of other subjects alone", () => {
        for (const history of [
            { ...HISTORY, others: 0 },
            { ...HISTORY, replaced: 0 },
        ]) {
            expect(checkPair(buildPair(7, "xs", 16, history))).toBeUndefined();
        }
    });

    it("refuses an aged member of as many sessions, and one of as many turns", () => {
        const joined = handPair();
        const [h1, s1, h2, s2] = joined.aged.sessions as [Session, Session, Session, Session];
        joined.aged.sessions = [
            { ...s1, turns: [...h1.turns, ...s1.turns] },
            { ...s2, turns: [...h2.turns, ...s2.turns] },
        ];
        expect(checkPair(joined)).toEqual({ kind: "aged_not_longer" });

        const padded = handPair();
        const filler = padded.fresh.sessions[0]?.turns[1] as Turn;
        padded.fresh.sessions[0]?.turns.push(filler, filler);
        expect(checkPair(padded)).toEqual({ kind: "aged_not_longer" });
    });

    it("refuses history that stands whole ahead of the first fresh session", () => {
        const pair = buildPair(7, "xs", 16, HISTORY);
        const { sessions } = pair.aged;
        pair.aged.sessions = [
            ...sessions.filter((_, i) => i % 3 !== 2),
            ...sessions.filter((_, i) => i % 3 === 2),
        ];
        // Two history sessions of five turns ahead of each of three fresh sessions.
        expect(checkPair(pair)).toEqual({ kind: "fresh_is_slice", at: 30 });
    });

    it("refuses a fresh run at the aged member's start, whatever its sessions and indexes", () => {
        const pair = handPair();
        const [, s1, h2, s2] = pair.aged.sessions as [Session, Session, Session, Session];
        const joined = [...s1.turns, ...s2.turns].map((turn, index) => ({ ...turn, index }));
        pair.aged.sessions = [{ ...s1, turns: joined }, h2, { ...h2, turns: [] }];
        expect(checkPair(pair)).toEqual({ kind: "fresh_is_slice", at: 0 });
    });
});
