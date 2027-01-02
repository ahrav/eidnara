/**
 * The starts of a comparison, from a journal beside the workflow's file that the command keeps by itself. So a run that is
 * thrown away and made again stands in the manifest of the one that is kept, with its cause and its end.
 */
import { constants } from "node:fs";
import type { RunStated } from "./compare";
import { appendLine, readUnlinked } from "./keyed-log";

/** One start, as the manifest states it. */
export interface RunStart extends Pick<RunStated, "started_at" | "kind"> {
    cause: string;
    end?: string;
}

/** One start, as the journal holds it: two can begin in one instant, and another workflow can take the file's place. */
export type JournalStart = RunStart & { id: string; workflow: string };

/** The end of a start that left no line of one. */
const NO_END = "no end was written: it was stopped from outside, or it still runs";

const areTexts = (...values: unknown[]) => values.every((value) => typeof value === "string");

/**
 * The starts of `workflow` that `journal` holds, in the order of their lines. Each is a line at its start and one at its
 * end, of one `id`. Any other line is refused by its place, a cut one too: with it a start would go unnamed.
 */
export function startsIn(journal: string, workflow: string): JournalStart[] {
    const starts = new Map<unknown, JournalStart>();
    let text = "";
    try {
        text = readUnlinked(journal).toString("utf8");
    } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
    }
    const take = (line: string) => {
        const { id, end, ...of } = JSON.parse(line);
        const begun = starts.get(id);
        const isEnd = areTexts(end) && begun?.end === NO_END && Object.keys(of).length === 0;
        const isStart = areTexts(id, of.started_at, of.cause, of.workflow) && end === undefined;
        if (isEnd) begun.end = end;
        else if (isStart && !begun) starts.set(id, { ...of, id, end: NO_END });
        else throw new Error("neither");
    };
    for (const [at, line] of text.split("\n").entries())
        try {
            if (line || at < text.split("\n").length - 1) take(line);
        } catch {
            throw new Error(`${journal}:${at + 1} is no start of a comparison and no end of one`);
        }
    return [...starts.values()].filter((of) => of.workflow === workflow);
}

/** Makes the journal where none stands. */
export const addStart = (journal: string, start: JournalStart) =>
    appendLine(journal, start, constants.O_CREAT);

export const addEnd = (journal: string, { id }: JournalStart, end: string) =>
    appendLine(journal, { id, end });
