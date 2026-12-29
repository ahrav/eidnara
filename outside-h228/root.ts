// h228: the project root that the plugins' own function gives for the directory a harness hands it
import { resolveProjectRootDirectory } from "/data/tsw/checkout/packages/opencode-plugin/src/features/context/project-identity";
const dir = process.argv[2] ?? process.cwd();
const root = resolveProjectRootDirectory(dir);
console.log(JSON.stringify({ cwd: process.cwd(), given: dir, root, rootHex: Buffer.from(root, "utf8").toString("hex") }));
