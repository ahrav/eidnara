// One-time edit of the directory's README: the third walk, on a build of the default branch's tip.
import { readFileSync, writeFileSync } from "node:fs";
const f = "/home/tsw/research/outside/h317/README.md";
let s = readFileSync(f, "utf8");
const rep = (a: string, b: string): void => { if (!s.includes(a)) throw new Error(`nf: ${a.slice(0, 50)}`); s = s.replace(a, b); };
rep("- The model: a script", "- A third walk ran on a build of `origin/main` `3a878c455`, built by the same block and installed over the release\n  by the README's update steps (`logs/build-tip.log`, `out/30`, `out/31`), on a new data root for the team.\n- The model: a script");
rep("- The people: ada takes back; ben (first walk) and fay (second walk) lose; cyd and gus stay;", "- The people: ada takes back; ben (first walk), fay (second walk) and hal (third walk) lose; cyd, gus and ivy stay;");
rep("is the afternoon as one script (the second walk); the first walk was typed step by step.", "is the afternoon as one script (the second and the third walk); the first walk was typed step by step.");
rep("`out/20-second-walk-counts.txt`:\n  the counts of the second walk.", "`out/20-second-walk-counts.txt`\n  and `out/32-tip-walk-counts.txt`: the counts of the second and the third walk.");
rep("Two walks on one host, the second a script of the first; the further runs once each.", "Three walks on one host, the second and the third a script of the first, the third on a build of the default\nbranch's tip; the further runs once each.");
writeFileSync(f, s);
