// A Pi session file of <count> messages, as the repository's folding tests write it: message <n> has the id
// <id prefix><n> and the text "<text prefix> <n> body", user and assistant by turns; with <pad> each text is followed
// by that many words of filler, so that a small window fills.
// usage: bun mksession.ts <file> <session id> <cwd> <count> <id prefix> <text prefix> [pad]
import { mkdirSync } from "node:fs";
import { dirname, join } from "node:path";

const REPO = process.env.H287_REPO ?? "";
const [file, sessionId, cwd, count, idPrefix, textPrefix, pad] = process.argv.slice(2);
if (!file || !sessionId || !cwd || !count || !idPrefix || !textPrefix) throw new Error("usage");
const fixture = await import(join(REPO, "packages/e2e-tests/src/pi-runner/rust-fixture.ts"));
mkdirSync(dirname(file), { recursive: true });
const filler = pad ? ` ${Array(Number(pad)).fill("lorem ipsum").join(" ")}` : "";
fixture.writeTextSession(file, sessionId, cwd, Number(count), undefined, {
    id: (n: number) => `${idPrefix}${n}`,
    text: (n: number) => `${textPrefix} ${n} body${filler}`,
});
