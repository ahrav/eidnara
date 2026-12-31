// Seat h431: the same texts as memories and as live records, each asked for by one term: does one query match both alike?
import { writeFileSync } from "node:fs";
const texts: [string, string, string][] = [
    // [name, the text held, the term asked]
    ["upper-ascii", "VELLUMCRAFT ledger", "vellumcraft"],
    ["upper-latin1", "ÉCLAIRWORT ledger", "éclairwort"],
    ["lower-latin1-asked-upper", "éclairmoss ledger", "ÉCLAIRMOSS"],
    ["greek-upper", "ΑΘΗΝΑΠΟΛΙΣ ledger", "αθηναπολισ"],
    ["cyrillic-upper", "МОСКВАРЕКА ledger", "москварека"],
    ["longer-word", "tallowfinches ledger", "tallowfinch"],
    ["inside-word", "pretallowwren ledger", "tallowwren"],
    ["nfd-text-nfc-term", "cafe\u0301brine ledger", "cafébrine"],
    ["sharp-s-upper", "GROSSFJORD ledger", "großfjord"],
    ["fullwidth", "ｑｕａｒｔｚｂｅｅ ledger", "quartzbee"],
    ["digits-inside", "build 20417 ledger", "0417"],
    ["cjk", "港口开放 ledger", "港口开放"],
    ["underscore", "snake_case_marrow ledger", "snake_case_marrow"],
    ["hyphen", "ember-thrush ledger", "ember-thrush"],
    ["dotted-capital-i", "İRISGATE ledger", "irisgate"],
];
const seeds = texts.map(([name, text]) => JSON.stringify({ workspace: "ws-o34c", existing_project: false, write: { put: { name, memory: { category: "FACT", summary: text, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } } }));
writeFileSync("specs/s26.seeds.txt", seeds.join("\n") + "\n");
const bind = { bind: { request_id: "b1", versions: [1, 2], workspace: "ws-o34c", principal: "dana", host_session: "h431-s26", sources: ["memory", "host_records"], operations: ["find", "read"] } };
const candidates = texts.map(([name, text]) => ({ source: "host_records", key: name, revision: 1, fields: [text] }));
const lines = [bind, ...texts.map(([name, , term]) => ({ find: { request_id: name, handle: "$H", query: term, sources: ["memory", "host_records"], limit: 32, deadline_ms: 5000, candidates } }))];
writeFileSync("specs/s26.json", JSON.stringify({ args: ["gateway"], lines }));
writeFileSync("specs/s26.names.json", JSON.stringify(texts));
