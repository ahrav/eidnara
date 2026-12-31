// The outside seat h419's second day, which is not of its making: a pair of the repository's own generator of worlds
// (`buildPair` of `packages/e2e-tests/src/ab-eval/world.ts`, tier `xs`), split into a workflow and its labels by the
// tree's `splitPair`, with the scripted model's truth read from the pair's facts. The agent writes no memory there.
import type { GivenInputs } from "../../packages/e2e-tests/src/ab-eval/compare";
import type { ScriptedTruth } from "../../packages/e2e-tests/src/ab-eval/scripted-model";
import {
    type Labels,
    readWorkflow,
    splitPair,
    type Workflow,
} from "../../packages/e2e-tests/src/ab-eval/workflow";
import { buildPair, type Fact } from "../../packages/e2e-tests/src/ab-eval/world";
import { inputsOf } from "./day";

/** The words of a task's subject as its prompt holds them, for a search. */
function queryOf({ kind, subject }: Fact, prompt: string): string {
    const [first = "", second = ""] = subject.split(" ");
    const tries =
        kind === "tool_detail"
            ? [second]
            : kind === "repo_fact"
              ? [`${second} in src/${first}/config.ts`]
              : kind === "multi_hop"
                ? [subject.split(" via ")[0] as string]
                : kind === "constraint"
                  ? [subject.replace(" -> ", " needs data from ")]
                  : kind === "rationale"
                    ? [subject.replace(" uses ", " onto ")]
                    : [subject];
    const found = [...tries, subject].find((words) => words !== "" && prompt.includes(words));
    // The question itself stands in every prompt.
    return (
        found ?? prompt.replace(/^Quick question about this project: /, "").split("? ")[0] ?? prompt
    );
}

export function makeWorldDay(
    seed: number,
    harness: "opencode" | "pi",
    window: number,
    without: string[],
    tier = "xs",
    /** The outside seat h449: files that each project holds beside the pair's own, by path, as the seat's day takes them. */
    projectFiles: Record<string, string> = {},
): { workflow: Workflow; labels: Labels; truth: ScriptedTruth; inputs: GivenInputs } {
    const pair = buildPair(seed, tier, 16, { sessions: 1, turns: 5, replaced: 1, others: 1 });
    const split = splitPair(pair, {
        id: `h419-world-${tier}-${seed}`,
        commitDate: "2026-01-02T03:04:05Z",
        invented: true,
    });
    const workflow = readWorkflow(split.workflow);
    for (const project of [workflow.projects.fresh, workflow.projects.aged])
        Object.assign(project.files, projectFiles);
    const labels = JSON.parse(split.labels) as Labels;
    const facts = new Map(pair.fresh.facts.map((fact) => [fact.id, fact]));
    const asked = pair.fresh.sessions.flatMap(({ turns }) => turns.filter(({ probe }) => probe));
    const tasks = workflow.tasks.map(({ id, prompt }) => {
        const turn = asked.find(({ user }) => user === prompt);
        const fact = facts.get(turn?.probe?.factId ?? "") as Fact;
        const label = labels.tasks[id];
        if (!fact || !label) throw new Error(`the pair holds no fact of ${id}`);
        const replaced = [...new Set([...label.replaced.fresh, ...label.replaced.aged])];
        return { prompt, query: queryOf(fact, prompt), required: label.required, replaced };
    });
    // What the user typed as a statement, in either project: a turn of a fact whose steps are a text alone.
    const typed = [pair.fresh, pair.aged].flatMap(({ sessions }) =>
        sessions.flatMap(({ turns }) =>
            turns
                .filter(
                    ({ kind, steps }) => kind === "fact" && steps.every((s) => s.kind === "text"),
                )
                .map(({ user }) => user),
        ),
    );
    const truth: ScriptedTruth = {
        abstain: "UNKNOWN",
        tasks,
        captures: [...new Set(typed)].map((quote) => ({ category: "PROJECT_RULES", quote })),
    };
    return { workflow, labels, truth, inputs: inputsOf(harness, window, without) };
}
