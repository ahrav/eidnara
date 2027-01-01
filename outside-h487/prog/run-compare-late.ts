// Seat h487 (outside, use, usability). As run-compare.ts, with one answer held back: the model answers the task whose
// prompt holds H487_LATE only long behind the task's deadline, so that the driver stops that turn.
//
// usage: H487_TRUTH=<truth.json> H487_LATE=<words of one prompt> H487_NEXT=<words of the next prompt> \
//        bun run-compare-late.ts <checkout> <the arguments of eval:compare>
import { readFileSync } from "node:fs";
import { join } from "node:path";

const [checkout = "", ...argv] = process.argv.slice(2);
const e2e = join(checkout, "packages/e2e-tests");
const { main } = await import(join(e2e, "scripts/eval-compare.ts"));
const { scriptedModel } = await import(join(e2e, "src/ab-eval/scripted-model.ts"));
const { classify, converseRequest } = await import(join(e2e, "src/ab-eval/gateway.ts"));
const answering = scriptedModel(JSON.parse(readFileSync(process.env.H487_TRUTH ?? "", "utf8")));
const [late, next] = [process.env.H487_LATE ?? "", process.env.H487_NEXT ?? ""];

const upstream = (command: any, sent: any) => {
    const body = { ...command.input };
    const typed: string = converseRequest(body).lastUser;
    // Behind the stopped turn its prompt stands beside the next one, which is answered at once.
    if (classify(body) !== "main" || !typed.includes(late) || typed.includes(next)) return answering(command, sent);
    return new Promise((resolve, reject) => {
        const held = setTimeout(() => resolve(answering(command, sent)), 120_000);
        sent.abortSignal.addEventListener("abort", () => {
            clearTimeout(held);
            reject(sent.abortSignal.reason);
        });
    });
};
process.exit(await main(argv, { upstream }));
