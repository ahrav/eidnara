// Seat h299: the prototype's two sentences on the cause say all three cases: bun fix-proto-words.ts
import { readFileSync, writeFileSync } from "node:fs";
const swap = (file: string, from: string, to: string): void => {
    const t = readFileSync(file, "utf8");
    if (!t.includes(from)) throw new Error(`anchor not found in ${file}: ${from.slice(0, 50)}`);
    writeFileSync(file, t.replace(from, to));
};
swap(
    "/data/tsw/checkout/docs/host-wire-protocol.md",
    "the session under the same project and under another principal than the route names, or under none where it names one,\nand `\"project\"` in every other case.",
    "the session under the same project and under another principal than the route names, under none where it names one, or\nunder one where it names none, and `\"project\"` in every other case.",
);
swap(
    "/data/tsw/checkout/crates/memory-store/src/memory_capture.rs",
    "    /// principal than the key names, or under none where it names one. A [`CaptureEnqueue::ProjectMismatch`] with such a\n    /// source refuses a session of the same folder whose user set, changed or took out a name.",
    "    /// principal than the key names, under none where it names one, or under one where it names none. A\n    /// [`CaptureEnqueue::ProjectMismatch`] with such a source refuses a session of the same folder whose user set, changed\n    /// or took out a name.",
);
console.log("fixed");
