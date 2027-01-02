// Outside seat h718: the plugins' own resolver of a project's root, called as a function (no harness, no session),
// for the directory given; run once healthy and once under a tracer that fails every call on <checkout>/.git.
import { resolveProjectRootDirectory } from "/data/tsw/checkout/packages/opencode-plugin/src/features/context/project-identity.ts";
console.log(`resolveProjectRootDirectory(${process.argv[2]}) = ${resolveProjectRootDirectory(process.argv[2])}`);
