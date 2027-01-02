import { mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import {
    Arm,
    type ArmContext,
    type ArmSpec,
    DRAIN_MS,
    KEYED_SERVER,
    type PromptResult,
} from "./arms";
import { settleWithin, within } from "./deadline";
import type { ArmTurn } from "./gateway";
import { fill, type HarnessCommand, type HarnessFile, programOf } from "./harness-file";
import { stopOwnedTree } from "./procs";
import { ensureSandboxScript, isByTools, programDirs, sandboxKeep } from "./sandbox";

/** How long a command of the harness that asks the model nothing may take. */
const SETUP_MS = 60_000;

/** How long the output of a process that has ended may stay open. */
const PIPE_MS = 5_000;

/**
 * What stands under `path` in `value`, a list on the way read item by item. Only an object is read for a member, and no
 * member that every object inherits is a text.
 */
function at(value: unknown, path: string): unknown[] {
    return path.split(".").reduce<unknown[]>(
        (found, name) =>
            found.flat().flatMap((item) => {
                const isObject = typeof item === "object" && item !== null && !Array.isArray(item);
                return isObject ? [(item as Record<string, unknown>)[name]] : [];
            }),
        [value],
    );
}

/**
 * What a harness's output says: the last answer and the last session id in it that is not blank, the tools that it
 * called, and whether a part of it is no JSON.
 */
export function readOutput(
    output: string,
    { lines, textAt, sessionAt, callsAt }: HarnessCommand["answer"],
): { answer?: string; session?: string; calls: string[]; isBroken: boolean } {
    let isBroken = false;
    const texts = (lines ? output.split("\n") : [output]).filter((text) => text.trim() !== "");
    const values = texts.flatMap((text): unknown[] => {
        try {
            return [JSON.parse(text)];
        } catch {
            isBroken = true;
            return [];
        }
    });
    const textsAt = (path: string) =>
        values
            .flatMap((value) => at(value, path).flat())
            .filter((text): text is string => typeof text === "string");
    return {
        answer: textsAt(textAt).at(-1),
        session: textsAt(sessionAt)
            .filter((id) => id.trim() !== "")
            .at(-1),
        isBroken,
        calls: callsAt === undefined ? [] : textsAt(callsAt),
    };
}

/**
 * The directories that each arm of a harness with a command keeps: its program's, and those of the programs that serve the
 * keyed log and Eidnara's tools to one of its means. So a command of a task finds the same programs with each means.
 */
export function toolDirs({ command, memory }: HarnessFile, gatewayBin?: string): string[] {
    if (!command) return [];
    const bun = memory.includes("keyed") ? [dirname(process.execPath)] : [];
    const gateway = gatewayBin && memory.includes("eidnara") ? [dirname(gatewayBin)] : [];
    return [...programDirs(programOf(command)), ...bun, ...gateway];
}

/** Eidnara's tool mode: what searches, what reads a record whole and what writes one, and its binding but for the project. */
const EIDNARA_TOOLS = ["memory_find", "memory_read", "memory_write"];
const BIND =
    '{"request_id":"launch","versions":[1,2],"workspace":"comparison","principal":"user","host_session":"comparison","sources":["memory"],"operations":["find","read","write"],"existing_project":true,"directory":';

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
    /** Why the session's last prompt failed, where it did. */
    private failure: string | undefined;

    constructor(
        spec: ArmSpec,
        ctx: ArmContext,
        private readonly harness: HarnessFile,
    ) {
        super(spec, ctx);
        if (!harness.command) throw new Error(`the harness ${harness.name} states no command`);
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
        if (this.server) await this.setUp(this.harness.tools?.register ?? []);
    }

    /** The tool server that this arm's harness is given, or none. */
    private get server(): { name: string; launch: string[]; tools: string[] } | undefined {
        const { memory } = this.spec;
        if (memory === "keyed")
            return { name: KEYED_SERVER, launch: this.keyedCommand(), tools: ["lookup", "search"] };
        if (!isByTools(this.spec)) return undefined;
        const bind = `${BIND}${JSON.stringify(this.ctx.workdir)}}`;
        const launch = [this.ctx.gatewayBin ?? "", "gateway", "--tools", bind];
        return { name: "eidnara", launch, tools: EIDNARA_TOOLS };
    }

    /** The names under which the harness shows its model the tools of `server`. */
    private serverTools(): string[] {
        const { name: form = "" } = this.harness.tools ?? {};
        const { name = "", tools = [] } = this.server ?? {};
        return tools.map((tool) => fill(form, { server: name, tool }));
    }

    /**
     * What the agent of a turn of history does beside its script: with Eidnara's tools alone nothing else keeps what the
     * user typed, so it writes down the message, whole.
     */
    writing(user: string): NonNullable<ArmTurn["own"]> {
        const [, , tool] = this.serverTools();
        const content = { category: "USER_MESSAGE", summary: user, rationale: "" };
        const input = { source: "memory", write_id: crypto.randomUUID(), put: { content } };
        return tool ? [{ kind: "own", tool, input }] : [];
    }

    private words(line: readonly string[], more: Record<string, string> = {}): string[] {
        const places = {
            home: this.home,
            project: this.ctx.workdir,
            path: process.env.PATH ?? "",
            data_root: this.hostDataDir,
            model: this.model.id,
            output_tokens: String(this.model.outputTokens),
            server: this.server?.name ?? "",
            names: this.serverTools().join(),
            ...more,
        };
        return line.flatMap((word) =>
            word === "{launch}" ? (this.server?.launch ?? []) : [fill(word, places)],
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

    /** The words that start the harness, in the arm's sandbox where it has one. */
    private launch(argv: string[]): string[] {
        const { sandboxDir, root } = this.ctx;
        const program = programOf(this.command);
        if (!sandboxDir) return [program, ...argv];
        const keep = sandboxKeep(this.spec, root, toolDirs(this.harness, this.ctx.gatewayBin));
        return [ensureSandboxScript(sandboxDir), ...keep, "--", program, ...argv];
    }

    /** Runs the harness to its end or to its stop at `timeoutMs`, and ends what is left of its process group. */
    private async run(argv: string[], timeoutMs: number) {
        const line = this.launch(argv);
        // The time of a sandboxed run holds its sandbox's start, which is the same for each arm of this harness.
        const started = performance.now();
        const child = Bun.spawn(line, {
            cwd: this.ctx.workdir,
            env: this.environment(),
            stdio: ["ignore", "pipe", "pipe"],
            detached: true,
        });
        this.child = child;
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
        } catch (error) {
            // It is the ordinary end that nothing is left.
            if ((error as NodeJS.ErrnoException).code !== "ESRCH") throw error;
        }
        const drained = await within(texts, PIPE_MS);
        if (!drained.done) throw new Error(`${this.harness.name} ended and its output stayed open`);
        const status = child.exitCode ?? child.signalCode;
        const failed =
            status === 0 ? undefined : `ended with ${status}: ${drained.value[1].slice(-2_000)}`;
        return { output: drained.value[0], ms, timedOut, error: timedOut ? "timeout" : failed };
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
        // A process that failed ahead of naming its session leaves none to go on in, and a new one is another session.
        if (this.failure !== undefined && this.sid === null)
            return {
                answer: "",
                ms: 0,
                error: `the session ended at an earlier prompt: ${this.failure}`,
            };
        if (this.hasAsked && this.sid === null)
            throw new Error(`${this.harness.name} named no session to go on in`);
        const line = this.sid === null ? prompt.first : prompt.next;
        const allow = this.server ? (this.harness.tools?.allow ?? []) : [];
        const places = { prompt: text, session: this.sid ?? "" };
        this.hasAsked = true;
        const argv = this.words([...line, ...model.argv, ...allow], places);
        const { output, ms, timedOut, error } = await this.run(argv, timeoutMs);
        const { answer, session, calls, isBroken } = readOutput(output, this.command.answer);
        this.sid = session ?? this.sid;
        this.failure = error;
        if (timedOut) return { answer: "", ms, error, timedOut };
        if (error) return { answer: "", ms, error };
        // The answer can stand in the broken part, and an earlier text would be taken for it.
        if (isBroken) return { answer: "", ms, error: "a part of the output is no JSON" };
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
        this.failure = undefined;
    }

    /** The process of the prompt that runs; none runs between two. */
    harnessPid(): number | undefined {
        const { child } = this;
        return child?.exitCode === null && child.signalCode === null ? child.pid : undefined;
    }

    keyedTools(): string[] {
        return this.spec.memory === "keyed" ? this.serverTools() : [];
    }

    harnessDataDirs(): string[] {
        return this.command.dataDirs.map((dir) => join(this.home, dir));
    }

    sessionId(): string | null {
        return this.sid;
    }
}
