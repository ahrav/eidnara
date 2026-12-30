// Seat h351: a program at a pseudo terminal, driven by a list of steps: wait for a text, then press keys.
// bun pty.ts OUTFILE CWD STEPS.json -- program args...   (the environment is the caller's)
import { readFileSync, writeFileSync } from "node:fs";

const [out, cwd, stepsFile, dashes, ...command] = process.argv.slice(2);
if (dashes !== "--" || command.length === 0) throw new Error("usage");
const steps: { until?: string; keys?: string; waitMs?: number }[] = JSON.parse(readFileSync(stepsFile as string, "utf8"));
let output = "";
const decoder = new TextDecoder();
const child = Bun.spawn(command, {
    cwd,
    env: { ...process.env, TERM: "xterm-256color" },
    terminal: {
        cols: 150,
        rows: 50,
        data: (_terminal, bytes) => {
            output += decoder.decode(bytes, { stream: true });
        },
    },
});
const text = () => Bun.stripANSI(output);
let from = 0;
const record: string[] = [];
for (const step of steps) {
    if (step.until !== undefined) {
        const end = Date.now() + (step.waitMs ?? 60_000);
        while (!text().slice(from).includes(step.until) && Date.now() < end) await Bun.sleep(100);
        if (!text().slice(from).includes(step.until)) {
            record.push(`!! never drawn: ${step.until}`);
            break;
        }
    } else await Bun.sleep(step.waitMs ?? 1_500);
    record.push(`---- screen before keys ${JSON.stringify(step.keys ?? "")} ----\n${text().slice(from)}`);
    from = text().length;
    if (step.keys !== undefined) child.terminal?.write(step.keys);
}
await Promise.race([child.exited, Bun.sleep(8_000)]);
record.push(`---- screen at the end ----\n${text().slice(from)}`);
record.push(`exit: ${child.exitCode}`);
if (child.exitCode === null) child.kill("SIGKILL");
child.terminal?.close();
writeFileSync(out as string, record.join("\n"));
console.log(record.join("\n").replace(/[ \t]+\n/g, "\n").replace(/\n{3,}/g, "\n\n").slice(-6_000));
