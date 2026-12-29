/**
 * Seat outside-h266-system. One process of Pi that ends by SIGKILL at a named moment of its first turn, for the cases of
 * `outside-h266-edit-never-applied.test.ts` that need a harness to die between the daemon's offer and Pi's own write.
 * It runs only where `H266_CHILD` names its work, as JSON:
 * `{file, project, configHome, settings, prompt, answer, killAt}` with `killAt` one of
 * `request` (the model was sent the request, nothing is written behind it),
 * `before_compact` (Eidnara has answered `session_before_compact`, Pi has not written the row),
 * `compact` (Pi has written the row, and the handlers of `session_compact` run), or
 * `never` (the turn ends, and the process leaves by itself two seconds later, without its shutdown handlers).
 */
import { describe, expect, it } from "bun:test";
import { assistantTurn, pluginModules } from "../src/pi-runner/rust-fixture";

interface Work {
    file: string;
    project: string;
    configHome: string;
    settings: Record<string, unknown>;
    prompt: string;
    answer: string;
    killAt: "request" | "before_compact" | "compact" | "never";
    /** With `second`, a later extension that puts Pi's own messages back into each request. */
    losingHook?: boolean;
    /** More turns behind the first, each a prompt and its answer. */
    more?: [string, string][];
}

const work = process.env.H266_CHILD ? (JSON.parse(process.env.H266_CHILD) as Work) : undefined;

describe.skipIf(!work)("outside h266: a process of Pi that is killed", () => {
    it("runs one turn and dies where it is told to", async () => {
        const { file, project, configHome, settings, prompt, answer, killAt, more = [] } = work as Work;
        const { agent, extension } = await pluginModules();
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
        });
        const text = (value: string) => assistantTurn([{ type: "text", text: value }], "stop");
        harness.respond([
            killAt === "request"
                ? () => {
                      die();
                      return new Promise(() => {});
                  }
                : text(answer),
        ]);
        await harness.session.prompt(prompt);
        for (const [next, said] of more) {
            harness.respond([text(said)]);
            await harness.session.prompt(next);
        }
        // The eviction runs behind the turn, once Pi is idle.
        await Bun.sleep(2_000);
        expect(killAt).toBe("never");
        die();
    }, 120_000);
});
