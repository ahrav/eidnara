// What the plugin's own functions answer for a directory under the HOME of the environment, with the home
// directory found as the plugin finds it (`os.homedir()`); git is not started.
// Run: HOME=<value> bun run plugin-home.ts <directory>
//      bun build plugin-home.ts --target node --outfile plugin-home.mjs && HOME=<value> node plugin-home.mjs <directory>
import { homedir } from "node:os";
import {
    __setProjectIdentityTestHooks,
    resolveProjectIdentityForSession,
    resolveProjectRootDirectory,
} from "../../../../packages/opencode-plugin/src/features/context/project-identity";
import { runtime } from "./trees";

__setProjectIdentityTestHooks({
    execFileSync: (() => "0123456789abcdef0123456789abcdef01234567\n") as never,
});
const directory = process.argv[2] as string;
const binds = resolveProjectIdentityForSession(directory, false) !== undefined;
const answer = binds
    ? `binds the root ${resolveProjectRootDirectory(directory)}`
    : "binds no project (the home rule)";
console.log(`${runtime()}: os.homedir()=${JSON.stringify(homedir())}: ${answer}`);
