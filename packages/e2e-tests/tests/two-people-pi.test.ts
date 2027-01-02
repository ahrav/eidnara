/** Whose words a session of Pi is given: see `src/two-people.ts`. Each session is a Pi process of its own. */

import { describe, expect, it } from "bun:test";
import { disposeAll } from "../src/harness-primitives";
import { MockProvider } from "../src/mock-provider/server";
import {
    PiRpcClient,
    type PiRpcEvent,
    requireSuccessfulResponse,
} from "../src/pi-runner/rpc-client";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot } from "../src/rust-runner/fixture-root";
import { rustPrereqs } from "../src/rust-scenario-support";
import { itKeepsEachPersonsWords, type Person, type PersonSession } from "../src/two-people";

const piPrereqs = detectPiPrereqs();
const prereqs = piPrereqs.ok ? rustPrereqs : piPrereqs;
const TURN = { timeoutMs: 180_000 };

describe.skipIf(!prereqs.ok)("two named people of one project in Pi", () => {
    itKeepsEachPersonsWords("pi", "anthropic/claude-haiku-4-5", async (project) => {
        const home = () => {
            const env = { ...createPiIsolatedEnv(), workdir: project.workdir };
            project.roots.push(noteFixtureRoot(env.baseDir));
            return env;
        };
        const homes = { nobody: home(), first: home(), second: home() };
        const connection = { host: { connection_file: project.host.connectionFile } };
        const mock = new MockProvider();
        const { baseURL } = await mock.start();
        let rpc: PiRpcClient | undefined;
        /** Kept, since a second `shutdown` of a Pi that did not stop succeeds. */
        let closing: Promise<void> | undefined;
        /** Starts Pi in the home of `person`, whose file names `named`, with a new session or with that of `sessionFile`. */
        const start = async (
            person: Person,
            named = person,
            sessionFile?: string,
        ): Promise<PersonSession> => {
            closing = rpc?.shutdown();
            await closing;
            const pi = new PiRpcClient({
                env: homes[person],
                mockProviderURL: baseURL,
                sessionFile,
                eidnaraConfig: { ...project.userFile(named), ...connection },
            });
            rpc = pi;
            await pi.start();
            const { data } = await pi.sendCommand<{ sessionId?: string; sessionFile?: string }>(
                "get_state",
            );
            if (data?.sessionId === undefined) throw new Error("Pi began no session");
            /** Sends `message`, and returns the event that ends what Pi does with it. */
            const send = async (message: string, isEnd: (event: PiRpcEvent) => boolean) => {
                const end = pi.waitForEvent(isEnd, { ...TURN, label: message });
                end.catch(() => undefined);
                requireSuccessfulResponse(await pi.sendCommand("prompt", { message }, TURN));
                return end;
            };
            return {
                id: data.sessionId,
                mock,
                prompt: (text) => send(text, ({ type }) => type === "agent_end"),
                async list(page) {
                    const shown = await send(`/eidnara-memory-mark list ${page}`, (event) =>
                        String(event.message).startsWith("## Eidnara Memory"),
                    );
                    return String(shown.message);
                },
                async goOnWithoutName() {
                    const goneOn = await start(person, "nobody", data.sessionFile);
                    if (goneOn.id !== data.sessionId) throw new Error("Pi began another session");
                    return goneOn;
                },
            };
        };
        return {
            open: (person) => start(person),
            close: () =>
                disposeAll([
                    { dispose: async () => closing },
                    { dispose: async () => rpc?.shutdown() },
                    { dispose: () => mock.stop() },
                ]),
        };
    });
});

describe.skipIf(prereqs.ok || process.env.EIDNARA_E2E_REQUIRE_PI !== "1")(
    "two named people, in Pi: prerequisites",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
            expect(prereqs.ok, prereqs.skipReason).toBe(true);
        });
    },
);
