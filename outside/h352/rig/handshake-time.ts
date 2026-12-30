// Seat h352: what the handshake of the tool mode costs in time, tip against prototype, on this host.
// bun handshake-time.ts <rounds> <label> <arm>...   an arm is <name>=<eidnara-host>,<opening chars>[,block]
// Each round starts one server an arm, the arms in turn. A `ping` is sent first and its answer awaited, so the launch's
// Bind is done and the server reads its input; then `initialize` is sent and the time to its answer taken with
// performance.now(). Prints one JSON line an arm: the count, the least, the 10th, 50th and 90th of 100 and the most, in
// milliseconds, beside the same for the launch (start of the process to the ping's answer) and the characters of
// `instructions`. The same build stands twice among the arms where a spread of a build against itself is wanted.
import { spawn } from "node:child_process";

const S = "/data/tsw/tmp/h352.c4lbc3";
const [roundsArg, label, ...armArgs] = process.argv.slice(2) as [string, string, ...string[]];
const arms = armArgs.map((a) => {
    const [name, rest] = a.split("=") as [string, string];
    const [bin, opening, from] = rest.split(",") as [string, string, string | undefined];
    return { name, bin, opening, from, init: [] as number[], launch: [] as number[], chars: 0 };
});
const bind = `{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"${process.env.PROJ ?? `${S}/proj`}","existing_project":true}`;
const sleep = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));

async function once(arm: (typeof arms)[number]): Promise<void> {
    const env: Record<string, string> = { HOME: `${S}/h`, XDG_CONFIG_HOME: `${S}/h/.config`, XDG_DATA_HOME: `${S}/d`, TMPDIR: `${S}/t`, PATH: "/usr/bin:/bin" };
    if (Number(arm.opening) > 0) env.EIDNARA_TOOLS_OPENING_CHARS = arm.opening;
    if (arm.from) env.EIDNARA_TOOLS_OPENING_FROM = arm.from;
    const t0 = performance.now();
    const child = spawn(arm.bin, ["gateway", "--tools", bind], { env, stdio: ["pipe", "pipe", "ignore"] });
    let out = "";
    let waiting: ((line: string) => void) | undefined;
    child.stdout.on("data", (c: Buffer) => {
        out += c.toString();
        const at = out.indexOf("\n");
        if (at >= 0 && waiting) {
            const line = out.slice(0, at);
            out = out.slice(at + 1);
            const w = waiting;
            waiting = undefined;
            w(line);
        }
    });
    const ask = (message: unknown): Promise<string> =>
        new Promise((resolve) => {
            waiting = resolve;
            child.stdin.write(`${JSON.stringify(message)}\n`);
        });
    await ask({ jsonrpc: "2.0", id: 1, method: "ping" });
    const t1 = performance.now();
    const line = await ask({ jsonrpc: "2.0", id: 2, method: "initialize", params: { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h352-time", version: "0" } } });
    const t2 = performance.now();
    arm.launch.push(t1 - t0);
    arm.init.push(t2 - t1);
    arm.chars = String((JSON.parse(line) as { result?: { instructions?: string } }).result?.instructions ?? "").length;
    child.stdin.end();
    await new Promise<void>((r) => child.once("exit", () => r()));
}

for (let round = 0; round < Number(roundsArg); round++) for (const arm of arms) await once(arm);
const pick = (sorted: number[], q: number): number => sorted[Math.min(sorted.length - 1, Math.floor(q * sorted.length))] as number;
const five = (values: number[]): Record<string, number> => {
    const s = [...values].sort((a, b) => a - b);
    const r = (x: number): number => Math.round(x * 100) / 100;
    return { least: r(s[0] as number), p10: r(pick(s, 0.1)), p50: r(pick(s, 0.5)), p90: r(pick(s, 0.9)), most: r(s.at(-1) as number) };
};
for (const arm of arms) console.log(JSON.stringify({ label, arm: arm.name, opening: arm.opening, runs: arm.init.length, instructions_chars: arm.chars, initialize_ms: five(arm.init), launch_ms: five(arm.launch) }));
await sleep(10);
process.exit(0);
