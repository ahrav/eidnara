# The environment of the seat's newcomer: a home of its own, the README's install on PATH, made-up AWS values.
export HOME=/data/tsw/tmp/h351-m5DNhH/p/home
export XDG_DATA_HOME=/data/tsw/tmp/h351-m5DNhH/p/d
unset XDG_CONFIG_HOME XDG_CACHE_HOME XDG_STATE_HOME
for name in $(env | cut -d= -f1 | grep -E '^(PI_|AWS_|ANTHROPIC_|OPENAI_|GOOGLE_|GEMINI_)'); do unset "$name"; done
export PATH=/data/tsw/tmp/h351-m5DNhH/p/bin:/data/tsw/tmp/h351-m5DNhH/install/node_modules/.bin:/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
export AWS_ACCESS_KEY_ID=AKIDBEDROCKONLYE2E AWS_SECRET_ACCESS_KEY=bedrock/only+e2e/secret AWS_SESSION_TOKEN=bedrock-only-e2e-session-token AWS_REGION=us-east-1
