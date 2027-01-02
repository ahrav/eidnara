// h717: the generated workspace. Every kind of memory that the README says an export carries, and the kinds that it
// leaves out which an operator's commands can make. `mark` is a made-up word that stands in every text of one workspace,
// so a text of the twin that turns up elsewhere is told at once. No literal here is a credential: the one value that the
// daemon's scan masks is put together when the program runs.
import { Pair, seed, ws, log } from "./lib";

export interface Entry {
    name: string;
    kind: string;
    key: string;
    last: Pair;
    lines: number;
    retired?: boolean;
    erased?: boolean;
    own?: string;
}
interface Who {
    author: string;
    own?: boolean;
}
const mem = (category: string, summary: string, rationale = "", source_kind = "assistant", lineage = "eidnara_memory") => ({
    category,
    summary,
    rationale,
    source_kind,
    lineage,
});

export function lay(root: string, id: string, mark: string, directory?: string): Entry[] {
    const base = directory ? { workspace: id, directory, existing_project: true } : { workspace: id, existing_project: false };
    const by = (who?: Who) => (who ? { author: who.author, ...(who.own ? { own: true } : {}) } : {});
    const entries: Entry[] = [];
    const put = (name: string, kind: string, memory: object, who?: Who): Entry => {
        const pair = seed(root, { ...base, ...by(who), write: { put: { name, memory } } });
        const entry: Entry = { name, kind, key: pair.object_id, last: pair, lines: 1, own: who?.own ? who.author : undefined };
        entries.push(entry);
        return entry;
    };
    const correct = (entry: Entry, memory: object, who?: Who) => {
        entry.last = seed(root, { ...base, ...by(who), write: { correct: { predecessor: entry.last, memory } } });
        entry.lines += 1;
    };
    const retire = (entry: Entry, who?: Who) => {
        seed(root, { ...base, ...by(who), write: { retire: { memory: entry.last } } });
        entry.retired = true;
    };
    const ana = { author: "ana" };
    const bea = { author: "bea" };
    const anaOwn = { author: "ana", own: true };
    const beaOwn = { author: "bea", own: true };
    const cap = (summary: string, rationale = "", category = "RULE") => mem(category, summary, rationale, "user", "memory_capture");

    const plain = put("plain", "carried: plain, of the workspace", mem("FACT", `${mark} plain the harbor opens at six`));
    put("authored-tool", "carried: author, lineage eidnara_memory", mem("DECISION", `${mark} authored the crane is booked by ana`), ana);
    const typed = put("authored-capture", "carried: author, lineage memory_capture", cap(`${mark} typed never sail on a friday`), ana);
    const once = put("corrected-once", "carried: corrected once", mem("FACT", `${mark} corrected the ferry leaves at seven`));
    correct(once, mem("FACT", `${mark} corrected the ferry leaves at eight`));
    const two = put("corrected-by-two", "carried: put by ana, corrected by bea, lineage eidnara_memory", mem("DECISION", `${mark} twohands paint the hull red`), ana);
    correct(two, mem("DECISION", `${mark} twohands paint the hull green`), bea);
    const capc = put("capture-corrected", "carried: typed by ana, corrected in nobody's name", cap(`${mark} capcorr lock the gate at nine`), ana);
    correct(capc, cap(`${mark} capcorr lock the gate at ten`));
    const gone = put("retired", "carried: retired", mem("FACT", `${mark} retired the old pier is open`));
    retire(gone);
    const both = put("corrected-retired", "carried: corrected, then retired", mem("FACT", `${mark} corrret the buoy is yellow`));
    correct(both, mem("FACT", `${mark} corrret the buoy is orange`));
    retire(both);
    put("own-ana", "carried with --principal: kept for ana", cap(`${mark} ownana tabs not spaces`, "", "PREFERENCE"), anaOwn);
    const ownc = put("own-ana-corrected", "carried with --principal: kept for ana, corrected", cap(`${mark} ownanacorr tea at four`, "", "PREFERENCE"), anaOwn);
    correct(ownc, cap(`${mark} ownanacorr tea at five`, "", "PREFERENCE"), anaOwn);
    const ownr = put("own-ana-retired", "carried with --principal: kept for ana, retired", cap(`${mark} ownanaret no meetings on monday`, "", "PREFERENCE"), anaOwn);
    retire(ownr, ana);
    put("own-bea", "carried with --principal: kept for bea", cap(`${mark} ownbea two spaces`, "", "PREFERENCE"), beaOwn);
    put("kind-model", "carried: source kind model", mem("FACT", `${mark} kindmodel the tide table is in the shed`, "", "model", "eidnara_memory"));
    put("kind-classifier", "carried: source kind memory_classifier", mem("FACT", `${mark} kindclassifier ropes are in locker two`, "", "memory_classifier", "eidnara_memory"));
    put("kind-user", "carried: source kind user", mem("RULE", `${mark} kinduser wear a vest on deck`, "", "user", "eidnara_memory"));
    put("text-german", "carried: German", mem("FACT", `${mark} deutsch Die Fähre fährt über den Fluß, Größe zählt nicht`));
    put("text-japanese", "carried: Japanese", mem("FACT", `${mark} nihongo 港は六時に開きます`));
    put("text-emoji", "carried: emoji, joined and flagged", mem("FACT", `${mark} emoji ⚓ 👩‍👩‍👧‍👦 🇩🇪 done`));
    put("text-combining", "carried: combining marks, not normalized", mem("FACT", `${mark} combining Cafe\u0301 and Caf\u00e9 A\u030a \u00c5`));
    put("text-rtl", "carried: Arabic and a direction mark", mem("FACT", `${mark} arabic الميناء يفتح \u200f عند السادسة`));
    put("text-controls", "carried: tab, line feed, quote, backslash, U+2028", mem("FACT", `${mark} controls a\tb\nc "q" \\ back \u2028 sep \u007f del`, `line1\nline2\r\nline3`));
    put("text-long", "carried: 60,000 bytes of text", mem("FACT", `${mark} longtext ` + "anchor chain ".repeat(2500), "evidence ".repeat(3300)));
    const masked = ["pass", "word", "=", "h7", "17x", "Qz9", "LmN4", "pRt8", "vW2k"].join("");
    put("text-masked", "carried: a value that the scan masks", mem("FACT", `${mark} maskedtext the winch code is ${masked} today`));
    put("cat-finding", "carried: FINDING with evidence", mem("FINDING", `${mark} finding the keel bolt is loose`, "evidence: torque 12 Nm measured"));
    put("cat-free", "carried: a category of free text", mem("harbor lore", `${mark} freecat gulls follow the trawler`));
    const record = {
        source: "memory_capture",
        lead: `${mark} caprecord we agreed`,
        quote: `${mark} caprecord moor at the east quay`,
        restates: plain.key,
        typed_before: typed.key,
        contests: [once.key, gone.key],
        ended_by: { memory: both.key },
    };
    put("capture-record", "carried: capture's record, naming five other memories", cap(`${mark} caprecord moor at the east quay`, JSON.stringify(record)), ana);
    const erased = put("erased", "left out: text erased", mem("FACT", `${mark} erasedtext the safe is behind the chart`));
    const ran = ws(root, "erase-record", id, [...(directory ? ["--directory", directory] : []), "--key", erased.key]);
    erased.erased = ran.status === 0;
    log(`[lay] ${root} ${id} ${mark}: ${entries.length} memories, ${entries.reduce((sum, entry) => sum + entry.lines, 0)} lines`);
    return entries;
}
