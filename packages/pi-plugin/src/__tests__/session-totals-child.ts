/**
 * A Pi of its own on the session's file `EIDNARA_TEST_SESSION`, beside a daemon that counts one summary of it. It opens
 * the session, says `added` once it has written the summary's usage entry, and `quiet` where a second behind the
 * daemon's answer it has written none. With `EIDNARA_TEST_HOLDS` it says `holds` at the entry and writes it at the next line of
 * its input.
 */
import { readSync } from "node:fs";
import { dirname } from "node:path";
import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";
import eidnaraPiExtension from "../index";
import { createTestAgentSession, openSessionFile } from "./agent-session";

const { EIDNARA_TEST_SESSION: file = "", EIDNARA_TEST_ROW, EIDNARA_TEST_HOLDS } = process.env;
const say = (word: string) => process.stdout.write(`${word}\n`);
const root = dirname(dirname(file));
let isAsked = false;
let isAdded = false;
HostModuleTransport.prototype.call = async (sent) => {
    if (sent.method === "memory.capture.next") return { state: "ready" };
    if (sent.method !== "session.status") return { state: "accepted" };
    isAsked = true;
    return { model_usage: { since_ms: 1, session: [JSON.parse(EIDNARA_TEST_ROW ?? "")] } };
};
await createTestAgentSession({
    cwd: root,
    extensionFactories: [
        (pi) =>
            eidnaraPiExtension(
                new Proxy(pi, {
                    get: (api, key) =>
                        key === "appendUsage"
                            ? (record: Parameters<typeof pi.appendUsage>[0]) => {
                                  if (EIDNARA_TEST_HOLDS) {
                                      say("holds");
                                      readSync(0, Buffer.alloc(1));
                                  }
                                  pi.appendUsage(record);
                                  isAdded = true;
                                  say("added");
                              }
                            : Reflect.get(api, key),
                }),
            ),
    ],
    sessionManager: openSessionFile(file, root),
    ui: { notify: () => undefined },
});
while (!isAsked) await Bun.sleep(10);
await Bun.sleep(1_000);
if (!isAdded) say("quiet");
process.exit(0);
