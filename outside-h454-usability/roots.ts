// seat h454: the root that the integrations' resolver names for each directory given, one JSON line each
import { resolveProjectRootDirectory } from "/data/tsw/checkout/packages/opencode-plugin/src/features/context/project-identity.ts";
for (const directory of process.argv.slice(2)) {
    let root: string;
    try {
        root = resolveProjectRootDirectory(directory);
    } catch (error) {
        root = `threw: ${error instanceof Error ? error.message : String(error)}`;
    }
    console.log(JSON.stringify({ directory, root }));
}
