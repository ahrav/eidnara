// Seat h677: deterministic text for a data root of two years, and the scripted model that answers the capture work.
export function rng(seed: number) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const C = "bdfgklmnprstvz".split("");
const V = "aeiou".split("");
// A made-up word of letters alone, one for each number.
export function word(n: number, syll = 4): string {
  let out = "";
  for (let i = 0; i < syll; i++) {
    out += C[n % C.length] + V[Math.floor(n / C.length) % V.length];
    n = Math.floor(n / (C.length * V.length));
  }
  return out;
}
export const PROJECTS = 20;
export const weights = (() => {
  const raw = Array.from({ length: PROJECTS }, (_, i) => 1 / (i + 1));
  const sum = raw.reduce((a, b) => a + b, 0);
  return raw.map((x) => x / sum);
})();
const COMPONENTS = ["gateway", "scheduler", "ledger", "importer", "renderer", "indexer", "notifier", "billing", "catalog", "router", "cache", "planner"];
const VERBS = ["always run", "never skip", "always pin", "never commit", "always review", "keep", "prefer", "avoid"];
const OBJECTS = ["the migration", "the fixtures", "the lockfile", "the changelog", "the schema", "the benchmarks", "the linter", "the snapshots", "the release notes", "the feature flags"];
// The tag of one statement: a word that no other statement holds. `who` is a, b or w (the workspace's own), `c` a later wave.
export function tag(who: string, project: number, index: number): string {
  const base = (who.charCodeAt(0) - 96) * 1_000_000 + project * 40_000 + index;
  return "q" + word(base, 5);
}
export function statementText(who: string, project: number, index: number, take = 0): string {
  const r = rng(hash(`${who}/${project}/${index}/${take}`));
  const pick = <T>(xs: T[]) => xs[Math.floor(r() * xs.length)];
  const extra: string[] = [];
  if (r() < 0.25) extra.push("deploy");
  if (r() < 0.1) extra.push("harbor");
  if (r() < 0.01) extra.push("lantern");
  extra.push(word(Math.floor(r() * 3000), 3), word(Math.floor(r() * 3000), 3));
  const head = take === 0 ? `Rule ${tag(who, project, index)}` : `Correction for ${tag(who, project, index)}, take ${word(take, 2)}`;
  return `${head}: in the ${pick(COMPONENTS)} of pj${word(project, 2)}, ${pick(VERBS)} ${pick(OBJECTS)} before a ${pick(["merge", "release", "rebase", "review"])}; it concerns ${extra.join(" ")}.`;
}
export function chatText(r: () => number, bytes = 300): string {
  const words: string[] = [];
  let n = 0;
  while (n < bytes) { const w = word(Math.floor(r() * 5000), 2 + Math.floor(r() * 2)); words.push(w); n += w.length + 1; }
  return "Please look at " + words.join(" ") + "?";
}
export function hash(text: string): number {
  let h = 2166136261;
  for (let i = 0; i < text.length; i++) { h ^= text.charCodeAt(i); h = Math.imul(h, 16777619); }
  return h >>> 0;
}
// The scripted model: a statement for each user message that opens "Rule ", a replacement for each that opens "Correction for ".
export function scriptedModel(promptText: string, stats: { statements: number; replaced: number; unreplaced: number }): string {
  const prompt = JSON.parse(promptText);
  const existing: any[] = prompt.existing_memories ?? [];
  const used = new Set<string>();
  const decisions = (prompt.messages ?? []).map((m: any) => {
    const memories: any[] = [];
    if (m.role === "user" && m.text.startsWith("Rule ")) {
      memories.push({ category: "PROJECT_RULES", content: m.text, quote: m.text, speaker: "user", lifetime: "lasting" });
      stats.statements++;
    } else if (m.role === "user" && m.text.startsWith("Correction for ")) {
      const t = m.text.slice("Correction for ".length).split(/[,:]/)[0];
      const old = existing.find((e) => e.can_replace && !used.has(e.id) && typeof e.content === "string" && e.content.includes(t));
      if (old) { used.add(old.id); stats.replaced++; } else stats.unreplaced++;
      memories.push({ category: old?.category ?? "PROJECT_RULES", content: m.text, quote: m.text, speaker: "user", lifetime: "lasting", ...(old ? { replaces: old.id } : {}) });
    }
    return { message_id: m.id, memories };
  });
  return JSON.stringify({ version: 1, decisions });
}
