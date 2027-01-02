/** Adds one to the number in the file `EIDNARA_TEST_NUMBER` with no lock of its own, and says how often it did. */
import { readFileSync, writeFileSync } from "node:fs";
import { oneAtATime } from "../one-at-a-time";

const file = process.env.EIDNARA_TEST_NUMBER ?? "";
const until = performance.now() + 1_000;
let acted = 0;
while (performance.now() < until) {
    const add = () => {
        const seen = Number(readFileSync(file, "utf8"));
        Bun.sleepSync(0.2);
        writeFileSync(file, String(seen + 1));
    };
    if (oneAtATime(file, add)) acted += 1;
    Bun.sleepSync(Math.random());
}
process.stdout.write(String(acted));
