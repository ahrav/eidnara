// Outside seat h401 (explore, system). What an arm with Eidnara starts as its daemon: the comparison's driver is given
// the Pi harness file, the means `eidnara` and a file of the seat's own as the fixture, as the test "the daemon of an
// arm with Eidnara" of `tests/compare-record.test.ts` does. The file notes its command line and ends, and its end ends
// the run ahead of any harness. No daemon of Eidnara and no harness is started, and no model call leaves the process.
//
// bun outside/h401/arm-start.ts <a fresh directory>
import { chmodSync, mkdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { binaryDigest, compare } from "../../packages/e2e-tests/src/ab-eval/compare";
import { readHarness } from "../../packages/e2e-tests/src/ab-eval/harness-file";
import { inventedInputs, model, WORKFLOW } from "../../packages/e2e-tests/src/ab-eval/invented-harness";

const [given = ""] = process.argv.slice(2);
if (!given) throw new Error("usage: arm-start.ts <root>");
mkdirSync(given, { recursive: true });
const root = realpathSync(given);
const fixtureBin = join(root, "stated-fixture");
const line = join(root, "line");
writeFileSync(fixtureBin, `#!/bin/sh\nprintf '%s\\n' "$@" > ${line}\nexit 1\n`);
chmodSync(fixtureBin, 0o755);
const pi = readHarness(join(import.meta.dir, "../../packages/e2e-tests/harnesses/pi.json"));
const inputs = inventedInputs(600_000);
inputs.permissions.tools = { pi: { eidnara: ["bash"] } };
let ended = "the run did not end with a refusal";
try {
    await compare({
        ...{ workflow: WORKFLOW, harnesses: [pi], means: ["eidnara"], inputs },
        ...{ upstream: model, fixtureBin },
        dir: join(root, "run"),
    });
} catch (error) {
    ended = String((error as Error).message).split("\n")[0] ?? "";
}
const manifest = JSON.parse(readFileSync(join(root, "run/records/manifest.json"), "utf8"));
console.log(JSON.stringify({
    ended,
    stated_build: manifest.build.sha256,
    digest_of_the_file: binaryDigest(fixtureBin).sha256,
    command_line_of_the_started_file: readFileSync(line, "utf8").trim().split("\n"),
}, null, 1));
