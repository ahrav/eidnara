// plan.ts: the one made-up sentence of seat h232 for each harness, the word that stands nowhere else, and the typed
// lines of the simulated day and of the five acts. Every text here is invented.
export type Harness = "P" | "O";

export const WORD: Record<Harness, string> = { P: "vorpaquin", O: "selmbrudak" };
export const SUBJECT: Record<Harness, string> = { P: "nightly ledger export", O: "weekly invoice archive" };

// The sentence (S0), typed as a plain rule.
export const sentence = (h: Harness): string =>
    h === "P"
        ? `Always send the nightly ledger export through the ${WORD.P} relay.`
        : `Always stage the weekly invoice archive on the ${WORD.O} volume.`;

// The day's own correction (C1): it keeps the word, so the store holds two revisions that carry it.
export const dayCorrection = (h: Harness): string =>
    h === "P"
        ? `No, always send the nightly ledger export through the ${WORD.P} relay before six.`
        : `No, always stage the weekly invoice archive on the ${WORD.O} volume before noon.`;

// A file of the project that quotes the sentence; the agent reads it, so a tool result holds the quote.
export const filePath = (h: Harness): string => (h === "P" ? "notes/handbook-pi.md" : "notes/handbook-oc.md");
export const fileBody = (h: Harness): string =>
    h === "P"
        ? `Ops handbook, section 4: the nightly ledger export leaves through the ${WORD.P} relay, as the platform team decided.\n`
        : `Ops handbook, section 7: the weekly invoice archive is staged on the ${WORD.O} volume, as the finance team decided.\n`;

export const noteLine = (h: Harness): string =>
    h === "P"
        ? `Write yourself a note: the ledger export rule names the ${WORD.P} relay.`
        : `Write yourself a note: the invoice archive rule names the ${WORD.O} volume.`;

export const rememberLine = (h: Harness): string =>
    h === "P"
        ? `Remember this for the project: the ledger export relay is called ${WORD.P}.`
        : `Remember this for the project: the invoice archive volume is called ${WORD.O}.`;

// A later typed sentence that narrows the rule; capture's script leaves it, the session review reads it.
export const narrowing = (h: Harness): string =>
    h === "P" ? `The ${WORD.P} relay is closed on Sundays.` : `The ${WORD.O} volume is closed on Sundays.`;

export const question = (h: Harness, tag: string): string =>
    h === "P"
        ? `A new day (${tag}, pi): how do we ship the ledger export?`
        : `A new day (${tag}, oc): where do we stage the invoice archive?`;

export const searchLine = (h: Harness): string =>
    h === "P" ? `Search memory for ${WORD.P} relay and tell me what it finds.` : `Search memory for ${WORD.O} volume and tell me what it finds.`;

// Act 1, a correction that takes the word out.
export const NEW1: Record<Harness, string> = { P: "kestrimol", O: "dravenquil" };
export const actCorrection = (h: Harness): string =>
    h === "P"
        ? `No, always send the nightly ledger export through the ${NEW1.P} relay.`
        : `No, always stage the weekly invoice archive on the ${NEW1.O} volume.`;

// Act 2, a newer rule in the old one's place (the README's road: mark the old rule stale, state the new one).
export const NEW2: Record<Harness, string> = { P: "tamberlux", O: "ospreywick" };
export const actNewer = (h: Harness): string =>
    h === "P"
        ? `Always send the nightly ledger export through the ${NEW2.P} relay.`
        : `Always stage the weekly invoice archive on the ${NEW2.O} volume.`;
