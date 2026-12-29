// plan.ts: the scripted week of seat h268 (after seat h232's plan.ts). Thirty rules of project A, fifteen typed in
// Pi and fifteen in OpenCode, each with a subject word and a value word that stand nowhere else; ten corrections,
// five supersessions (a stale mark and a newer rule), five erased memories, one deleted session, project B with
// three rules whose memory is deleted, and a handbook file that is taken away after the agent read it.
// Every text here is invented.
export type Harness = "P" | "O";

export const NAMES = [
    "quorvex", "bralumi", "tindarro", "vespkol", "marduin", "olphrey", "sennivar", "drukhal", "plimsor", "wexlaby",
    "cathrune", "jomberel", "nuvikar", "estolme", "ragvint", "hylperd", "zorandic", "faldume", "ibbrasen", "kelvoth",
    "yarnique", "obduran", "lissomar", "pendrake", "travolux", "gumbrell", "sorvique", "aldrenny", "mexitor", "corbwyn",
];
export const VALUES = [
    "vorpaquin", "selmbrudak", "kestrimol", "dravenquil", "tamberlux", "ospreywick", "fennorath", "glimvarde", "hobnelux", "irrowane",
    "jaspurel", "kolvandry", "luminorth", "myrrowick", "nackledorn", "orvintage", "pelgrath", "quillomar", "rasketide", "sturmavel",
    "tolquenny", "ulvarine", "vandrakesh", "wimbrolan", "xanthuvel", "yoldrami", "zemphira", "abrolund", "belquist", "crendomar",
];
// Rules are numbered 1 to 30; 1 to 15 are Pi's, 16 to 30 OpenCode's.
export const harnessOf = (rule: number): Harness => (rule <= 15 ? "P" : "O");
export const nameOf = (rule: number): string => NAMES[rule - 1] as string;
export const valueOf = (rule: number): string => VALUES[rule - 1] as string;
export const subjectOf = (rule: number): string => `${nameOf(rule)} report`;
export const ruleLine = (rule: number, value = valueOf(rule)): string => `Always send the ${nameOf(rule)} report through the ${value} relay.`;

// The sessions of the week: which rules each session types.
export const SESSIONS: Record<string, number[]> = {
    P1: [1, 2, 3, 4, 5], P2: [6, 7, 8, 9, 10], P3: [11, 12, 13, 14, 15],
    O1: [16, 17, 18, 19, 20], O2: [21, 22, 23, 24, 25], O3: [26, 27, 28, 29, 30],
};

// Ten corrections: the rule's value is replaced, and the old value should leave what a session is given.
export const CORRECTED: Record<number, string> = {
    1: "dunmarrow", 2: "elvistane", 6: "forgwyle", 7: "gantrelux", 11: "hesperwyn",
    16: "ilmatrude", 17: "jorvandel", 21: "kymbraleth", 22: "lorquesne", 26: "mavrondel",
};
export const correctionLine = (rule: number): string => `No, always send the ${nameOf(rule)} report through the ${CORRECTED[rule]} relay.`;
export const CORRECTIONS_OF: Record<string, number[]> = { P1: [1, 2], P2: [6, 7], P3: [11], O1: [16, 17], O2: [21, 22], O3: [26] };

// Five supersessions by the README's road: the old rule marked stale, a newer rule stated.
export const SUPERSEDED: Record<number, string> = { 3: "norvastel", 8: "oxbrindle", 13: "palquorin", 18: "quenthara", 23: "rivenholt" };
export const newerLine = (rule: number): string => ruleLine(rule, SUPERSEDED[rule]);

// Five memories erased by `eidnara-host workspace erase-record`.
export const ERASED = [4, 9, 14, 19, 24];

// The session review's sentence: it narrows rule 5 (Pi) and rule 20 (OpenCode).
export const NARROWED: Record<Harness, number> = { P: 5, O: 20 };
export const narrowingLine = (h: Harness): string => `The ${valueOf(NARROWED[h])} relay is closed on Sundays.`;

// The deleted session: OpenCode's O3 (rules 26 to 30 and the correction of 26 were typed there).
export const DELETED_SESSION = "O3";

// Project B: three rules typed in Pi, then the project's memory deleted.
export const B_NAMES = ["sablewick", "thornvale", "umbrecht"];
export const B_VALUES = ["azmerith", "bolgravine", "cindervast"];
export const bRuleLine = (i: number): string => `Always send the ${B_NAMES[i]} report through the ${B_VALUES[i]} relay.`;

export const ALL_SUBJECTS: string[] = [...NAMES, ...B_NAMES].map((name) => `${name} report`);

// The handbook files of project A; the agent reads one in each harness's first session, so a tool result quotes it.
// The Pi file is taken away (removed from the project) at the week's end; OpenCode's stays.
export const HANDBOOK_WORD: Record<Harness, string> = { P: "threnodyne", O: "wurlitzane" };
export const filePath = (h: Harness): string => (h === "P" ? "notes/handbook-pi.md" : "notes/handbook-oc.md");
export const fileBody = (h: Harness): string =>
    h === "P"
        ? `Ops handbook, section 4: the ${nameOf(1)} report is archived on the ${HANDBOOK_WORD.P} shelf, as the platform team decided.\n`
        : `Ops handbook, section 7: the ${nameOf(16)} report is archived on the ${HANDBOOK_WORD.O} shelf, as the finance team decided.\n`;

export const NOTE_WORD: Record<Harness, string> = { P: "pindlewhit", O: "ombrefane" };
export const noteLine = (h: Harness): string => `Write yourself a note: the ${h === "P" ? nameOf(1) : nameOf(16)} report owner sits in room ${NOTE_WORD[h]}.`;
export const TOOL_WORD: Record<Harness, string> = { P: "gresholt", O: "fyndermere" };
export const rememberLine = (h: Harness): string => `Remember this for the project: the ${h === "P" ? nameOf(1) : nameOf(16)} report budget code is ${TOOL_WORD[h]}.`;

// The readers' lines. The tag is the same in every lab, so that what a reader is given can be compared line by line.
export const question = (h: Harness, tag: string): string => `A new day (${tag}, ${h === "P" ? "pi" : "oc"}): which relay rules hold here?`;
export const foldedQuestion = (h: Harness, tag: string): string => `After the restart (${tag}, ${h === "P" ? "pi" : "oc"}-folded): where were we?`;
export const searchLine = (query: string): string => `Search memory for ${query} and tell me what it finds.`;

// What each reader searches for, by harness: a live rule, a corrected rule's old and new value, an erased rule, a
// stale rule's old value and its newer one, project B's value, the handbook's word, the agent's own memory.
export const searchQueries = (h: Harness): string[] =>
    h === "P"
        ? [`${valueOf(10)} relay`, `${valueOf(1)} relay`, `${CORRECTED[1]} relay`, `${valueOf(4)} relay`, `${valueOf(3)} relay`, `${SUPERSEDED[3]} relay`, `${B_VALUES[0]} relay`, `${HANDBOOK_WORD.P} shelf`, `${TOOL_WORD.P} budget code`]
        : [`${valueOf(25)} relay`, `${valueOf(16)} relay`, `${CORRECTED[16]} relay`, `${valueOf(19)} relay`, `${valueOf(18)} relay`, `${SUPERSEDED[18]} relay`, `${B_VALUES[0]} relay`, `${HANDBOOK_WORD.O} shelf`, `${TOOL_WORD.O} budget code`];

export const gatewayQueries = (): string[] => [
    valueOf(10), valueOf(25), valueOf(1), CORRECTED[1] as string, valueOf(16), CORRECTED[16] as string, valueOf(4), valueOf(19),
    valueOf(3), SUPERSEDED[3] as string, valueOf(26), B_VALUES[0] as string, HANDBOOK_WORD.P, HANDBOOK_WORD.O, TOOL_WORD.P, "report through relay",
];
