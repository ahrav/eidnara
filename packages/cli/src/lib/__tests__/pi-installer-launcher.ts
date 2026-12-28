import { readFileSync } from "node:fs";
import { join } from "node:path";

/** The launcher that Pi's own installer lays at `bin/pi` of Pi's directory, as the installer of Pi 1.8.0 wrote it (MIT). */
export const PI_INSTALLERS_LAUNCHER = readFileSync(
    join(import.meta.dir, "pi-installer-launcher.txt"),
    "utf8",
);
