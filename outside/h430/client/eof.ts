// Outside seat h430: what Bun's line reader gives at the end of the input.
let n = 0;
for await (const line of console) {
  n += 1;
  process.stdout.write(`line ${n}: ${JSON.stringify(line)}\n`);
}
process.stdout.write(`lines: ${n}\n`);
