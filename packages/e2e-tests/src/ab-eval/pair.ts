import { carries, type Fact, type Turn, type World, type WorldPair } from "./world";

export type PairRefusal =
    /** `fact` is a fact's id, or the path of a repository file that the aged member changed. */
    | { kind: "current_value_changed"; member: keyof WorldPair; fact: string }
    | { kind: "aged_not_longer" }
    /** `at` is the aged member's turn, counted across its sessions, where the fresh run starts. */
    | { kind: "fresh_is_slice"; at: number };

/**
 * The first ground on which `pair` is no fresh and aged pair, or `undefined` for a sound one.
 * Each member's turns are replayed for the value they state last, since the two lists of facts
 * agree also where a turn states another value. The first link of a `multi_hop` fact is not replayed.
 */
export function checkPair({ fresh, aged }: WorldPair): PairRefusal | undefined {
    const listed = (fact?: Fact) =>
        JSON.stringify([fact?.id, fact?.kind, fact?.subject, fact?.answer]);
    for (let i = 0; i < Math.max(fresh.facts.length, aged.facts.length); i++) {
        const [was, is] = [fresh.facts[i], aged.facts[i]];
        if (listed(was) !== listed(is)) {
            const fact = (was ?? is)?.id as string;
            return { kind: "current_value_changed", member: "aged", fact };
        }
    }
    for (const [member, world] of [
        ["fresh", fresh],
        ["aged", aged],
    ] as const) {
        const last = new Map(statements(world).map(({ id, turn }) => [id, turn]));
        const changed = world.facts.find((fact) => !holds(world, fact, last));
        if (changed) return { kind: "current_value_changed", member, fact: changed.id };
    }
    const file = Object.keys(fresh.files).find(
        (path) => !path.startsWith(".runs/") && fresh.files[path] !== aged.files[path],
    );
    if (file !== undefined) return { kind: "current_value_changed", member: "aged", fact: file };

    const [freshTurns, agedTurns] = [flatTurns(fresh), flatTurns(aged)];
    if (
        aged.sessions.length <= fresh.sessions.length ||
        agedTurns.length <= freshTurns.length ||
        competing(aged) <= competing(fresh)
    ) {
        return { kind: "aged_not_longer" };
    }
    const at = agedTurns.findIndex((_, from) =>
        freshTurns.every((turn, i) => turn === agedTurns[from + i]),
    );
    return at === -1 ? undefined : { kind: "fresh_is_slice", at };
}

/** Each id that a fact turn names, with the turn, in the order the sessions are lived. */
function statements(world: World): { id: string; turn: Turn }[] {
    return world.sessions
        .flatMap((session) => session.turns)
        .filter((turn) => turn.kind === "fact")
        .flatMap((turn) => turn.factIds.map((id) => ({ id, turn })));
}

/** Whether `fact` is current in `world`, where `last` maps each id to the last turn that names it. */
function holds(world: World, fact: Fact, last: Map<string, Turn>): boolean {
    // History that states a current subject as another one settles or replaces its value.
    if (last.has(`other:${fact.subject}`)) return false;
    const turn = last.get(fact.id);
    if (fact.kind === "abstain") return turn === undefined;
    if (fact.kind === "repo_fact") {
        const config = world.files[`src/${fact.subject.split(" ")[0]}/config.ts`];
        return config !== undefined && carries(config, fact.answer);
    }
    return turn !== undefined && shows(world, turn, fact.answer);
}

/** Whether `turn` shows `value` in its text or in the log file that its `bash` step prints. */
function shows(world: World, turn: Turn, value: string): boolean {
    const texts = turn.steps.map((step) => {
        if (step.kind === "text") return step.text;
        if (step.tool === "read") return "";
        const run = /^\.\/scripts\/(test|logs)\.sh (\S+) .*--run (\d+)$/.exec(step.command);
        return (run && world.files[`.runs/${run[1]}-${run[2]}-${run[3]}.log`]) ?? "";
    });
    return [turn.user, ...texts].some((text) => carries(text, value));
}

/**
 * How many statements of `world` are of another subject or of a value since replaced. A fresh
 * world counts its own `update` facts here, so an aged one must hold more than it.
 */
function competing(world: World): number {
    const facts = new Map(world.facts.map((fact) => [fact.id, fact]));
    return statements(world).filter(({ id, turn }) => {
        const fact = facts.get(id);
        return fact ? !shows(world, turn, fact.answer) : id.startsWith("other:");
    }).length;
}

/** The turns across sessions, each as the text a model is given, with no index and no id. */
function flatTurns(world: World): string[] {
    return world.sessions
        .flatMap((session) => session.turns)
        .map((turn) => JSON.stringify([turn.user, turn.steps]));
}
