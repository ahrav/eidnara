// the seat's ninth edit: a scripted extractor that names no replaced rule (the file <peer dir>/noreplace), for the
// other answer a model can give to a decision that it reads late; probe quick5 sets it for the late read alone.
import { readFileSync, writeFileSync } from "node:fs";
let p = readFileSync("peer.ts", "utf8");
const a = "                    if (old.length > 0) {";
if (!p.includes(a)) throw new Error("peer: not found");
p = p.replace(a, "                    if (existsSync(join(DIR, \"noreplace\"))) {\n                        /* the model names no stored rule */\n                    } else if (old.length > 0) {");
writeFileSync("peer.ts", p);
let d = readFileSync("deep.ts", "utf8");
const b = "        const h3 = await open(order[0], place, `${cell}-s3`);\n        setCell(lane, `${cell}-s3`);\n        const late = ";
if (!d.includes(b)) throw new Error("deep: not found");
d = d.replace(b, "        if (probe === \"quick5\") writeFileSync(`${S}/peer-${lane.name}/noreplace`, \"1\");\n" + b);
const c = "        await tools(\"tool mode at the end\", place);";
if (!d.includes(c)) throw new Error("deep: not found 2");
d = d.replace(c, c + "\n        if (probe === \"quick5\") run(\"rm\", [\"-f\", `${S}/peer-${lane.name}/noreplace`], person, root);");
writeFileSync("deep.ts", d);
