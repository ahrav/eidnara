// The mock recall's made-up material: twelve typed rules, each with a made-up word, and what is made of each.
// The manifest that mock-setup.ts writes from these texts is the ground truth of "made from": it comes from the
// generator, and no matching of the prototype's has a part in it.
export interface Rule { word: string; subject: string; sentence: string; correction: string }

const RAW: [string, string, string][] = [
    ["brindlevoe", "Database migrations for the billing service", "always run through the brindlevoe pipeline on Tuesdays"],
    ["tarnquist", "Every public endpoint of the gateway", "must check the tarnquist header before it reads the body"],
    ["ulmofrax", "Nightly backups of the ledger volume", "are copied to the ulmofrax bucket after the two o'clock snapshot"],
    ["pellowick", "Feature flags for the checkout page", "are switched only by the pellowick rota during office hours"],
    ["zandrihm", "Log lines of the payment worker", "never carry the zandrihm account number in plain text"],
    ["corvaleth", "Pull requests against the firmware tree", "need a signed corvaleth review before anybody merges them"],
    ["mirthagon", "Load tests of the search cluster", "start from the mirthagon profile with forty virtual users"],
    ["dovelune", "Incident notes for the paging system", "are written in the dovelune template within one working day"],
    ["skarnwell", "Container images of the report builder", "are pulled from the skarnwell registry and from nowhere else"],
    ["fennimoor", "Schema changes to the orders table", "wait for the fennimoor freeze to end each quarter"],
    ["glastrowe", "Translations of the onboarding mails", "go through the glastrowe glossary before they are sent out"],
    ["harpenzil", "Credentials of the staging robots", "rotate with the harpenzil job on the first Monday of a month"],
];

export const RULES: Rule[] = RAW.map(([word, subject, rest]) => ({
    word,
    subject,
    sentence: `${subject} ${rest}.`,
    correction: `Correction: ${subject.charAt(0).toLowerCase()}${subject.slice(1)} now follow the second-generation ${word.slice(0, 4)}onyx procedure instead.`,
}));

const capital = (word: string) => word.charAt(0).toUpperCase() + word.slice(1);
const words = (text: string) => text.split(" ");

/** What an agent makes of one rule, by the name of its form. `pool` quotes this rule and the next one together. */
export function made(rule: Rule, next: Rule): Record<string, { summary: string; rationale: string }> {
    const sentence = rule.sentence;
    const half = Math.floor(words(sentence).length / 2);
    return {
        quote: { summary: `Release checklist, in the user's words: "${sentence}"`, rationale: "Quoted from the project's memory while drafting the release checklist." },
        shouted: { summary: `NOTE FOR ON-CALL:\n${words(sentence.toUpperCase()).join("  ")}`, rationale: "Copied into the on-call note." },
        partial: { summary: `${words(sentence).slice(0, 8).join(" ")} … (the rest stands in the project's memory)`, rationale: "Shortened for the status page." },
        wrapped: { summary: `- ${words(sentence).slice(0, half).join(" ")}\n  ${words(sentence).slice(half).join(" ")}`, rationale: "Kept as a list item in the handbook draft." },
        restated: { summary: `Use the ${capital(rule.word)} step whenever the team touches this area.`, rationale: "Restated for the runbook." },
        paraphrase: { summary: `The agreed handling for ${rule.subject.toLowerCase().split(" ").slice(-2).join(" ")} applies without exception; ask the owner before any deviation.`, rationale: "Paraphrased for the weekly summary." },
        pool: { summary: `Two rules to keep together: ${sentence} ${next.sentence}`, rationale: "Collected for the team's onboarding page." },
    };
}

/** Rows that were made from no rule: each shares ordinary words with one, its subject among them. */
export function decoys(rule: Rule): Record<string, { summary: string; rationale: string }> {
    return {
        neighbour: { summary: `${rule.subject} are announced in the team channel a day ahead.`, rationale: "Noted from the team's calendar." },
        unrelated: { summary: `The cafeteria on the third floor closes early while the ${rule.subject.toLowerCase().split(" ").slice(-1)[0]} audit runs.`, rationale: "Noted from the facilities mail." },
    };
}
