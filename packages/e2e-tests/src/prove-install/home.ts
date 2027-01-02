/** The home directory of the proof's person, and what is typed there. */
import { spawn } from "node:child_process";
import {
    existsSync,
    mkdirSync,
    readdirSync,
    readFileSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { sleep, Terminal } from "./terminal";

/** What a machine of this person does not have: a run that finds one of them shows it to nobody. */
const HIDDEN = /^(bun|bunx|node|nodejs|npm|npx|corepack|pi|opencode|eidnara.*|cargo|rustc|rustup)$/;
const SYSTEM = ["/usr/local/bin", "/usr/bin", "/bin"];

export interface Came {
    readonly status: number | undefined;
    readonly output: string;
    readonly seconds: number;
}

export class Home {
    /** The lines of the person's shell profile, each as the README or the vendor's page has it. */
    private readonly profile: string;
    readonly install: string;
    readonly tmp: string;

    constructor(
        readonly dir: string,
        /** Variables beside the home's own: an account, and a proxy with its certificate. */
        private readonly given: () => Record<string, string>,
    ) {
        this.profile = join(dir, ".bashrc");
        this.install = join(dir, "eidnara");
        this.tmp = join(dir, "tmp");
        mkdirSync(this.tmp, { recursive: true, mode: 0o700 });
    }

    /** Answers with the programs of this machine that the person is not shown. */
    hide(): string[] {
        const bin = join(this.dir, ".system-bin");
        const found = new Set<string>();
        for (const from of SYSTEM)
            for (const name of existsSync(from) ? readdirSync(from) : [])
                if (HIDDEN.test(name)) found.add(name);
        // A home that comes from another machine has the links of that one.
        rmSync(bin, { recursive: true, force: true });
        if (found.size > 0) {
            mkdirSync(bin);
            for (const from of SYSTEM)
                for (const name of existsSync(from) ? readdirSync(from) : [])
                    if (!HIDDEN.test(name) && !existsSync(join(bin, name)))
                        try {
                            symlinkSync(join(from, name), join(bin, name));
                        } catch {
                            // A link of this name that leads nowhere stands there already.
                        }
        }
        return [...found].sort();
    }

    get env(): Record<string, string> {
        const bin = join(this.dir, ".system-bin");
        return {
            HOME: this.dir,
            USER: process.env.USER ?? "person",
            LANG: "C.UTF-8",
            TERM: "xterm-256color",
            TMPDIR: this.tmp,
            PATH: existsSync(bin) ? bin : SYSTEM.join(":"),
            ...this.given(),
        };
    }

    /** Puts `line` into the shell's profile, in the place of an earlier line with the same `mark`. */
    addToProfile(mark: string, line: string): void {
        const lines = (existsSync(this.profile) ? readFileSync(this.profile, "utf8") : "")
            .split("\n")
            .filter((each) => each !== "" && !each.endsWith(`# ${mark}`));
        writeFileSync(this.profile, `${[...lines, `${line} # ${mark}`].join("\n")}\n`);
    }

    private inShell(command: string): string {
        return existsSync(this.profile) ? `. ~/.bashrc; ${command}` : command;
    }

    /** Runs `command` as it is typed in a shell, with no terminal. */
    async run(command: string, cwd = this.dir, minutes = 10): Promise<Came> {
        const began = Date.now();
        const child = spawn("bash", ["-c", this.inShell(command)], {
            cwd,
            env: this.env,
            stdio: ["ignore", "pipe", "pipe"],
        });
        let output = "";
        for (const stream of [child.stdout, child.stderr]) {
            stream.setEncoding("utf8");
            stream.on("data", (text: string) => {
                output += text;
            });
        }
        const over = new Promise<number | undefined>((resolve) => {
            child.once("error", () => resolve(undefined));
            child.once("exit", (status) => resolve(status ?? undefined));
        });
        const timer = setTimeout(() => child.kill("SIGKILL"), minutes * 60_000);
        const status = await over;
        clearTimeout(timer);
        // What a daemon that the command started holds open brings no more of this command's words.
        await sleep(50);
        return { status, output: output.trim(), seconds: (Date.now() - began) / 1_000 };
    }

    open(command: string, cwd: string): Terminal {
        return new Terminal(this.inShell(command), { cwd, env: this.env });
    }
}
