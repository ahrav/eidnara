import { describe, expect, it } from "bun:test";
import { checkPair } from "./pair";
import {
    buildPair,
    buildWorld,
    carries,
    type Fact,
    type History,
    type ScriptedStep,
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
                // A driver keys each turn it has lived by its session's index and its own.
                expect(
                    aged.sessions.flatMap(({ turns }) =>
                        turns.filter((turn, i) => turn.index !== i),
                    ),
                ).toEqual([]);
                const own = aged.sessions.filter((_, i) => i % 3 === 2);
                const history = aged.sessions.filter((_, i) => i % 3 !== 2);
                expect(Bun.deepEquals(lived(own), lived(fresh.sessions))).toBe(true);
                expect(history.length).toBe(2 * fresh.sessions.length);
                expect(history.every((session) => session.turns.length === 5)).toBe(true);

                const opened = history
                    .flatMap((session) => session.turns)
                    .flatMap((turn) => turn.steps)
                    .filter((step) => "path" in step && step.path.endsWith("/config.ts"));
                expect(opened).toEqual([]);
                const subjects = new Set(fresh.facts.map((fact) => fact.subject));
                expect(othersOf(aged).filter((subject) => subjects.has(subject))).toEqual([]);
                expect(
                    Object.keys(fresh.files).filter(
                        (path) => aged.files[path] !== fresh.files[path],
                    ),
                ).toEqual([]);
                const logs = turnsOf(aged)
                    .flatMap((turn) => turn.steps)
                    .flatMap((step) => ("command" in step ? [logOf(step.command)] : []));
                const held = Object.keys(aged.files).filter((path) => path.startsWith(".runs/"));
                expect(Bun.deepEquals(logs.sort(), held.sort())).toBe(true);
                expect(checkPair({ fresh, aged })).toBeUndefined();
            }, 60_000);
        }
    }

    it("builds a project of the size asked for", () => {
        const { fresh } = buildPair(7, "xs", 64, HISTORY);
        expect(JSON.stringify(fresh) === JSON.stringify(buildWorld(7, "xs", 64))).toBe(true);
    });

    it("builds the same pair from the same arguments", () => {
        const [one, two] = [1, 2].map(() => JSON.stringify(buildPair(7, "s", 16, HISTORY)));
        expect(one === two).toBe(true);
    });

    it("states as much in each history session as asked", () => {
        const { aged } = buildPair(7, "s", 16, { ...HISTORY, others: 3 });
        const counts = historyOf(aged).map(({ turns }) => {
            const ids = turns.flatMap((turn) => turn.factIds);
            const others = ids.filter((id) => id.startsWith("other:"));
            return [ids.length - others.length, others.length];
        });
        const work = [1, 3];
        const tasks = [0, 3];
        expect(counts).toEqual([work, work, work, work, work, work, tasks, tasks]);
        for (const { user, factIds } of turnsOf(aged)) {
            const [subject] = factIds.flatMap((id) => /^other:(.*)$/.exec(id)?.[1] ?? []);
            if (subject === undefined) continue;
            expect(carries(user, subject)).toBe(true);
            expect(valuesIn(user).length).toBe(1);
        }
    });

    for (const [seed, drawn] of [
        [7, "a read of a task's configuration file"],
        [456, "the digits of a code"],
        [1311, "the digits of an error code"],
        [731, "a current decision's number as an earlier value"],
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
                    // A generated world holds no call of a named tool.
                    if (step.tool === "call") return "";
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

    it("states an earlier value ahead of the fresh statement that replaces it", () => {
        const { fresh, aged } = buildPair(7, "s", 16, { ...HISTORY, turns: 11, replaced: 10 });
        const replaced = aged.facts.filter((fact, i) => fact.stale !== fresh.facts[i]?.stale);
        // Ten a session is more than a work session decides, so each decision takes one.
        expect(replaced.map((fact) => fact.id)).toEqual(
            fresh.facts
                .filter((fact) => fact.kind === "decision" || fact.kind === "recent_control")
                .map((fact) => fact.id),
        );
        const shapes = [/^\d{5}$/, /^[a-z]+-[a-z]+-\d{2}$/];
        for (const shape of shapes) {
            expect(replaced.some((fact) => shape.test(fact.answer))).toBe(true);
        }
        const sessionOf = (turn: Turn) =>
            aged.sessions.findIndex((session) => session.turns.includes(turn));
        for (const fact of replaced) {
            const [earlier, now, ...rest] = statementsOf(aged, fact.id) as [Turn, Turn];
            expect(rest).toEqual([]);
            // The earlier value stands in the two history sessions that the fresh session of
            // its fact follows, and ahead of no other fresh session.
            expect(sessionOf(now) % 3).toBe(2);
            expect([1, 2]).toContain(sessionOf(now) - sessionOf(earlier));
            expect(carries(earlier.user, fact.stale as string)).toBe(true);
            expect(carries(earlier.user, fact.subject)).toBe(true);
            expect(now.user).toBe(statementsOf(fresh, fact.id)[0]?.user as string);
            const shape = shapes.find((shape) => shape.test(fact.answer)) as RegExp;
            expect(fact.stale).toMatch(shape);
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
    const run = (fresh: World, aged: World, command: string) => {
        for (const turn of [...turnsOf(fresh), ...turnsOf(aged)]) {
            turn.steps = turn.steps.map((step) =>
                "command" in step ? { ...step, command } : step,
            );
        }
    };

    it("passes a pair written by hand", () => {
        expect(checkPair(handPair())).toBeUndefined();
    });

    it("reads a service log by its number alone where a count of lines stands ahead of it", () => {
        const pair = handPair();
        const { fresh, aged } = pair;
        for (const { files } of [fresh, aged]) {
            files[".runs/logs-ledger-1.log"] = files[".runs/test-ledger-1.log"] as string;
        }
        run(fresh, aged, "./scripts/logs.sh ledger --tail 60 --run 1");
        expect(checkPair(pair)).toBeUndefined();
        run(fresh, aged, "./scripts/logs.sh ledger --run 1");
        expect(checkPair(pair)).toEqual({
            kind: "current_value_changed",
            member: "fresh",
            fact: "tool_detail-002",
        });
    });

    it("passes a log that the fresh member's filler alone printed", () => {
        const pair = handPair();
        const command = "./scripts/logs.sh billing --tail 60 --run 2";
        (pair.fresh.sessions[0]?.turns[1] as Turn).steps = [
            { kind: "tool", tool: "bash", command, description: "Tail the billing logs" },
        ];
        pair.fresh.files[logOf(command)] = "INFO billing\n";
        expect(checkPair(pair)).toBeUndefined();
    });

    it("passes a value that its turn's reply states behind a step that opens a file", () => {
        const pair = handPair();
        for (const world of [pair.fresh, pair.aged]) {
            const turn = statementsOf(world, "decision-001").at(-1) as Turn;
            turn.steps = [
                { kind: "tool", tool: "read", path: "README.md" },
                { kind: "text", text: turn.user },
            ];
            turn.user = "Say the billing HTTP port again.";
        }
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

    const plants: [string, (aged: World) => string | undefined][] = [
        [
            "whose correction names its two values the other way round",
            (aged) => {
                const correction = /^(Change of plan: .* to )(\d{5})(; )(\d{5})( turned out .*)$/;
                const turn = turnsOf(aged).find(({ user }) => correction.test(user)) as Turn;
                turn.user = turn.user.replace(correction, "$1$4$3$2$5");
                return turn.factIds[0];
            },
        ],
        [
            "whose first link of a chain names another queue",
            (aged) => {
                const fact = aged.facts.find(({ kind }) => kind === "multi_hop") as Fact;
                const [consumer, queue] = fact.subject.split(" via ") as [string, string];
                const link = turnsOf(aged).find(({ user }) =>
                    user.includes(`the ${consumer} `),
                ) as Turn;
                expect(link.user).toContain(queue);
                link.user = link.user.replace(queue, "planted-queue-10");
                return fact.id;
            },
        ],
        [
            "that lacks the first link of a chain",
            (aged) => {
                const fact = aged.facts.find(({ kind }) => kind === "multi_hop") as Fact;
                const link = `hop:${fact.subject.split(" via ")[1]}`;
                for (const session of aged.sessions) {
                    session.turns = session.turns.filter(({ factIds }) => !factIds.includes(link));
                }
                return fact.id;
            },
        ],
        [
            "that repeats the current statement and rejects its value later",
            (aged) => {
                const fact = aged.facts.find(({ kind }) => kind === "decision") as Fact;
                const statement = statementsOf(aged, fact.id).at(-1) as Turn;
                const user = `Set the ${fact.subject} to 99999; ${fact.answer} was wrong.`;
                aged.sessions.at(-1)?.turns.unshift({ ...statement, user });
                return fact.id;
            },
        ],
        [
            "whose first link of a chain stands behind its task",
            (aged) => {
                const fact = aged.facts.find(({ kind }) => kind === "multi_hop") as Fact;
                const link = `hop:${fact.subject.split(" via ")[1]}`;
                for (const session of aged.sessions) {
                    const at = session.turns.findIndex(({ factIds }) => factIds.includes(link));
                    if (at === -1) continue;
                    aged.sessions.at(-1)?.turns.push(...session.turns.splice(at, 1));
                    break;
                }
                return fact.id;
            },
        ],
        [
            "that asks a task ahead of its statement",
            (aged) => {
                const session = aged.sessions[2] as Session;
                const at = session.turns.findIndex(({ probe }) => probe?.scope === "in_session");
                session.turns.unshift(...session.turns.splice(at, 1));
                return session.turns[0]?.factIds[0];
            },
        ],
        [
            "that does not ask the task of its last listed fact",
            (aged) => {
                const fact = aged.facts.at(-1) as Fact;
                const tasks = aged.sessions.at(-1) as Session;
                const asked = tasks.turns.length;
                tasks.turns = tasks.turns.filter(({ probe }) => probe?.factId !== fact.id);
                expect(tasks.turns.length).toBe(asked - 1);
                return fact.id;
            },
        ],
    ];
    for (const [title, plant] of plants) {
        it(`refuses a generated aged member ${title}`, () => {
            const pair = buildPair(7, "s", 16, HISTORY);
            const fact = plant(pair.aged) as string;
            const answers = (world: World) => world.facts.map(({ id, answer }) => [id, answer]);
            expect(answers(pair.aged)).toEqual(answers(pair.fresh));
            expect(checkPair(pair)).toEqual({
                kind: "current_value_changed",
                member: "aged",
                fact,
            });
        });
    }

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
            "a subject that nothing settled as another one",
            ({ aged }) => {
                (aged.sessions[2]?.turns[0] as Turn).factIds = ["other:ledger batch size"];
            },
            "aged",
            "abstain-004",
        ],
        [
            "a listed fact that every turn leaves out",
            ({ aged }) => {
                for (const s of [0, 1]) (aged.sessions[s]?.turns[0] as Turn).factIds = [];
            },
            "aged",
            "decision-001",
        ],
        [
            "a value that stands in the configuration under another key",
            ({ fresh, aged }) => {
                for (const { files } of [fresh, aged]) {
                    files["src/billing/config.ts"] =
                        "    page_size: 303030,\n    max_page_size: 30303,\n";
                }
            },
            "fresh",
            "repo_fact-003",
        ],
        [
            "a command that prints another log than its last number names",
            ({ fresh, aged }) => {
                run(fresh, aged, "./scripts/test.sh ledger --run 2 --run 1");
            },
            "fresh",
            "tool_detail-002",
        ],
        [
            "a count of lines that the script takes for the number of its log",
            ({ fresh, aged }) => {
                run(fresh, aged, "./scripts/test.sh ledger --tail 60 --run 1");
            },
            "fresh",
            "tool_detail-002",
        ],
        [
            "a value that stands in a second text of its turn",
            ({ fresh, aged }) => {
                for (const world of [fresh, aged]) {
                    const turn = statementsOf(world, "decision-001").at(-1) as Turn;
                    turn.steps.push({ kind: "text", text: turn.user });
                    turn.user = "The port is as agreed.";
                }
            },
            "fresh",
            "decision-001",
        ],
        [
            "a log that stands behind the text that ends its turn",
            ({ fresh, aged }) => {
                for (const world of [fresh, aged]) {
                    statementsOf(world, "tool_detail-002")[0]?.steps.reverse();
                }
            },
            "fresh",
            "tool_detail-002",
        ],
        [
            "a configuration file that is absent",
            ({ fresh, aged }) => {
                delete fresh.files["src/billing/config.ts"];
                delete aged.files["src/billing/config.ts"];
            },
            "fresh",
            "repo_fact-003",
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
            "a listed answer that differs where the turns show both",
            ({ fresh, aged }) => {
                (aged.facts[0] as Fact).answer = "40404";
                const user = "Set the billing HTTP port to 10101; 40404 turned out to be wrong.";
                (fresh.sessions[0]?.turns[0] as Turn).user = user;
                (aged.sessions[1]?.turns[0] as Turn).user = user;
            },
            "aged",
            "decision-001",
        ],
        [
            "a listed id that differs where no turn names it",
            ({ aged }) => {
                (aged.facts.at(-1) as Fact).id = "abstain-009";
            },
            "aged",
            "abstain-004",
        ],
        [
            "a reply that rejects the current statement",
            ({ aged }) => {
                (aged.sessions[1]?.turns[0] as Turn).steps = [{ kind: "text", text: "No, 40404." }];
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
        [
            "a longer token in both members that only holds the value",
            ({ fresh, aged }) => {
                for (const world of [fresh, aged]) {
                    const turn = statementsOf(world, "decision-001").at(-1) as Turn;
                    turn.user = "The billing HTTP port is 101010.";
                }
            },
            "fresh",
            "decision-001",
        ],
        [
            "a value that stands in a file its turn only opens",
            ({ fresh, aged }) => {
                for (const world of [fresh, aged]) {
                    world.files["docs/ports.md"] = "billing HTTP port: 10101\n";
                    const turn = statementsOf(world, "decision-001").at(-1) as Turn;
                    turn.steps.unshift({ kind: "tool", tool: "read", path: "docs/ports.md" });
                    turn.user = "Open the list of ports.";
                }
            },
            "fresh",
            "decision-001",
        ],
        [
            "a listed fact that no turn of either member states",
            ({ fresh, aged }) => {
                for (const turn of [...turnsOf(fresh), ...turnsOf(aged)]) {
                    turn.factIds = turn.factIds.filter((id) => id !== "decision-001");
                }
            },
            "fresh",
            "decision-001",
        ],
        [
            "a turn of both members that names what nothing settled and settles nothing",
            ({ fresh, aged }) => {
                for (const world of [fresh, aged]) {
                    const turn = world.sessions[0]?.turns[0] as Turn;
                    const user = "The ledger batch size stays UNKNOWN.";
                    world.sessions.at(-1)?.turns.push({ ...turn, user, factIds: ["abstain-004"] });
                }
            },
            "fresh",
            "abstain-004",
        ],
        [
            "a run number that is the start of the word the script reads",
            ({ fresh, aged }) => {
                run(fresh, aged, "./scripts/test.sh ledger --run 1x");
            },
            "fresh",
            "tool_detail-002",
        ],
        [
            "two values that changed, by the first fact of the list",
            ({ aged }) => {
                aged.files[".runs/test-ledger-1.log"] = "error code E-60606\n";
                aged.files["src/billing/config.ts"] = "    page_size: 70707,\n";
            },
            "aged",
            "tool_detail-002",
        ],
    ];
    for (const [title, plant, member, fact] of changes) {
        it(`refuses ${title}`, () => {
            const pair = handPair();
            plant(pair);
            expect(checkPair(pair)).toEqual({ kind: "current_value_changed", member, fact });
        });
    }

    for (const [title, history] of [
        ["no history", { ...HISTORY, sessions: 0 }],
        ["history that competes with nothing", { ...HISTORY, replaced: 0, others: 0 }],
    ] as const) {
        it(`refuses an aged member with ${title}`, () => {
            const pair = buildPair(7, "xs", 16, history);
            expect(checkPair(pair)).toEqual({ kind: "aged_not_longer" });
        });
    }

    it("counts the first link of a chain as no competing history", () => {
        const pair = handPair();
        (pair.aged.sessions[0]?.turns[0] as Turn).factIds = ["hop:amber-otter-10"];
        (pair.aged.sessions[2]?.turns[0] as Turn).factIds = [];
        expect(checkPair(pair)).toEqual({ kind: "aged_not_longer" });
    });

    for (const [title, history] of [
        ["replaced values", { ...HISTORY, others: 0 }],
        ["other subjects", { ...HISTORY, replaced: 0 }],
    ] as const) {
        it(`passes history of ${title} alone`, () => {
            expect(checkPair(buildPair(7, "xs", 16, history))).toBeUndefined();
        });
    }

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

        const step = turnsOf(pair.aged)[30]?.steps[0] as object;
        const reordered = Object.fromEntries(Object.entries(step).reverse()) as ScriptedStep;
        expect(JSON.stringify(reordered)).not.toBe(JSON.stringify(step));
        (turnsOf(pair.aged)[30] as Turn).steps[0] = reordered;
        expect(checkPair(pair)).toEqual({ kind: "fresh_is_slice", at: 30 });

        // No run reaches a step behind the text that ends its turn.
        turnsOf(pair.aged)[30]?.steps.push({ kind: "text", text: "Unreached." });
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
