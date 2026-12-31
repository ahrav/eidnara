/**
 * `eval:register`: makes the registration of a comparison of record. It prints the registration, which the checkout
 * tracks at `packages/e2e-tests/registration.json` ahead of the first run of record, and writes the opening, which
 * stands where the labels stand and is given to each run of record as `--opening`.
 */
import { writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { parseArgs } from "node:util";
import { registered } from "../src/ab-eval/registration";

const NAMES = ["thresholds", "harness", "workflow", "labels", "opening"] as const;
const options = Object.fromEntries(NAMES.map((name) => [name, { type: "string" }] as const));
const { values } = parseArgs({ options });
const lacking = NAMES.filter((name) => !values[name]);
if (lacking.length > 0) {
    console.error(
        `eval:register: ${lacking.map((name) => `--${name}`).join(", ")} has to be given`,
    );
    process.exit(1);
}
const path = (name: (typeof NAMES)[number]) => resolve(values[name] as string);
const [thresholds, harness, workflow, labels] = NAMES.map(path) as [string, string, string, string];
const { registration, opening } = registered({ thresholds, harness, workflow, labels });
// An opening that stands is that of a registration made earlier: this command replaces none.
try {
    writeFileSync(path("opening"), `${JSON.stringify(opening)}\n`, { flag: "wx", mode: 0o600 });
} catch (error) {
    console.error(`eval:register: ${path("opening")} is not written: ${(error as Error).message}`);
    process.exit(1);
}
console.log(JSON.stringify(registration, null, 2));
