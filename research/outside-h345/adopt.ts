// Seat h345: under the prototype, a folder restored from a copy is held until its pin is removed by hand. Research file.
import { mkdirSync, rmSync } from "node:fs";
import { Gateway, seedRule, sh, startHost } from "/data/tsw/tmp/h345.euOxyj/lib.ts";
import { plain } from "/data/tsw/tmp/h345.euOxyj/waydefs.ts";
const S = "/data/tsw/tmp/h345.euOxyj";
const DATA = `${S}/da`;
const base = `${S}/wa`;
const given = async (directory: string) => {
    const g = new Gateway(DATA);
    try {
        await g.bindMapped(directory);
        return (await g.texts("ONE")).length;
    } finally {
        await g.close();
    }
};
const host = await startHost(DATA);
try {
    rmSync(base, { recursive: true, force: true });
    mkdirSync(base, { recursive: true });
    plain(`${base}/proj`, "first");
    console.log("seed:", seedRule(DATA, `${base}/proj`, "r1", "Rule ONE: deploy on Tuesdays only.").ok);
    console.log("given before the restore:", await given(`${base}/proj`));
    console.log("pins:", sh(`cd '${DATA}' && find . -path '*place-pins*' -type f | sed 's|[0-9a-f]\\{52\\}$|...|'`));
    const pin = sh(`find '${DATA}' -path '*place-pins*' -type f`);
    console.log("pin holds:", sh(`cat '${pin}'`), "| the folder:", sh(`stat -c '%i %W' '${base}/proj'`));
    sh(`cp -a '${base}/proj' '${base}/copy' && rm -rf '${base}/proj' && cp -a '${base}/copy' '${base}/proj'`);
    console.log("given behind the restore:", await given(`${base}/proj`), "| the folder now:", sh(`stat -c '%i %W' '${base}/proj'`));
    sh(`rm '${pin}'`);
    console.log("given once the pin was removed by hand:", await given(`${base}/proj`));
    console.log("pin holds now:", sh(`cat '${pin}'`));
} finally {
    await host.stop();
}
