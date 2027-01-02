/**
 * A count over worlds that the tree's own generator makes under seeds of the seat's choosing: for each task whose
 * evidence an earlier session states, whether the needed value stands, as a whole word, in what the harness alone is
 * given in the asking session all the same: the task's prompt, the prompts of the tasks ahead of it, and the words,
 * the read files and the printed logs of that session's turns ahead of it. Such a task is background in the sense of
 * `background_inputs`. It reads no run and starts nothing.
 *
 *   bun outside-h672/check-generated-background.ts
 */
import { readWorkflow, splitPair, type WorkflowTurn } from "../src/ab-eval/workflow";
import { buildPair, carries } from "../src/ab-eval/world";

const HISTORY = { sessions: 2, turns: 12, replaced: 2, others: 2 };
const LOG = /^\.\/scripts\/(test(?!.* --t)|logs(?=.* --t))\.sh (\S+)(?: --tail \d+)? --run (\d+)$/;

console.log("| tier | seed | age | tasks | with a value from an earlier session | of those, value in the prompt | value elsewhere in what the asking session shows | tasks with nothing settled |");
console.log("| --- | --- | --- | --- | --- | --- | --- | --- |");
for (const [tier, seeds] of [
    ["xs", [672001, 672002, 672003, 672004, 672005, 672006, 672007, 672008]],
    ["s", [672011, 672012, 672013, 672014]],
    ["m", [672021, 672022]],
] as const) {
    for (const seed of seeds) {
        const pair = buildPair(seed, tier, 16, HISTORY);
        const split = splitPair(pair, { id: `h672-generated-${tier}-${seed}`, commitDate: "2026-01-02T03:04:05Z", invented: true });
        const workflow = readWorkflow(split.workflow);
        const labels = JSON.parse(split.labels).tasks as Record<string, { entry: string; required: string | null }>;
        const prompts = new Map(workflow.tasks.map(({ id, prompt }) => [id, prompt]));
        for (const age of ["fresh", "aged"] as const) {
            const { files, sessions } = workflow.projects[age];
            let [fromEarlier, inPrompt, elsewhere, unsettled] = [0, 0, 0, 0];
            for (const session of sessions) {
                // What the asking session has shown ahead of each task, as a harness without memory sends it on.
                const shown: string[] = [];
                for (const turn of session as WorkflowTurn[]) {
                    if (!("task" in turn)) {
                        shown.push(turn.user);
                        for (const step of turn.steps) {
                            if ("text" in step) shown.push(step.text);
                            else if (step.tool === "read") shown.push(files[step.path] ?? "");
                            else {
                                const run = LOG.exec(step.command);
                                shown.push(step.command, (run && files[`.runs/${run[1]}-${run[2]}-${run[3]}.log`]) ?? "");
                            }
                        }
                        continue;
                    }
                    const label = labels[turn.task];
                    const prompt = prompts.get(turn.task) ?? "";
                    if (label?.required === null) unsettled++;
                    if (label?.entry === "capture" && label.required !== null) {
                        fromEarlier++;
                        if (carries(prompt, label.required)) inPrompt++;
                        else if (shown.some((text) => carries(text, label.required as string))) elsewhere++;
                    }
                    shown.push(prompt);
                }
            }
            console.log(`| ${tier} | ${seed} | ${age} | ${workflow.tasks.length} | ${fromEarlier} | ${inPrompt} | ${elsewhere} | ${unsettled} |`);
        }
    }
}
