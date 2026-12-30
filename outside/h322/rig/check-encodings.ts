// Seat h322 rig: the search's other forms, checked against bytes made outside it. bun check-encodings.ts <an empty directory>
// Writes a sentinel word as UTF-16, as hex, inside base64 at each of the three alignments, inside gzip and zlib streams,
// and a result's SHA-256 as 32 raw bytes and as hex, then prints what the search names for each file.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { caseOf, mark, resultText, Scanner } from "./lib";

const dir = process.argv[2] as string;
const tag = "enc001";
const word = mark("l", "p", tag, 1);
const { digests } = caseOf(tag);
const scanner = new Scanner(tag, digests);
writeFileSync(join(dir, "utf16.bin"), Buffer.from(`some text ${word} more`, "utf16le"));
writeFileSync(join(dir, "hex.txt"), Buffer.from(`some text ${word} more`).toString("hex"));
for (const pad of ["", "x", "xy"]) writeFileSync(join(dir, `base64-${pad.length}.txt`), Buffer.from(`${pad}${word} and more`).toString("base64"));
writeFileSync(join(dir, "plain.txt"), `some text ${word} more`);
// The compressed files are made by the system's gzip and by openssl's zlib, not by the code that the search inflates with.
execFileSync("gzip", ["-k", join(dir, "plain.txt")]);
writeFileSync(join(dir, "zlib.bin"), execFileSync("openssl", ["zlib"], { input: `some text ${word} more` }));
const digest = createHash("sha256").update(resultText("l", tag, 1), "utf8").digest();
writeFileSync(join(dir, "sha-raw.bin"), Buffer.concat([Buffer.from("xx"), digest, Buffer.from("yy")]));
writeFileSync(join(dir, "sha-hex.txt"), `digest ${digest.toString("hex")} end`);
const scan = scanner.scan("check", dir, () => false);
for (const file of scan.files.sort((a, b) => a.path.localeCompare(b.path))) console.log(`${file.path}: words ${Object.keys(file.marks).join(",") || "none"}; digests ${file.digests.join(",") || "none"}; other forms ${file.encoded.join(",") || "none"}`);
console.log(`files with a finding: ${scan.files.length} of ${scan.scanned}`);
