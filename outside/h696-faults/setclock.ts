// usage: bun setclock.ts <file> <offset seconds, may be negative or fractional>
import { openSync, writeSync, closeSync, existsSync } from "node:fs";
const [file, seconds] = [process.argv[2], Number(process.argv[3])];
const buffer = Buffer.alloc(8);
buffer.writeBigInt64LE(BigInt(Math.round(seconds * 1e9)));
const fd = openSync(file, existsSync(file) ? "r+" : "w+");
writeSync(fd, buffer, 0, 8, 0);
closeSync(fd);
