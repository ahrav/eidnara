/**
 * The starts of a comparison, from a journal beside the workflow's file that the command keeps by itself. So a run that is
 * thrown away and made again stands in the manifest of the one that is kept, with its cause and its end.
 */
import { appendFileSync, existsSync, readFileSync } from "node:fs";
import type { RunStated } from "./compare";

/** One start, as the manifest states it. */
export interface RunStart extends Pick<RunStated, "started_at" | "kind"> {
    cause: string;
    end?: string;
}

/** The end of a start that left no line of one. */
const NO_END = "no end was written: it was stopped from outside, or it still runs";

/** The starts that `journal` holds, in their order. Each is a line at its start and one at its end, of one `started_at`. */
export function startsIn(journal: string): RunStart[] {
    const starts = new Map<string, RunStart>();
    const text = existsSync(journal) ? readFileSync(journal, "utf8") : "";
    for (const of of text
        .split("\n")
        .filter(Boolean)
        .map((line): RunStart => JSON.parse(line)))
        starts.set(of.started_at, { end: NO_END, ...starts.get(of.started_at), ...of });
    return [...starts.values()];
}

export const addStart = (journal: string, of: Partial<RunStart>) =>
    appendFileSync(journal, `${JSON.stringify(of)}\n`);
