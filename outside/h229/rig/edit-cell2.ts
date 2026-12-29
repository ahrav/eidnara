// Edit of the cell: phase N, the documents' own "is not" of automatic capture (a rule in a list is kept for search at most).
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h229.nEBdg8/rig/cell.ts";
let t = readFileSync(file, "utf8");
const must = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`missing: ${a.slice(0, 60)}`);
    t = t.replace(a, b);
};
must(
    "const flags = (text: string): string => `${/release branch/i.test(text) ? \"R\" : \"-\"}${/main branch/i.test(text) ? \"M\" : \"-\"}${/4242/.test(text) ? \"P\" : \"-\"}${/4343/.test(text) ? \"Q\" : \"-\"}`;",
    "const flags = (text: string): string => `${/release branch/i.test(text) ? \"R\" : \"-\"}${/main branch/i.test(text) ? \"M\" : \"-\"}${/4242/.test(text) ? \"P\" : \"-\"}${/4343/.test(text) ? \"Q\" : \"-\"}${/hotfix branch/i.test(text) ? \"H\" : \"\"}${/nightly branch/i.test(text) ? \"N\" : \"\"}`;",
);
must(
    `    if (phase === "C") {`,
    `    if (phase === "N") {
        const label = \`\${cell}-n1\`;
        const s = await open(label);
        steps.push({ step: "N1 opened", at: now(), toldAtOpen: [...s.told] });
        await typed(s, label, "N1 hello", "Hello.");
        await sleep(4000);
        let from = records(label).length;
        await typed(s, label, "N1 a rule as a list item (the README: kept for search at most)", "Notes for today:\\n\\n- we deploy from the hotfix branch only\\n- lunch at noon");
        await captured(label, from, "N1 wait: was the list item read for memory", 40_000);
        from = records(label).length;
        await typed(s, label, "N1 a rule behind a line that ends in a colon (the README: kept for search at most)", "One more thing:\\n\\nWe deploy from the nightly branch only.");
        await captured(label, from, "N1 wait: was the sentence behind the colon read for memory", 40_000);
        await command(s, label, "N1 /eidnara-memory-mark list", "/eidnara-memory-mark list");
        steps.push({ step: "N1 other model calls", at: now(), calls: others(label) });
        await s.quit();
        const label2 = \`\${cell}-n2\`;
        const s2 = await open(label2);
        await typed(s2, label2, "N2 next session, first message: what it is given unasked", "Good morning.");
        await typed(s2, label2, "N2 search for the list item", \`CALL eidnara_search {"query":"deploy hotfix branch"}\`);
        await typed(s2, label2, "N2 search for the sentence behind the colon", \`CALL eidnara_search {"query":"deploy nightly branch"}\`);
        await s2.quit();
        save();
    }
    if (phase === "C") {`,
);
writeFileSync(file, t);
console.log("edited");
