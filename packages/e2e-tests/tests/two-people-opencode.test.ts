/** Whose words a session of OpenCode is given: see `src/two-people.ts`. Each person has a server of her own. */

import { describe, expect, it } from "bun:test";
import { dirname } from "node:path";
import { disposeAll } from "../src/harness-primitives";
import { createIsolatedEnv, MOCK_MODEL_ID } from "../src/opencode-runner/spawn";
import { type HarnessHost, RustTestHarness } from "../src/rust-harness";
import { noteFixtureRoot } from "../src/rust-runner/fixture-root";
import { rustPrereqs } from "../src/rust-scenario-support";
import { itKeepsEachPersonsWords, type Person, type PersonSession } from "../src/two-people";

const MODEL_REF = `mock-anthropic/${MOCK_MODEL_ID}`;

/** The SDK's call of a command, which the shared harness leaves out. */
type Command = { command(call: object): Promise<{ error?: unknown }> };

describe.skipIf(!rustPrereqs.ok)("two named people of one project in OpenCode", () => {
    itKeepsEachPersonsWords("opencode", MODEL_REF, async (project) => {
        const { host, workdir, roots, userFile } = project;
        const { connectionFile } = host;
        // The run stops the host, which the servers share.
        const shared = { connectionFile, hostLog: () => host.hostLog(), stop: async () => {} };
        const servers = new Map<Person, RustTestHarness<HarnessHost>>();
        const serve = async (person: Person) => {
            const env = { ...createIsolatedEnv(), workdir };
            roots.push(noteFixtureRoot(dirname(env.dataDir)));
            const options = { env, eidnaraConfig: userFile(person) };
            const server = await RustTestHarness.createWithHost(options, async () => shared);
            servers.set(person, server);
            return server;
        };
        const sessionOf = (server: RustTestHarness<HarnessHost>, id: string): PersonSession => ({
            id,
            mock: server.mock,
            prompt: (text) => server.sendPrompt(id, text),
            // The answer of the command ends its request, as an error whose text it is.
            async list(page) {
                const session = server.client.session as unknown as Command;
                const command = "eidnara-memory-mark";
                const body = { command, arguments: `list ${page}`, model: MODEL_REF };
                const { error } = await session.command({ path: { id }, body });
                return typeof error === "string" ? error : JSON.stringify(error);
            },
            async goOnWithoutName() {
                await server.restart({ eidnaraConfig: userFile("nobody") });
                return sessionOf(server, id);
            },
        });
        return {
            async open(person) {
                const server = servers.get(person) ?? (await serve(person));
                return sessionOf(server, await server.createSession());
            },
            close: () => disposeAll([...servers.values()]),
        };
    });
});

describe.skipIf(rustPrereqs.ok || process.env.EIDNARA_E2E_REQUIRE_PI !== "1")(
    "two named people, in OpenCode: prerequisites",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
            expect(rustPrereqs.ok, rustPrereqs.skipReason).toBe(true);
        });
    },
);
