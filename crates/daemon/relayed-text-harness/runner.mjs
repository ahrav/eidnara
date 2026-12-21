// The model step of the relayed-text harness; `README.md` beside this file gives the method.
//
// Sends each scenario's dumped capture work to a model through Pi in print mode, with the arguments the
// daemon's Pi backend builds (`crates/host-runtime/src/model_execution/pi.rs`) and the product's own payload
// hook with its plain-system flag, so the model gets the capture instructions as written and the work's
// prompt as its one user message, with no tools and no reasoning level.
//
// usage: RELAYED_TEXT_RUN=<run directory> bun runner.mjs <tag>=<provider/model>[,...] <runs> [<scenario>...]
//
// Writes `<scenario>.<tag>.<run>.reply.txt`, the model's text word for word, and `<...>.meta.json`, the run's
// model, stop reason and usage, where the run ended with the stop reason `stop`, which is the one reply the
// plugin's capture executor submits; any other end writes `<...>.fail.json` and is run again by the next call.
import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

const here = import.meta.dir;
const run = process.env.RELAYED_TEXT_RUN;
const [modelsArg, runsArg, ...names] = process.argv.slice(2);
if (!run || !modelsArg || !(Number(runsArg) > 0)) {
	console.error("usage: RELAYED_TEXT_RUN=<run directory> bun runner.mjs <tag>=<provider/model>[,...] <runs> [<scenario>...]");
	process.exit(2);
}
const hook = path.resolve(here, "../../host-runtime/assets/pi-model_execution-extension.mjs");
const models = modelsArg.split(",").map((entry) => entry.split("="));
const runs = Number(runsArg);
const scenarios = JSON.parse(fs.readFileSync(path.join(here, "scenarios.json"), "utf8")).filter(
	(scenario) => names.length === 0 || names.includes(scenario.name),
);

function once(scenario, tag, model, index) {
	const stem = path.join(run, `${scenario.name}.${tag}.${index}`);
	if (fs.existsSync(`${stem}.meta.json`)) return Promise.resolve();
	const work = JSON.parse(fs.readFileSync(path.join(run, `${scenario.name}.work.json`), "utf8"));
	const args = [
		"--print", "--mode", "json", "--no-session", "--no-skills", "--no-prompt-templates",
		"--no-context-files", "--no-tools", "--no-approve", "--no-extensions",
		"--extension", hook,
		"--system-prompt", path.join(run, `${scenario.name}.system.txt`),
		"--model", model, "--thinking", "off",
	];
	const env = {
		...process.env,
		EIDNARA_MODEL_EXECUTION_MAX_OUTPUT_TOKENS: String(work.max_output_tokens),
		EIDNARA_MODEL_EXECUTION_PLAIN_SYSTEM: "1",
	};
	return new Promise((resolve) => {
		const started = Date.now();
		const child = spawn("pi", args, { env, cwd: run, stdio: ["pipe", "pipe", "pipe"] });
		let out = "";
		let err = "";
		child.stdout.on("data", (chunk) => (out += chunk));
		child.stderr.on("data", (chunk) => (err += chunk));
		child.stdin.end(fs.readFileSync(path.join(run, `${scenario.name}.prompt.txt`)));
		const timer = setTimeout(() => child.kill("SIGKILL"), work.max_duration_ms + 30000);
		child.on("close", (code) => {
			clearTimeout(timer);
			let final;
			for (const line of out.split("\n")) {
				if (!line.startsWith("{")) continue;
				try {
					const event = JSON.parse(line);
					if (event.type === "agent_end") final = event.messages.filter((m) => m.role === "assistant").at(-1);
				} catch {}
			}
			const text = (final?.content ?? []).filter((block) => block.type === "text").map((block) => block.text).join("");
			const meta = {
				scenario: scenario.name, tag, model, run: index, exit: code, ms: Date.now() - started,
				stopReason: final?.stopReason, usage: final?.usage, provider: final?.provider, answered: final?.model,
				stderr: err.slice(0, 400),
			};
			const ok = code === 0 && final?.stopReason === "stop";
			if (ok) fs.writeFileSync(`${stem}.reply.txt`, text);
			fs.rmSync(`${stem}.fail.json`, { force: true });
			fs.writeFileSync(ok ? `${stem}.meta.json` : `${stem}.fail.json`, JSON.stringify(meta));
			resolve();
		});
	});
}

const jobs = [];
for (const scenario of scenarios) {
	for (const [tag, model] of models) {
		for (let index = 1; index <= runs; index++) jobs.push([scenario, tag, model, index]);
	}
}
let next = 0;
async function worker() {
	while (next < jobs.length) await once(...jobs[next++]);
}
await Promise.all(Array.from({ length: Number(process.env.RELAYED_TEXT_PARALLEL ?? 6) }, worker));
console.log(`ran ${jobs.length} jobs`);
