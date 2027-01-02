import { existsSync, readFileSync, realpathSync } from "node:fs";
import { dirname, join } from "node:path";

/** The release of the Pi that runs this process, whose script `argv[1]` names. A packaged Pi and another host have none here. */
export function runningPiRelease(): string | undefined {
    try {
        let root = dirname(realpathSync(process.argv[1] ?? ""));
        while (!existsSync(join(root, "package.json")) && root !== dirname(root))
            root = dirname(root);
        const { name, version } = JSON.parse(readFileSync(join(root, "package.json"), "utf-8"));
        return name.endsWith("/pi-coding-agent") ? String(version) : undefined;
    } catch {
        return undefined;
    }
}
