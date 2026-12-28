import { rmSync } from "node:fs";

export function noteFixtureRoot(path: string): string {
    return path;
}

export function removeFixtureRoot(path: string): void {
    rmSync(path, { recursive: true, force: true });
}
