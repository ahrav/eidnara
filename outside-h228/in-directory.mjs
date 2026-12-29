// Outside seat h228: starts Pi's CLI, as the end-to-end harness starts it, in a directory below the harness's
// working directory whose name only `printf` can write (H228_DIR_OCTAL, with octal escapes for its bytes).
import { spawn } from "node:child_process";

const line = 'cd "$(printf "$H228_DIR_OCTAL")" && exec node "$H228_PI_CLI" "$@"';
const child = spawn("sh", ["-c", line, "sh", ...process.argv.slice(2)], { stdio: "inherit" });
for (const signal of ["SIGTERM", "SIGINT", "SIGHUP"]) process.on(signal, () => child.kill(signal));
child.on("exit", (code, signal) => process.exit(signal ? 1 : (code ?? 1)));
