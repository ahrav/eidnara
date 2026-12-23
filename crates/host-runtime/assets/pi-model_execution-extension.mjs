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
// the process with status 1 before the request leaves. The adapter reports
// that exit as a failed run.
//
// The hook also owns where a run writes provider cache entries; see
// `withoutConversationCacheMarkers`.
//
// The requested values arrive through adapter-owned environment
// variables set by host-runtime's Pi backend; they are plain bounded numbers
// and one flag, never prompt or credential material.
//
// The flag asks for the caller's system text as written. Pi appends its own
// sections, such as the model and the working directory, to a custom system
// prompt; a caller whose evidence carries its own context sets the flag, and
// the hook gives the model the custom prompt alone.

const MAX_OUTPUT_TOKENS_ENV = "EIDNARA_MODEL_EXECUTION_MAX_OUTPUT_TOKENS";
const TEMPERATURE_ENV = "EIDNARA_MODEL_EXECUTION_TEMPERATURE";
const PLAIN_SYSTEM_ENV = "EIDNARA_MODEL_EXECUTION_PLAIN_SYSTEM";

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

// Writes the reason and ends the process with status 1; the exit runs even
// when standard error cannot be written.
function refuse(reason) {
	try {
		process.stderr.write(`model_execution payload hook: ${reason}\n`);
	} finally {
		process.exit(1);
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
		const model = requestModel(ctx);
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
