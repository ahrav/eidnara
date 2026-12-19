import { writeSync } from "node:fs";
import { createCountingPi } from "./test-utils";

// The parent can use stdin to release the stderr probe after the child reports readiness.
const projectDir = process.env.EIDNARA_TEST_CHILD_CWD;
if (projectDir) process.chdir(projectDir);
const { default: eidnaraPiExtension } = await import("../index");
const registrations = createCountingPi();
await eidnaraPiExtension(registrations.pi);
const sessionStart = registrations.handlers.get("session_start") as
    | ((event: unknown, ctx: unknown) => unknown)
    | undefined;
process.stdout.write(`ready ${sessionStart ? "registered" : "missing"}\n`);
for await (const _line of process.stdin) break;

let probe = "written";
try {
    writeSync(2, "probe\n");
} catch (error) {
    probe = String((error as { code?: unknown }).code ?? error);
}
sessionStart?.({}, { hasUI: false, mode: "print", ui: { notify: () => undefined } });
await Bun.sleep(50);
process.stdout.write(`handled ${probe}\n`);
