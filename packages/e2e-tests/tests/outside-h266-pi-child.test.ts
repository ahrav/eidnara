/**
 * Seat outside-h266-system. One process of Pi of its own, for the cases of `outside-h266-edit-never-applied.test.ts`
 * that need a harness to die between the daemon's offer and Pi's own write, or a second process on one session file.
 * It runs only where `H266_CHILD` names its work, as JSON. Without `gate` it runs one turn and ends by SIGKILL at
 * `killAt`:
 * `request` (the model was sent the request, nothing is written behind it),
 * `before_compact` (Eidnara has answered `session_before_compact`, Pi has not written the row),
 * `compact` (Pi has written the row, and the handlers of `session_compact` run), or
 * `never` (the turn ends, and the process leaves two seconds later, without its shutdown handlers).
 * With `gate` it opens the session, writes `<gate>.open`, and runs turn `k` of `turns` once `<gate>.<k>` stands; it
 * writes what the model was sent to `<gate>.<k>.done` and ends by SIGKILL behind the last turn.
 */
import { describe, expect, it } from "bun:test";
import { existsSync, writeFileSync } from "node:fs";
import { assistantTurn, pluginModules, segmentRanges, textOf } from "../src/pi-runner/rust-fixture";

interface Work {
    file: string;
    project: string;
    configHome: string;
    settings: Record<string, unknown>;
    prompt?: string;
    answer?: string;
    killAt: "request" | "before_compact" | "compact" | "never";
    gate?: string;
    turns?: [string, string][];
}

const work = process.env.H266_CHILD ? (JSON.parse(process.env.H266_CHILD) as Work) : undefined;

describe.skipIf(!work)("outside h266: a process of Pi of its own", () => {
    it("runs its turns and dies where it is told to", async () => {
        const { file, project, configHome, settings, prompt, answer, killAt, gate, turns } =
            work as Work;
        const { agent, extension, transport } = await pluginModules();
        // What the plugin asked of the daemon and how each call ended, for a case that finds this process unserved.
        const calls: string[] = [];
        const original = transport.HostModuleTransport.prototype.call;
        transport.HostModuleTransport.prototype.call = async function recorded(
            this: unknown,
            args: { method: string },
        ) {
            try {
                const answer = (await original.call(this, args)) as { status?: string } | undefined;
                calls.push(`${args.method}:${answer?.status ?? "ok"}`);
                return answer;
            } catch (error) {
                calls.push(`${args.method}:threw ${String(error).slice(0, 80)}`);
                throw error;
            }
        };
        const notices: string[] = [];
        process.env.XDG_CONFIG_HOME = configHome;
        extension.__test.clearPiEidnaraActive();
        const die = (): void => {
            process.kill(process.pid, "SIGKILL");
        };
        const killer = (pi: { on(event: string, handler: () => unknown): void }): void => {
            if (killAt === "before_compact") pi.on("session_before_compact", die);
            if (killAt === "compact") pi.on("session_compact", die);
        };
        const harness = await agent.createTestAgentSession({
            cwd: project,
            extensionFactories: [extension.default, killer],
            sessionManager: agent.openSessionFile(file, project),
            contextWindow: 1_000_000,
            settings,
            ui: { notify: (text: string) => void notices.push(text.slice(0, 80)) },
        });
        const text = (value: string) => assistantTurn([{ type: "text", text: value }], "stop");
        if (gate) {
            writeFileSync(`${gate}.open`, "");
            for (const [k, [next, said]] of (turns ?? []).entries()) {
                while (!existsSync(`${gate}.${k}`)) await Bun.sleep(20);
                const before = harness.requests.length;
                harness.respond([text(said)]);
                await harness.session.prompt(next);
                // The eviction runs behind the turn, once Pi is idle.
                await Bun.sleep(300);
                const sent = harness.requests
                    .slice(before)
                    .map(({ messages }: { messages: unknown[] }) => {
                        const texts = messages.map(textOf);
                        return {
                            messages: texts.length,
                            chars: texts.join("").length,
                            headings: segmentRanges(texts.slice(0, 3).join("\n")).length,
                            begins: (texts[0] ?? "").slice(0, 60),
                        };
                    });
                writeFileSync(
                    `${gate}.${k}.done`,
                    JSON.stringify({
                        sent,
                        calls: calls.splice(0),
                        notices: notices.splice(0),
                        active: extension.__test.isPiEidnaraActiveInProcess(),
                    }),
                );
            }
            die();
        }
        harness.respond([
            killAt === "request"
                ? () => {
                      die();
                      return new Promise(() => {});
                  }
                : text(answer ?? ""),
        ]);
        await harness.session.prompt(prompt ?? "");
        // The eviction runs behind the turn, once Pi is idle.
        await Bun.sleep(2_000);
        expect(killAt).toBe("never");
        die();
    }, 300_000);
});
