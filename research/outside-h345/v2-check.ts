import { mkdirSync, rmSync } from "node:fs";
import { Gateway, seedRule, sh, startHost } from "/data/tsw/tmp/h345.euOxyj/lib.ts";
import { plain } from "/data/tsw/tmp/h345.euOxyj/waydefs.ts";
const S = "/data/tsw/tmp/h345.euOxyj";
const DATA = `${S}/dd`;
const base = `${S}/wd`;
const host = await startHost(DATA);
try {
    rmSync(base, { recursive: true, force: true });
    const P = `${base}/proj`;
    plain(P, "first");
    console.log("seed1:", JSON.stringify(seedRule(DATA, P, "r1", "Rule ONE: deploy on Tuesdays only.")));
    rmSync(P, { recursive: true });
    plain(P, "second");
    const seeded = seedRule(DATA, P, "r2", "Rule TWO: never deploy on Fridays.");
    console.log("seed2:", JSON.stringify(seeded));
    const g = new Gateway(DATA);
    console.log("bind:", JSON.stringify(await g.bindMapped(P)));
    console.log("find TWO:", JSON.stringify(await g.find("TWO")));
    console.log("find ONE:", JSON.stringify(await g.find("ONE")));
    console.log("read r2:", JSON.stringify(await g.read(String((seeded.receipt as { object_id: string }).object_id), 1)));
    await g.close();
    console.log("gateway stderr:", g.stderr.slice(-800));
    console.log(host.hostLog().split("\n").filter((l) => /another directory|refus|invalid|mismatch/.test(l)).slice(-8).join("\n"));
    const db = `${DATA}/eidnara/context/kernel/kernel.sqlite`;
    console.log(sh(`sqlite3 '${db}' ".tables" 2>&1 | head -20`));
} finally {
    await host.stop();
}
