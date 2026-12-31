// windows.ts <times.json> <seconds a window>: the medians of a writer's statements, window by window. A statement
// starts 100 ms behind the start of the one before it, or at that one's end where it took longer.
const times: number[] = JSON.parse(await Bun.file(process.argv[2]).text());
const width = Number(process.argv[3]) * 1000;
let at = 0;
const windows: number[][] = [];
for (const ms of times) {
  const index = Math.floor(at / width);
  (windows[index] ??= []).push(ms);
  at += Math.max(ms, 100);
}
console.log(
  windows
    .map((window, index) => {
      const sorted = [...window].sort((a, b) => a - b);
      return `${index * Number(process.argv[3])}s: n=${window.length} median=${sorted[Math.floor(sorted.length / 2)]} over100=${window.filter((ms) => ms > 100).length} longest=${sorted[sorted.length - 1]}`;
    })
    .join("\n"),
);
