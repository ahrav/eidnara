// The seat's own wrapper: `eval:compare` with the repository's scripted model in the provider's place.
// The command line of `eval:compare` has no flag for it; `main` takes it as `given.upstream`, which the tests use.
// H304_CHECKOUT names the checkout, H304_TRUTH the file that tells the scripted model what each task's answer is.
import { readFileSync } from "node:fs";
import { join } from "node:path";
const checkout = process.env.H304_CHECKOUT as string;
const command = await import(join(checkout, "packages/e2e-tests/scripts/eval-compare.ts"));
const { scriptedModel } = await import(join(checkout, "packages/e2e-tests/src/ab-eval/scripted-model.ts"));
const truth = JSON.parse(readFileSync(process.env.H304_TRUTH as string, "utf8"));
const given: Record<string, unknown> = { upstream: scriptedModel(truth) };
// H304_STAND_INS names a directory of stand-ins for sudo, mount, umount and setpriv: the host of this seat sets
// no_new_privs, so no sandbox can stand there. The run is then no run of record, and the seat says so wherever it cites it.
if (process.env.H304_STAND_INS) {
    const { launcher } = await import(join(checkout, "packages/e2e-tests/src/ab-eval/sandbox.ts"));
    launcher.path = `${process.env.H304_STAND_INS}:/usr/bin:/bin`;
    given.isSandboxed = () => true;
}
// With the seat's prototype patch applied to the checkout, the command ends what it started where a signal ends it.
if (process.env.H304_HANDLER && command.endArmsOnSignal) command.endArmsOnSignal();
process.exitCode = await command.main(process.argv.slice(2), given);
