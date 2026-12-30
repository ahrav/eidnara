// Seat h303: product commands typed in a session that sends no message. bun cmd.ts <person> <label> <command> [<command> ...]
import { open } from "./sess";
const [person, label, ...commands] = process.argv.slice(2) as string[];
const s = await open(person as string, `cmd-${label}`);
for (const c of commands) {
    const said = await s.command(c).catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`);
    console.log(`--- ${c}\n${said.replace(/\\n/g, "\n")}`);
}
await s.quit();
process.exit(0);
