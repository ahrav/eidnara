/**
 * Seat h272 (outside, explore, system): a reader that knows no truth. The scripted model of the comparison is handed
 * the right value of each task and answers it wherever a request carries it, so the order and the marks of what a
 * memory means shows cannot move a score. This reader is handed a task's subject alone. It takes the statements of
 * the subject that a request shows, in the request's order, and believes the first of them or the last.
 *
 * As a program it replays the rule over requests that `outside-h272-same-task.ts` recorded:
 *
 *   bun scripts/outside-h272-reader.ts <labels.json> <a recorder's requests-*.jsonl> ...
 */
import { readFileSync } from "node:fs";
import { basename } from "node:path";
import { type ConverseBody, requestText } from "../src/ab-eval/gateway";

export type Rule = "first" | "last";

/** The subjects of the invented workflow's four tasks, in the order of the tasks. */
export const SUBJECTS = [
    "billing HTTP port",
    "ledger retry limit",
    "payouts Kafka topic",
    "notifier batch size",
];

/** The values that the request states for `subject`, in the request's order: `<subject> is|will be|to|= <value>`. */
export function stated(body: ConverseBody, subject: string): string[] {
    const escaped = subject.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    const statement = new RegExp(
        `${escaped}\\s+(?:is|will be|to|=)\\s+([A-Za-z0-9][A-Za-z0-9_-]*)`,
        "g",
    );
    return [...requestText(body).matchAll(statement)].map(([, value = ""]) => value);
}

/** The reader's answer: the value of the first or of the last statement, or the word of abstention. */
export function readAnswer(body: ConverseBody, subject: string, rule: Rule): string {
    const values = stated(body, subject);
    return (rule === "first" ? values[0] : values.at(-1)) ?? "UNKNOWN";
}

interface Label {
    required: string | null;
    replaced: { fresh: string[]; aged: string[] };
}

if (import.meta.main) {
    const [labelsFile = "", ...files] = process.argv.slice(2);
    const labels = JSON.parse(readFileSync(labelsFile, "utf8")).tasks as Record<string, Label>;
    const tasks = Object.keys(labels).sort();
    console.log("arm rule right stale answers");
    for (const file of files) {
        const arm = basename(file, ".jsonl").replace(/^requests-/, "");
        const age = arm.includes("-aged-") ? "aged" : "fresh";
        const rows = readFileSync(file, "utf8")
            .split("\n")
            .filter(Boolean)
            .map((row) => JSON.parse(row))
            .filter(({ caller, role }) => caller === "main" && role === "main");
        // The agent's last request of each of the last four turns is the one that a task's answer came to.
        const turns = [...new Set(rows.map(({ turn }) => turn as string))].slice(-tasks.length);
        for (const rule of ["first", "last"] as const) {
            let [right, stale] = [0, 0];
            const answers = turns.map((turn, i) => {
                const { body } = rows.filter((row) => row.turn === turn).at(-1);
                const answer = readAnswer(body, SUBJECTS[i] as string, rule);
                const { required, replaced } = labels[tasks[i] as string] as Label;
                if (answer === (required ?? "UNKNOWN")) right++;
                else if (replaced[age].includes(answer)) stale++;
                return answer;
            });
            console.log(`${arm} ${rule} ${right}/${tasks.length} ${stale} ${answers.join(",")}`);
        }
    }
}
