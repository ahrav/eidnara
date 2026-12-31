# The person's shell for the tool-only house (seat h460): the same HOME and PATH, Claude Code 2.1.358 on Amazon Bedrock.
source /data/tsw/tmp/h460.7n0T02/rig/person-env.sh
export PATH=$S/cc/node_modules/.bin:$PATH
export CLAUDE_CODE_USE_BEDROCK=1
export ANTHROPIC_MODEL=${CC_MODEL:-global.anthropic.claude-haiku-5-5}
export ANTHROPIC_SMALL_FAST_MODEL=global.anthropic.claude-haiku-5-5
export DISABLE_AUTOUPDATER=1 DISABLE_TELEMETRY=1 DISABLE_ERROR_REPORTING=1 CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1
