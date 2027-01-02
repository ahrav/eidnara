
// usage: bun all-cases.ts <case>            runs the case on its own build
//        bun all-cases.ts proto-<case>      runs a clock case on the prototype's build
const asked = process.argv[2] ?? "";
const on_proto = asked.startsWith("proto-");
const name = on_proto ? asked.slice(6) : asked;
const chosen = cases[name];
if (!chosen) {
    console.log(Object.keys(cases).join("\n"));
    process.exit(2);
}
const at = new Case(asked, on_proto ? "proto" : chosen.build);
try {
    chosen.before?.(at);
    at.start();
    const told = await chosen.run(at);
    at.note(`RESULT ${asked}: ${told}`);
} catch (error) {
    at.note(`RESULT ${asked}: the case broke off: ${error instanceof Error ? error.stack : error}`);
} finally {
    at.end();
}
process.exit(0);
