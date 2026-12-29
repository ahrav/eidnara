// h228: the plugins' own root for both names of each pair (given as a directory string, as OpenCode hands one over)
import { resolveProjectRootDirectory } from "/data/tsw/checkout/packages/opencode-plugin/src/features/context/project-identity";
const pairs: [string, string, string][] = JSON.parse(process.argv[2]);
for (const [label, x, y] of pairs) {
    const [rx, ry] = [resolveProjectRootDirectory(x), resolveProjectRootDirectory(y)];
    console.log(`${label}\tdirectory\tplugin-root-function\t${rx === ry ? "one" : "two"}\tX=${JSON.stringify(rx)} Y=${JSON.stringify(ry)}`);
}
