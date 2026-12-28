// Seat h207: a fast-import stream of a linear history of N commits (made-up text), for the time of the plugins' project identity.
//   bun mkhistory.ts <N> > stream; git -C <repo> fast-import --quiet < stream
const n = Number(process.argv[2] ?? "1000");
/** `--docs`: the first commit also holds README.md, ARCHITECTURE.md, STRUCTURE.md and docs/GUIDE.md, which no later commit changes. */
const docs = process.argv.includes("--docs");
const out = Bun.stdout.writer();
const WORDS = "tide gauge pier buoy ledger hatch winch quay mooring fender ballast keel davit bollard sluice tally cask spar".split(" ");
for (let i = 1; i <= n; i += 1) {
    const message = `Entry ${i}: ${WORDS[i % WORDS.length]} ${WORDS[(i * 7) % WORDS.length]} ${WORDS[(i * 13) % WORDS.length]} at pier ${i % 97}\n\nThe ledger of the harbour, sheet ${i}.\n`;
    const when = 1_700_000_000 + i * 60;
    let text = `commit refs/heads/main\nmark :${i}\nauthor Seat h207 <h207@example.invalid> ${when} +0000\ncommitter Seat h207 <h207@example.invalid> ${when} +0000\ndata ${Buffer.byteLength(message)}\n${message}`;
    if (i > 1) text += `from :${i - 1}\n`;
    // Every tenth commit changes one of 50 files, so the history has trees and blobs of its own.
    if (i === 1 || i % 10 === 0) {
        const body = `sheet ${i}\n`;
        text += `M 100644 inline ledger/sheet-${i % 50}.txt\ndata ${Buffer.byteLength(body)}\n${body}`;
    }
    if (i === 1 && docs) {
        for (const file of ["README.md", "ARCHITECTURE.md", "STRUCTURE.md", "docs/GUIDE.md"]) {
            const body = `# ${file}\nmarker zq7hd1mDOCq ${file}\nThe ledger of the harbour, as it stood at the first entry.\n`;
            text += `M 100644 inline ${file}\ndata ${Buffer.byteLength(body)}\n${body}`;
        }
    }
    out.write(`${text}\n`);
    if (i % 50_000 === 0) await out.flush();
}
await out.flush();
