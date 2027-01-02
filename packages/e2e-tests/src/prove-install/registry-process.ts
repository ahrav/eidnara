/** The registry in a process of its own, for a check whose commands block its own one: `bun registry-process.ts FILE`. */
import { appendFileSync, writeFileSync } from "node:fs";
import { Registry } from "./registry";

const file = process.argv[2];
if (file === undefined)
    throw new Error("name the file that takes the registry's address and the names");
const registry = new Registry((name) => appendFileSync(file, `${name}\n`));
await registry.start();
writeFileSync(file, `${registry.url}\n`);
