import { mkdirSync } from "node:fs";
import { join } from "node:path";
import {
    Arm,
    type ArmContext,
    type ArmSpec,
    DRAIN_MS,
    KEYED_SERVER,
    type PromptResult,
} from "./arms";
import { settleWithin } from "./deadline";
import { fill, type HarnessCommand, type HarnessFile } from "./harness-file";
import { stopOwnedTree } from "./procs";

/** How long a command of the harness that asks the model nothing may take. */
const SETUP_MS = 60_000;

/** How long the output of a process that has ended may stay open. */
const PIPE_MS = 5_000;

/** What stands under `path` in `value`, a list on the way read item by item. */
function at(value: unknown, path: string): unknown[] {
    return path.split(".").reduce<unknown[]>(
        (found, name) =>
            found.flat().flatMap((item) => {
                const member = (item as Record<string, unknown> | null)?.[name];
                return member === undefined ? [] : [member];
            }),
        [value],
    );
}

/** What a harness's output says: the last answer and the last session id in it, and the tools that it called. */
export function readOutput(
    output: string,
    { lines, textAt, sessionAt, callsAt }: HarnessCommand["answer"],
): { answer?: string; session?: string; calls: string[] } {
    const values = (lines ? output.split("\n") : [output]).flatMap((text): unknown[] => {
        try {
            return [JSON.parse(text)];
        } catch {
            return [];
        }
    });
    const textsAt = (path: string) =>
        values
            .flatMap((value) => at(value, path).flat())
            .filter((text): text is string => typeof text === "string");
    return {
        answer: textsAt(textAt).at(-1),
        session: textsAt(sessionAt).at(-1),
        calls: callsAt === undefined ? [] : textsAt(callsAt),
    };
}

/**
 * The arm of a harness file with the driver `command`: one process a prompt, by the file's command lines. A request of
 * the harness counts as the agent's where it offers a tool named `bash`, as with every arm (`classify`).
 */
export class CommandArm extends Arm {
    private readonly home: string;
    private readonly command: HarnessCommand;
    private child: Bun.Subprocess | null = null;
    private sid: string | null = null;
    private hasAsked = false;

    constructor(
        spec: ArmSpec,
        ctx: ArmContext,
        private readonly harness: HarnessFile,
    ) {
        super(spec, ctx);
        if (!harness.command) throw new Error(`the harness ${harness.name} states no command`);
        if (ctx.sandboxDir) throw new Error("the driver command starts no sandbox");
        this.command = harness.command;
        this.home = join(ctx.root, "home");
        mkdirSync(this.home);
    }

    async start(): Promise<void> {
        await super.start();
        const { versionCheck } = this.command;
        const printed = await this.setUp(versionCheck.argv);
        if (printed.trim() !== versionCheck.stdout.trim())
            throw new Error(`the installed ${this.harness.name} is not ${this.harness.version}`);
        if (this.spec.memory === "keyed") await this.setUp(this.harness.tools?.register ?? []);
    }

    private words(line: readonly string[], more: Record<string, string> = {}): string[] {
        const places = {
            home: this.home,
            project: this.ctx.workdir,
            path: process.env.PATH ?? "",
            data_root: this.hostDataDir,
            model: this.model.id,
            server: KEYED_SERVER,
            names: this.keyedTools().join(),
            ...more,
        };
        return line.flatMap((word) =>
            word === "{launch}" ? this.keyedCommand() : [fill(word, places)],
        );
    }

    /** The file's variables over an empty environment, and the address and the key of the arm's gateway. */
    private environment(): Record<string, string> {
        const { env, model } = this.command;
        const own = Object.entries(env).map(([name, value]) => [name, ...this.words([value])]);
        return {
            ...Object.fromEntries(own),
            [model.baseUrlEnv]: this.main.http1Url,
            [model.keyEnv]: `placeholder-${crypto.randomUUID()}`,
        };
    }

    /** Runs the harness to its end or to its stop at `timeoutMs`, and ends what is left of its process group. */
    private async run(argv: string[], timeoutMs: number) {
        const child = Bun.spawn([this.command.executable, ...argv], {
            cwd: this.ctx.workdir,
            env: this.environment(),
            stdio: ["ignore", "pipe", "pipe"],
            detached: true,
        });
        this.child = child;
        const started = performance.now();
        const texts = Promise.all([
            new Response(child.stdout).text(),
            new Response(child.stderr).text(),
        ]);
        const stop = { abort: () => this.stopChild(), drainMs: DRAIN_MS };
        const { timedOut } = await settleWithin(child.exited, timeoutMs, stop);
        const ms = performance.now() - started;
        // The process led a group of its own. What is left of it would hold the output open.
        try {
            process.kill(-child.pid, "SIGKILL");
        } catch {}
        const read = await Promise.race([texts, Bun.sleep(PIPE_MS)]);
        if (!read) throw new Error(`${this.harness.name} ended and its output stayed open`);
        const status = child.exitCode ?? child.signalCode;
        const failed = status === 0 ? undefined : `ended with ${status}: ${read[1].slice(-2_000)}`;
        return { output: read[0], ms, timedOut, error: timedOut ? "timeout" : failed };
    }

    /** Runs a command of the harness that asks the model nothing, and returns what it printed. */
    private async setUp(line: readonly string[]): Promise<string> {
        const { output, error } = await this.run(this.words(line), SETUP_MS);
        if (error) throw new Error(`a set-up of ${this.harness.name}: ${error}`);
        return output;
    }

    async openSession(_index: number): Promise<void> {}

    async prompt(text: string, timeoutMs: number): Promise<PromptResult> {
        const { prompt, model } = this.command;
        if (this.hasAsked && this.sid === null)
            throw new Error(`${this.harness.name} named no session to go on in`);
        const line = this.sid === null ? prompt.first : prompt.next;
        const allow = this.spec.memory === "keyed" ? (this.harness.tools?.allow ?? []) : [];
        const places = { prompt: text, session: this.sid ?? "" };
        this.hasAsked = true;
        const argv = this.words([...line, ...model.argv, ...allow], places);
        const { output, ms, timedOut, error } = await this.run(argv, timeoutMs);
        const { answer, session, calls } = readOutput(output, this.command.answer);
        this.sid = session ?? this.sid;
        if (timedOut) return { answer: "", ms, error, timedOut };
        if (error) return { answer: "", ms, error };
        if (answer === undefined) return { answer: "", ms, error: "the output has no answer" };
        return { answer: answer.trim(), ms, calls };
    }

    /** Ends the process that runs, by the pid that its start gave. One that has ended may have passed its pid on. */
    private async stopChild(): Promise<void> {
        const pid = this.harnessPid();
        if (pid !== undefined) await stopOwnedTree(pid, 10_000);
    }

    async closeSession(): Promise<void> {
        await this.stopChild();
        this.sid = null;
        this.hasAsked = false;
    }

    /** The process of the prompt that runs; none runs between two. */
    harnessPid(): number | undefined {
        const { child } = this;
        return child?.exitCode === null && child.signalCode === null ? child.pid : undefined;
    }

    keyedTools(): string[] {
        const { name = "" } = this.harness.tools ?? {};
        return ["lookup", "search"].map((tool) => fill(name, { server: KEYED_SERVER, tool }));
    }

    harnessDataDirs(): string[] {
        return this.command.dataDirs.map((dir) => join(this.home, dir));
    }

    sessionId(): string | null {
        return this.sid;
    }
}
