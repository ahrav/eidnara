// Edit of the cell: a long session behind a summarizer that answers prose (BAD_SUMMARY=1), by the peer's flag file.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h229.nEBdg8/rig/cell.ts";
let t = readFileSync(file, "utf8");
const must = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`missing: ${a.slice(0, 60)}`);
    t = t.replace(a, b);
};
must(
    `        const label = \`\${cell}-s3\`;
        const s = await open(label);`,
    `        const label = \`\${cell}-s3\`;
        const flag = \`\${S}/peer-\${lane.name}/badsummary\`;
        if (process.env.BAD_SUMMARY) writeFileSync(flag, "1");
        else rmSync(flag, { force: true });
        out.summarizerAnswersProse = Boolean(process.env.BAD_SUMMARY);
        const s = await open(label);`,
);
must(`import { cpSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";`, `import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";`);
must(
    `        await s.quit();
        save();
    }
}
out.ended`,
    `        await s.quit();
        rmSync(flag, { force: true });
        save();
    }
}
out.ended`,
);
writeFileSync(file, t);
console.log("edited");
