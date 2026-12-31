// fsync.ts: what one fsync of a small file, and one of its directory, costs on the file system of a path.
// usage: bun fsync.ts <dir> <count>
import { closeSync, fsyncSync, mkdirSync, openSync, rmSync, writeSync } from "node:fs";
const [dir, countArg] = process.argv.slice(2);
const count = Number(countArg);
mkdirSync(dir, { recursive: true });
const fd = openSync(`${dir}/probe`, "w");
const dfd = openSync(dir, "r");
const buf = Buffer.alloc(4096, 1);
let t0 = performance.now();
for (let i = 0; i < count; i += 1) {
    writeSync(fd, buf, 0, 4096, 0);
    fsyncSync(fd);
}
const file = (performance.now() - t0) / count;
t0 = performance.now();
for (let i = 0; i < count; i += 1) fsyncSync(dfd);
const directory = (performance.now() - t0) / count;
closeSync(fd);
closeSync(dfd);
rmSync(`${dir}/probe`);
console.log(JSON.stringify({ dir, count, file_fsync_us: Math.round(file * 1000), dir_fsync_us: Math.round(directory * 1000) }));
