# The person's shell for the tool-only house (seat h509): the same HOME and PATH, and Claude Code pointed at the scripted model.
source /data/tsw/tmp/h509.sBC2w0/rig/person-env.sh
unset HTTPS_PROXY NODE_EXTRA_CA_CERTS AWS_ACCESS_KEY_ID AWS_SECRET_ACCESS_KEY AWS_REGION
export ANTHROPIC_BASE_URL=http://127.0.0.1:18510
export ANTHROPIC_API_KEY=h509-scripted-only-key-of-no-account
export DISABLE_AUTOUPDATER=1 DISABLE_TELEMETRY=1 DISABLE_ERROR_REPORTING=1 CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1
