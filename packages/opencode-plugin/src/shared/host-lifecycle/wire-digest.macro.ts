import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

/** The wire word of the document in this build's source tree. Bun runs it as a macro, so a bundle holds the word and reads no file. */
export function wireDocumentDigest(): string {
    const document = new URL("../../../../../docs/host-wire-protocol.md", import.meta.url);
    return createHash("sha256").update(readFileSync(document)).digest("hex");
}
