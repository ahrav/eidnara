// One line a case from the records under cases/.
import { readdirSync, readFileSync } from "node:fs";
const dir = "/home/tsw/research/outside/cases";
const order = ["after-control", "c1-whole", "c1-dataroot", "c1-datahome", "c1-context", "c1-kernel", "c1-storedb", "c1-settings", "c1-pisessions", "c2-whole", "c2-dataroot", "c3-whole", "c3-dataroot", "c3-same", "sync-whole", "sync-whole2", "sync-dataroot", "m2-serves", "merge-m2context"];
const names = readdirSync(dir).map((file) => file.replace(/\.json$/, "")).sort((a, b) => order.indexOf(a) - order.indexOf(b));
const rules = (value: any): string => (typeof value === "string" ? value : value?.REFUSED ? `REFUSED ${String(value.REFUSED).slice(0, 60)}` : value?.block ? (value.rules.join(",") || "(block, no rule)") : "(no block)");
for (const name of names) {
    const r = JSON.parse(readFileSync(`${dir}/${name}.json`, "utf8"));
    const f = r.files ?? {};
    const forget = r["pi /eidnara-forget"] ?? {};
    const tables = (key: string) => Object.keys(f[key]?.rows ?? {}).length;
    const storeTables = (key: string) => Object.keys(f[key]?.rows ?? {}).filter((t) => t.includes("store.db")).length;
    console.log(
        [
            name,
            `inst ${String(r.install).slice(0, 8)}`,
            `status0 ${String(r.statusBefore).split("\n")[0]?.replace("exit ", "")}`,
            `piA ${rules(r["pi alpha"])} told${(r["pi alpha"]?.told ?? []).length}`,
            `forget ${forget.sentToTheModel ? "SENT-TO-MODEL" : forget.lists ? "LISTS" : forget.asks ? "ASKS" : forget.REFUSED ? (String(forget.REFUSED).includes("bedrock peer answer") ? "SENT-TO-MODEL" : String(forget.REFUSED).includes("Which one") ? "LISTS" : "REFUSED") : "none-gone"}`,
            `piB ${rules(r["pi beta"])}`,
            `gamma ${rules(r["pi gamma"])}`,
            `gamma2 ${rules(r["pi gamma2"])}`,
            `ocA ${rules(r["opencode alpha"])} told${(r["opencode alpha"]?.told ?? []).length} listed ${(r["opencode alpha"]?.listed ?? []).join(",")} cap ${r["opencode alpha"]?.capturedTheNewRule}`,
            `ocB ${rules(r["opencode beta"])}`,
            `a3 ${storeTables("a3")}/${tables("a3")} file ${f.a3?.piFile}`,
            `a4 ${storeTables("a4")}/${tables("a4")}`,
        ].join(" | "),
    );
}
