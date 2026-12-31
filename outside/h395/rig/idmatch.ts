// idmatch.ts: for each word, how many of the forty notes hold it in their text, and how many in their id alone.
const lines = (await Bun.file(process.argv[2]).text()).trim().split("\n");
const src = await Bun.file(process.argv[3]).text();
const texts: string[] = eval(src.slice(src.indexOf("const texts = [") + "const texts = ".length, src.indexOf("];") + 1));
const ids = new Map<number, string>();
for (const l of lines) { const [label, , id] = l.split(" "); ids.set(Number(label.slice(1)), id); }
for (const word of process.argv.slice(4)) {
  let inText = 0, idOnly = 0; const idOnlyRows: string[] = [];
  texts.forEach((t, i) => {
    const id = ids.get(i)!;
    if (t.toLowerCase().includes(word)) inText++;
    else if (id.toLowerCase().includes(word)) { idOnly++; idOnlyRows.push(`${id} "${t}"`); }
  });
  console.log(`word "${word}": in the text of ${inText}, in the id alone of ${idOnly}, together ${inText + idOnly}`);
  for (const r of idOnlyRows) console.log(`   id alone: ${r}`);
}
