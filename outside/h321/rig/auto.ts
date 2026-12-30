// Seat h253: runs a command at a pseudo terminal and answers the product's setup as a person who agrees would.
// bun auto.ts <timeoutMs> -- cmd args...
// Rules, tried on a quiet screen against what was printed since the last key: the summarizer question with no model gets
// "Choose a summarizer model" and the model's id; every other question gets Enter. Prints all that stood on the screen.
const [timeoutArg, dash, ...command] = process.argv.slice(2);
if (dash !== "--") throw new Error("usage: bun auto.ts <timeoutMs> -- cmd args...");
const MODEL = "us.anthropic.claude-haiku-4-5";
const plain = (t: string): string => t.replace(/\x1b\[[0-9;?]*[A-Za-z]/g, "").replaceAll("\r", "");
let output = "";
let heardAt = Date.now();
const decoder = new TextDecoder();
const child = Bun.spawn(command, {
    env: { ...process.env, TERM: "xterm-256color" },
    terminal: { cols: 200, rows: 60, data(_t, bytes) { output += decoder.decode(bytes, { stream: true }); heardAt = Date.now(); } },
});
let over = false;
void child.exited.then(() => { over = true; });
const deadline = Date.now() + Number(timeoutArg);
let from = 0;
let typedModel = false;
const keys: string[] = [];
const send = (what: string, raw: string): void => {
    keys.push(what);
    from = output.length;
    child.terminal?.write(raw);
};
while (!over && Date.now() < deadline) {
    await Bun.sleep(60);
    if (Date.now() - heardAt < 500) continue;
    const screen = plain(output.slice(from));
    if (!screen.trim()) continue;
    const tail = screen.slice(-1500);
    if (/● Keep the existing summarizer (settings|chain) \(no model is configured\)/.test(tail)) send("Down (to: Choose a summarizer model)", "\x1b[B");
    else if (/● Choose a summarizer model/.test(tail) && /Enter: confirm/.test(tail)) send("Enter (Choose a summarizer model)", "\r");
    else if (/type a provider\/model id/.test(tail)) send("the model's id, Enter", `amazon-bedrock/${MODEL}-20251001-v1:0\r`);
    else if (/Type: to search/.test(tail) && !typedModel) { typedModel = true; send(`typed ${MODEL}`, MODEL); }
    else if (/Type: to search/.test(tail) && typedModel && /match/.test(tail)) send("Enter (the one match)", "\r");
    else if (/Yes \/ ○ No|○ Yes \/ ● No|Enter: confirm|\? *$/m.test(tail) && /◆/.test(tail)) send("Enter", "\r");
}
if (!over) child.kill("SIGKILL");
console.log(plain(output));
console.log(`--- keys: ${keys.join(" | ")}`);
console.log(`--- exit ${over ? await child.exited : "killed at the time limit"}`);
child.terminal?.close();
