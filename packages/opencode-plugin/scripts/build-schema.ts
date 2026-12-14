#!/usr/bin/env bun
/**
 *
 * `EidnaraConfigSchema` in `src/config/schema/eidnara.ts` is the source of truth for this JSON Schema.
 *
 * This script generates the output from `EidnaraConfigSchema`, including its `.describe(...)` calls; do not hand-edit the output.
 *
 * Output: assets/eidnara.schema.json
 */

import * as path from "node:path";
import { buildSchema } from "../src/config/schema/json-schema";

export { buildSchema, languageCodePattern } from "../src/config/schema/json-schema";

async function main() {
    const rootDir = path.resolve(import.meta.dir, "..", "..", "..");
    const assetsDir = path.join(rootDir, "assets");
    const outputPath = path.join(assetsDir, "eidnara.schema.json");

    const fs = await import("node:fs");
    if (!fs.existsSync(assetsDir)) {
        fs.mkdirSync(assetsDir, { recursive: true });
    }

    const schema = buildSchema();
    await Bun.write(outputPath, `${JSON.stringify(schema, null, 2)}\n`);
    console.log(`✓ JSON Schema generated: ${outputPath}`);
}

if (import.meta.main) {
    void main();
}
