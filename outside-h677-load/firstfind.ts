// Seat h677: behind a start of the daemon, ask one Find until it is answered complete; print each word on the way and the time.
import { Gateway, reports } from "./lib";
const [root, projDir, person] = process.argv.slice(2);
const t0 = performance.now();
const seen: string[] = [];
for (let i = 0; i < 2000; i++) {
  const g = new Gateway(root);
  let word = "";
  try {
    await g.bind("proj-01", person, { directory: `${projDir}/proj-01`, existing_project: true, host_session: "firstfind" });
    const f = await g.find("deploy", 32);
    word = `${(f.answer.results ?? []).length} results ${reports(f.answer)}`;
  } catch (e) { word = String(e).replace(/^.*bind failed: /, "bind: ").slice(0, 120); }
  await g.close();
  if (seen.at(-1)?.split(" @")[0] !== word) seen.push(`${word} @${((performance.now() - t0) / 1000).toFixed(2)}s`);
  if (word.includes("complete")) break;
  await Bun.sleep(50);
}
console.log(seen.join(" ; "));
