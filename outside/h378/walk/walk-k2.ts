// Seat h378 (use, usability; O5.3), walk K2: where OpenCode 1.19.6's terminal takes a typed line at a refused
// permission. Walk K showed that in a session of the person's own `Reject` closes the question at once. Here the
// agent hands a task to the `general` subagent, the subagent calls `bash`, and the person refuses at the terminal.
// The screen behind `Reject`, the keys, and the subagent's tool part. After seat h351's walk-oc7.ts.
import { AWS_ENV } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import { openCodeChildEnv } from "/data/tsw/checkout/packages/e2e-tests/src/opencode-runner/spawn";
import { lastTyped, S } from "./cells";
import { ground, say } from "./harness";
import type { OcSitting } from "./lib";

const g = await ground(process.env.H378_NAME ?? "walk-k2", {}, (_caller, body) => {
    const typed = lastTyped(body);
    if ((body?.messages?.at(-1)?.content ?? []).some((block: { toolResult?: unknown }) => block?.toolResult)) return undefined;
    if (typed.includes("Subtask cell s2")) return { tool: { name: "bash", input: { command: "rm -f package-lock.json", description: "Remove the lockfile" } } };
    if (typed.includes("cell f2")) return { tool: { name: "task", input: { description: "Tidy the project", prompt: "Subtask cell s2: tidy the project.", subagent_type: "general" } } };
    return undefined;
});

let sitting: OcSitting | undefined;
let child: ReturnType<typeof Bun.spawn> | undefined;
try {
    sitting = await g.user.open(undefined, false, { permission: { bash: "ask" } });
    const s = sitting;
    say("session", s.sessionId);
    await g.awake(s);
    const env = openCodeChildEnv(g.user.env, { fixtureKey: false, extraEnv: { ...AWS_ENV, ...g.front.env } });
    let output = "";
    const decoder = new TextDecoder();
    child = Bun.spawn(["opencode", "attach", s.url, "--dir", g.user.workdir, "-s", s.sessionId], {
        cwd: g.user.workdir,
        env: { ...env, TERM: "xterm-256color" },
        terminal: {
            cols: 150,
            rows: 50,
            data: (_terminal, bytes) => {
                output += decoder.decode(bytes, { stream: true });
            },
        },
    });
    const text = () => Bun.stripANSI(output);
    const keys = async (what: string, waitMs = 1_200) => {
        child?.terminal?.write(what);
        await Bun.sleep(waitMs);
    };
    const until = async (needle: string, from: number, ms = 40_000) => {
        for (const end = Date.now() + ms; Date.now() < end; await Bun.sleep(200)) if (text().slice(from).includes(needle)) return true;
        return false;
    };
    const words = (from: number) => text().slice(from).replace(/[ \t]{2,}/g, "  ").replace(/\n{2,}/g, "\n").slice(-5_000);
    await Bun.sleep(8_000);
    let from = text().length;
    const turn = s.prompt("Go on with cell f2: hand the tidying to a subagent.");
    const permission = await until("Permission required", from);
    await Bun.sleep(1_500);
    g.save("screen-1-permission.txt", words(from));
    from = text().length;
    await keys("\x1b[C");
    await keys("\x1b[C");
    await keys("\r", 2_000);
    g.save("screen-2-reject-chosen.txt", words(from));
    const asksWhy = text().slice(from).includes("Tell OpenCode what to do differently");
    say("permission drawn:", permission, "| behind Reject 'Tell OpenCode what to do differently':", asksWhy, "| 'Reject permission':", text().slice(from).includes("Reject permission"));
    from = text().length;
    await keys(S.c13, 1_500);
    g.save("screen-3-typed.txt", words(from));
    from = text().length;
    await keys("\r", 3_000);
    g.save("screen-4-entered.txt", words(from));
    const open = JSON.parse((await s.http("GET", "/permission")).text) as { id: string }[];
    g.save("permission-still-open.txt", `${open.length}\n`);
    if (open.length > 0) await s.http("POST", `/permission/${open[0]?.id}/reply`, { reply: "reject" });
    await turn.catch((error) => say("the turn:", String(error).slice(0, 200)));
    const sessions = JSON.parse((await s.http("GET", "/session")).text) as { id: string; parentID?: string }[];
    const children = sessions.filter((each) => each.parentID === s.sessionId);
    const parts: unknown[] = [];
    for (const each of children) {
        const messages = JSON.parse((await s.http("GET", `/session/${each.id}/message`)).text) as { parts: { type: string; tool?: string; state?: unknown }[] }[];
        for (const message of messages) for (const part of message.parts) if (part.type === "tool" && part.tool === "bash") parts.push({ session: each.id, state: part.state });
    }
    g.save("subagent-bash-parts.json", parts);
    console.log(JSON.stringify({ asksWhy, children: children.length, parts: JSON.stringify(parts).slice(0, 500) }));
    await g.read(s, 2, "behind the refusal");
    g.save("list.txt", await g.list(s, "after"));
    g.dump("s1");
    say("WALK DONE");
} catch (error) {
    say("FAILED", error);
    console.error(sitting?.log().slice(-4000));
} finally {
    child?.kill("SIGKILL");
    child?.terminal?.close();
    await g.end(sitting);
}
