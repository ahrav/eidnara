/** What the run prints: each step with its commands, what came, and how long it took, for a person to read. */
import { appendFileSync, writeFileSync } from "node:fs";

/** A step came out otherwise than it should. */
export class Red extends Error {}

export interface StepResult {
    readonly name: string;
    readonly state: "ok" | "red" | "not run" | "before";
    readonly why?: string;
}

const MOST_LINES = 24;

/** The lines of an output that a person reads: none that is empty or drawn twice, and the middle of a long one left out. */
function shown(output: string): string[] {
    const lines = output
        .split("\n")
        .map((line) => line.trimEnd())
        .filter((line, at, all) => line !== "" && line !== all[at - 1]);
    if (lines.length <= MOST_LINES) return lines;
    const half = MOST_LINES / 2;
    return [
        ...lines.slice(0, half),
        `... ${lines.length - MOST_LINES} lines more ...`,
        ...lines.slice(-half),
    ];
}

export class Report {
    readonly steps: StepResult[] = [];
    private readonly began = Date.now();

    constructor(
        private readonly file: string,
        /** The steps that an earlier run of this home has done, where that run was stopped on the way. */
        private readonly before: readonly string[],
        /** The step behind which this run stops. */
        private readonly until: string | undefined,
    ) {
        writeFileSync(file, "");
    }

    /** Whether the step that the run was to stop behind is over. */
    get isStopped(): boolean {
        return this.until !== undefined && this.steps.some(({ name }) => name === this.until);
    }

    line(text = ""): void {
        console.log(text);
        appendFileSync(this.file, `${text}\n`);
    }
    note(text: string): void {
        for (const line of text.split("\n")) this.line(`  ${line}`);
    }
    command(
        command: string,
        came: { status: number | undefined; seconds: number; output: string },
    ): void {
        this.line(`  $ ${command}`);
        for (const line of shown(came.output)) this.line(`  | ${line}`);
        this.line(`  ended with ${came.status ?? "no status"} after ${came.seconds.toFixed(1)} s`);
    }

    /** Runs one step. It is not run where one that it `needs` did not come out well. */
    async step(
        name: string,
        title: string,
        needs: readonly string[],
        body: () => Promise<void>,
    ): Promise<boolean> {
        if (this.isStopped) return false;
        if (this.before.includes(name)) {
            this.steps.push({ name, state: "before", why: "an earlier run of this home did it" });
            return true;
        }
        const stands = ["ok", "before"];
        const missing = needs.find(
            (need) => !stands.includes(this.steps.find((step) => step.name === need)?.state ?? ""),
        );
        this.line();
        this.line(`== ${name}: ${title}`);
        if (missing !== undefined) {
            this.line(`-- not run: it needs the step ${missing}`);
            this.steps.push({ name, state: "not run", why: `it needs the step ${missing}` });
            return false;
        }
        const from = Date.now();
        const took = () => `${((Date.now() - from) / 1_000).toFixed(1)} s`;
        try {
            await body();
            this.line(`-- ok: ${name}, ${took()}`);
            this.steps.push({ name, state: "ok" });
            return true;
        } catch (error) {
            const why =
                error instanceof Red
                    ? error.message
                    : `${error instanceof Error ? error.stack : error}`;
            this.line(`-- RED: ${name}: ${why}`);
            this.line(`-- after ${took()}`);
            this.steps.push({ name, state: "red", why: why.split("\n", 1)[0] as string });
            return false;
        }
    }

    /** The last lines: each step's state, what the run was told to leave out, and 0 or 1 for the run. */
    end(leftOut: readonly string[] = []): number {
        const minutes = ((Date.now() - this.began) / 60_000).toFixed(1);
        this.line();
        this.line(`The run took ${minutes} minutes.`);
        for (const { name, state, why } of this.steps)
            this.line(`  ${state.padEnd(7)}  ${name}${why === undefined ? "" : `: ${why}`}`);
        const red = this.steps.filter(({ state }) => state === "red");
        this.line();
        this.line(
            red.length === 0
                ? "GREEN: each step came out as it should."
                : `RED at ${red.map(({ name }) => name).join(", ")}.`,
        );
        const not = [...(this.isStopped ? [`all behind ${this.until}`] : []), ...leftOut];
        if (not.length > 0)
            this.line(`NOT LOOKED AT, as this run was told: ${not.join(", and ")}.`);
        return red.length === 0 ? 0 : 1;
    }
}
