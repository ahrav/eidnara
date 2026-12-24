// Bundled ModelExecution payload hook (KTD8, R16-R18).
//
// Loaded LAST via an explicit `--extension` flag so it runs after every
// trusted daemon-owner provider extension in Pi's load-ordered
// `before_provider_request` chain: whatever an earlier extension did to the
// payload, this hook owns the final generation contract.
//
// It replaces the provider-native output-token fields and any explicitly
// requested temperature. A request can leave temperature absent so
// reasoning-only models keep their native decoding behavior. A model whose
// Pi registry entry sets `compat.supportsTemperature: false` receives no
// temperature at all: the hook sends none, as Pi's own provider does, and
// removes any `temperature` an earlier handler left in a place it owns,
// since that API refuses the field and a refused request costs a whole
// retried run.
// The hook preserves every unrelated payload field. Pi's runner catches a
// handler's exception, reports it, and sends the payload as it stood before
// that handler, so every refusal here, and any exception while the hook
// validates or rewrites a payload, writes a reason to standard error and ends
// the process with a failing status before the request leaves. The adapter
// reports that exit as a failed run.
//
// The hook also owns where a run writes provider cache entries; see
// `withoutConversationCacheMarkers`. It holds the run to the model that its
// caller named; see `isNamedModel`.
//
// The requested values arrive through adapter-owned environment
// variables set by host-runtime's Pi backend; they are plain bounded numbers,
// the name of the model, and one flag, never prompt or credential material.
//
// The flag asks for the caller's system text as written. Pi appends its own
// sections, such as the model and the working directory, to a custom system
// prompt; a caller whose evidence carries its own context sets the flag, and
// the hook gives the model the custom prompt alone.

const MAX_OUTPUT_TOKENS_ENV = "EIDNARA_MODEL_EXECUTION_MAX_OUTPUT_TOKENS";
const TEMPERATURE_ENV = "EIDNARA_MODEL_EXECUTION_TEMPERATURE";
const PLAIN_SYSTEM_ENV = "EIDNARA_MODEL_EXECUTION_PLAIN_SYSTEM";
const MODEL_ENV = "EIDNARA_MODEL_EXECUTION_MODEL";

// What may stand around a model's name in the id Pi lists for it: a region and
// a vendor before it (`us.anthropic.`), a date and a version after it
// (`-20251001-v1:0`). Without its second number only `-v1` is a version: any other
// `-v2` is part of a name, as `nemotron-nano-12b` is another model than
// `nemotron-nano-12b-v2`. The daemon's `ModelName` in
// `memory_reviewer/host_execution.rs` has the same rule. `THINKING_LEVEL` is Pi's
// own suffix of a name. No name leaves `us-gov.` out: GovCloud has its own prices,
// and an account of the other regions does not reach it.
const BEFORE_NAME = /^(?!us-gov\.)(?:[a-z-]+\.){0,2}$/;
const AFTER_NAME = /^(?:-(?:\d{8}|\d{4}-\d{2}-\d{2}))?(?:-v(?:\d+:\d+|1))?$/;
// Some ids write the version without its `v`. Behind a digit the first number can
// be one more of another name: `claude-fable-5-1` is not `claude-fable-5`.
const BARE_VERSION = /^-\d+:\d+$/;
const THINKING_LEVEL = /:(?:off|minimal|low|medium|high|xhigh|max)$/;

// Each place a payload can carry its output-token cap: a top-level `field`, or
// `key` inside the nested generation object `object`. `apis` names the Pi model
// APIs whose adapter reads the cap there. A payload passes the guard only when
// it carries the place its request's model API reads, and the hook rewrites
// every place it carries, so a larger limit an earlier extension left in a
// second place does not reach the provider. `config` is the Google GenAI SDK's
// parameter object: the hook treats it as a generation object only on a
// request whose model API builds it.
const GENERATION_PLACES = [
	{ field: "max_output_tokens", apis: ["openai-codex-responses", "openai-responses"] },
	{ field: "max_completion_tokens", apis: ["openai-completions"] },
	{ field: "max_tokens", apis: ["anthropic-messages", "openai-completions"] },
	{ field: "maxOutputTokens", apis: [] },
	{ object: "generationConfig", key: "maxOutputTokens", apis: [] },
	{ object: "inferenceConfig", key: "maxTokens", apis: ["bedrock-converse-stream"] },
	{ object: "config", key: "maxOutputTokens", apis: ["google-generative-ai"], sdk: true },
];

// The exit status of a refused model. Pi ends with 1 for whatever fails in it
// and writes that to standard error as well, so the adapter reads the line of
// this refusal behind this status alone.
const ANOTHER_MODEL_STATUS = 86;

// Writes the reason and ends the process; the exit runs even when standard
// error cannot be written.
function refuse(reason, status = 1) {
	try {
		process.stderr.write(`model_execution payload hook: ${reason}\n`);
	} finally {
		process.exit(status);
	}
}

function requiredNumber(name) {
	const raw = process.env[name];
	const value = Number(raw);
	if (raw === undefined || raw === "" || !Number.isFinite(value)) {
		refuse(`missing or invalid ${name}`);
	}
	return value;
}

function isPlainObject(value) {
	return typeof value === "object" && value !== null && !Array.isArray(value);
}

// The model the request runs under, read once from the extension context; a
// context that cannot report its model yields none.
function requestModel(ctx) {
	try {
		const model = ctx?.model;
		return isPlainObject(model) ? model : undefined;
	} catch {
		return undefined;
	}
}

// Whether `model` is the one that `named`, a `provider/name`, asks for. For a
// name that is no listed id, Pi takes a listed model whose id or title holds the
// name as text: `claude-opus-4-6` finds `us.anthropic.claude-opus-4-6-v1`, which
// is the named model, and `gpt-6` finds `gpt-6.3-astra`, which is another one at
// another price. Only what `BEFORE_NAME`, `AFTER_NAME` and `BARE_VERSION` allow may
// stand around the name.
function isNamedModel(named, model) {
	const slash = named.indexOf("/");
	if (model.provider !== named.slice(0, slash)) return false;
	const id = model.id.toLowerCase();
	const name = named.slice(slash + 1).toLowerCase();
	return [name, name.replace(THINKING_LEVEL, "")].some((text) => {
		const at = id.lastIndexOf(text);
		if (at < 0 || !BEFORE_NAME.test(id.slice(0, at))) return false;
		const behind = id.slice(at + text.length);
		return AFTER_NAME.test(behind) || (/\D$/.test(text) && BARE_VERSION.test(behind));
	});
}

// The Google GenAI SDK sends `config.httpOptions.extraBody` merged over the
// request body it built from `config`, so the members of that override win.
// `config` is the copy the hook returns. The hook copies each level of the
// override once, checks the copy, and installs it in `config`, so the request
// carries the values the hook checked. It writes the generation controls it
// owns into the override's `generationConfig`, the spelling of the body the SDK
// builds, and leaves one spelling of the cap in it.
function ownGoogleBodyOverride(config, withGeneration) {
	if (config.httpOptions === undefined) return;
	if (!isPlainObject(config.httpOptions)) refuse("unsupported config.httpOptions shape");
	const httpOptions = { ...config.httpOptions };
	config.httpOptions = httpOptions;
	if (httpOptions.extraBody === undefined || httpOptions.extraBody === null) return;
	if (!isPlainObject(httpOptions.extraBody)) refuse("unsupported config.httpOptions.extraBody shape");
	const extraBody = { ...httpOptions.extraBody };
	httpOptions.extraBody = extraBody;
	if ("generation_config" in extraBody) {
		refuse("unsupported config.httpOptions.extraBody.generation_config");
	}
	if (!("generationConfig" in extraBody)) return;
	if (!isPlainObject(extraBody.generationConfig)) {
		refuse("unsupported config.httpOptions.extraBody.generationConfig shape");
	}
	const generationConfig = withGeneration(extraBody.generationConfig, "maxOutputTokens");
	if ("max_output_tokens" in generationConfig) {
		refuse("unsupported config.httpOptions.extraBody.generationConfig.max_output_tokens");
	}
	extraBody.generationConfig = generationConfig;
}

// A run sends one user message and ends, so the only later request that
// can read its cache entry is Pi's retry of a failed attempt. A marker on
// it pays the provider's cache-write premium on every run for an entry only
// such a retry reads. The hook removes cache markers from user messages in
// the two spellings Pi's providers emit: a Bedrock Converse `cachePoint`
// member and an Anthropic `cache_control` member. A block's other members
// stay, and a block that held only a `cachePoint` is dropped. The system
// prompt keeps its marker, beside `messages` or on a `system` or `developer`
// message inside it, since later runs of the same caller send that prompt
// again.
// `withoutConversationCacheMarkers` in the Pi plugin's capture executor
// applies the same rule to memory-capture calls.
function withoutConversationCacheMarkers(messages) {
	return messages.map((message) => {
		if (!isPlainObject(message) || message.role !== "user" || !Array.isArray(message.content)) {
			return message;
		}
		const content = message.content.flatMap((block) => {
			if (
				!isPlainObject(block) ||
				!(Object.hasOwn(block, "cachePoint") || Object.hasOwn(block, "cache_control"))
			) {
				return [block];
			}
			const { cachePoint: _point, cache_control: _marker, ...rest } = block;
			const onlyMarker = Object.hasOwn(block, "cachePoint") && Object.keys(rest).length === 0;
			return onlyMarker ? [] : [rest];
		});
		return { ...message, content };
	});
}

// A provider adapter can add system text after the agent start replaced the
// prompt, as Pi's Anthropic adapter does with an identity block for an OAuth
// credential. A `system` array, the Anthropic Messages and Bedrock Converse
// spelling, passes when its one text block equals the caller's text; blocks
// without text, such as a `cachePoint`, are skipped. A payload that spells the
// system text another way passes on the replaced prompt alone.
function carriesWrittenSystem(written, payload) {
	if (written === undefined) return false;
	const system = isPlainObject(payload) ? payload.system : undefined;
	if (!Array.isArray(system)) return true;
	let found = false;
	for (const block of system) {
		if (!isPlainObject(block) || typeof block.text !== "string") continue;
		if (found || block.text !== written) return false;
		found = true;
	}
	return found;
}

export default function (pi) {
	const plainSystem = process.env[PLAIN_SYSTEM_ENV] === "1";
	let written;
	pi.on("before_agent_start", (event) => {
		if (!plainSystem) return undefined;
		const custom = event?.systemPromptOptions?.customPrompt;
		if (typeof custom !== "string" || custom === "") return undefined;
		written = custom;
		return { systemPrompt: custom };
	});
	function ownGeneration(event, ctx) {
		const model = requestModel(ctx);
		const named = process.env[MODEL_ENV];
		if (named !== undefined) {
			if (typeof model?.provider !== "string" || typeof model.id !== "string") {
				refuse("the request's model could not be read");
			}
			if (!isNamedModel(named, model)) {
				refuse(`another model: ${model.provider}/${model.id}`, ANOTHER_MODEL_STATUS);
			}
		}
		const payload = event?.payload;
		// Every check below reads `next`, the copy the hook returns, which holds each
		// top-level member as read once from the payload.
		const next = isPlainObject(payload) ? { ...payload } : payload;
		// A flagged run whose system text was not replaced, or whose request holds
		// other system text, would send the harness's own lines to
		// the model while its caller counts on the text as written.
		if (plainSystem && !carriesWrittenSystem(written, next)) {
			refuse("the system text could not be sent as written");
		}
		const maxOutputTokens = requiredNumber(MAX_OUTPUT_TOKENS_ENV);
		const requestedTemperature = process.env[TEMPERATURE_ENV] === undefined
			? undefined : requiredNumber(TEMPERATURE_ENV);
		if (!isPlainObject(next)) {
			refuse("unsupported provider payload shape");
		}
		const api = typeof model?.api === "string" ? model.api : undefined;
		const refusesTemperature = model?.compat?.supportsTemperature === false;
		const temperature = refusesTemperature ? undefined : requestedTemperature;
		const places = GENERATION_PLACES.filter(
			(place) => (place.object ?? place.field) in next && (!place.sdk || place.apis.includes(api)),
		);
		// A present but non-object generation object would be copied through unowned; the hook
		// refuses rather than forward a generation-control field it cannot cap.
		for (const place of places) {
			if (place.object !== undefined && !isPlainObject(next[place.object])) {
				refuse(`unsupported ${place.object} shape`);
			}
		}
		const sdk = places.some((place) => place.sdk);
		if (sdk && (typeof next.model !== "string" || !Array.isArray(next.contents))) {
			refuse("unsupported Google GenAI payload shape");
		}
		if (!places.some((place) => place.apis.includes(api))) {
			refuse(
				"no output-token field the request's model API reads; refusing to send without generation controls",
			);
		}
		const withGeneration = (value, key) => {
			const next = {
				...value,
				[key]: maxOutputTokens,
				...(temperature === undefined ? {} : { temperature }),
			};
			if (refusesTemperature) delete next.temperature;
			return next;
		};
		if (Array.isArray(next.messages)) {
			next.messages = withoutConversationCacheMarkers(next.messages);
		}
		const fields = places.filter((place) => place.object === undefined);
		for (const place of fields) {
			next[place.field] = maxOutputTokens;
		}
		if (fields.length > 0 && temperature !== undefined) {
			next.temperature = temperature;
		}
		if (refusesTemperature) {
			delete next.temperature;
		}
		for (const place of places) {
			if (place.object === undefined) continue;
			next[place.object] = withGeneration(next[place.object], place.key);
			if (place.sdk) ownGoogleBodyOverride(next[place.object], withGeneration);
		}
		return next;
	}
	pi.on("before_provider_request", (event, ctx) => {
		try {
			return ownGeneration(event, ctx);
		} catch {
			refuse("the provider payload could not be checked or rewritten");
		}
	});
	// A run is one admitted request. Pi answers a length stop or an overflow by compacting the
	// prompt and asking again, which would send a summary request outside the generation
	// contract and answer a summarized prompt; the hook cancels that compaction, so the stop
	// itself is the run's result.
	pi.on("session_before_compact", () => ({ cancel: true }));
}
