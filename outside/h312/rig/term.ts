// Seat h312: Pi at a terminal, typed into as a person types: a tmux pane of one person's shell (rig/env.sh).
import { spawnSync } from "node:child_process";
import { appendFileSync } from "node:fs";
import { S, sleep } from "./lib";

const KEYS: Record<string, string> = { "<ENTER>": "Enter", "<UP>": "Up", "<DOWN>": "Down", "<ESC>": "Escape", "<CTRL-C>": "C-c", "<CTRL-D>": "C-d" };

export class Term {
    private constructor(readonly socket: string, readonly name: string, readonly record: string) {}

    private tmux(args: string[]): string {
        const done = spawnSync("tmux", ["-L", this.socket, ...args], { encoding: "utf8" });
        return `${done.stdout ?? ""}${done.stderr ?? ""}`;
    }

    /** Opens `command` in the person's project, in a pane of 180 by 50. */
    static open(person: string, name: string, command: string, record: string): Term {
        const term = new Term(`h312-${person}`, name, record);
        const line = `source ${S}/rig/env.sh ${person}; cd $HOME/work/shop && exec ${command}`;
        const said = term.tmux(["-f", "/dev/null", "new-session", "-d", "-s", name, "-x", "180", "-y", "50", "bash", "-c", line]);
        appendFileSync(record, `${JSON.stringify({ at: new Date().toISOString(), opened: command, said })}\n`);
        return term;
    }

    screen(): string {
        return this.tmux(["capture-pane", "-p", "-t", this.name]);
    }

    alive(): boolean {
        return !/can't find|no server|no such/i.test(this.tmux(["has-session", "-t", this.name]));
    }

    /** Waits until `text` stands on the screen; answers whether it came. */
    async until(text: string | RegExp, timeoutMs = 30_000): Promise<boolean> {
        for (const end = Date.now() + timeoutMs; Date.now() < end; await sleep(200)) {
            const now = this.screen();
            if (typeof text === "string" ? now.includes(text) : text.test(now)) return true;
        }
        return false;
    }

    /** Types text as it stands, or one named key (<ENTER>, <UP>, <DOWN>, <ESC>, <CTRL-C>, <CTRL-D>). */
    async type(what: string, pauseMs = 500): Promise<void> {
        const key = KEYS[what];
        if (key) this.tmux(["send-keys", "-t", this.name, key]);
        else this.tmux(["send-keys", "-t", this.name, "-l", what]);
        await sleep(pauseMs);
    }

    /** Writes the screen into the record under a label and answers it. */
    shot(label: string): string {
        const now = this.screen().split("\n").filter((l) => l.trim().length > 0).join("\n");
        appendFileSync(this.record, `${JSON.stringify({ at: new Date().toISOString(), screen: label, text: now.slice(-6000) })}\n`);
        return now;
    }

    async close(): Promise<void> {
        for (let i = 0; i < 3 && this.alive(); i++) {
            await this.type("<CTRL-D>", 700);
        }
        if (this.alive()) this.tmux(["kill-session", "-t", this.name]);
    }
}
