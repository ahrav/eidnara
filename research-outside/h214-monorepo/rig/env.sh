# Seat h214's one person. `u <command>` runs a command as that person. After seat h212's env.sh (which follows h208's and h206's).
# A HOME, data home, configuration home, Pi agent directory and temp dir of its own, the repository's fixture key for
# Bedrock, the seat's proxy and certificate, a tmux server on a socket of its own, a git configuration of its own.
# The login's own configuration is not read and not written.
S=/data/tsw/tmp/h214.paKp8r
R=/home/tsw/research/outside
H=$S/h
UENV=(
  PATH=/opt/node/line-24/bin:$H/eidnara-install/node_modules/.bin:/home/tsw/.local/bin:/usr/local/bin:/usr/bin:/bin
  HOME=$H XDG_DATA_HOME=$H/.local/share XDG_CONFIG_HOME=$H/.config XDG_CACHE_HOME=$H/.cache XDG_STATE_HOME=$H/.local/state
  PI_CODING_AGENT_DIR=$H/.pi/agent
  TERM=xterm-256color LANG=C.UTF-8 SHELL=/bin/bash USER=nora LOGNAME=nora TMPDIR=$S/t
  AWS_ACCESS_KEY_ID=AKIDBEDROCKONLYE2E AWS_SECRET_ACCESS_KEY=bedrock/only+e2e/secret AWS_SESSION_TOKEN=bedrock-only-e2e-session-token AWS_REGION=us-east-1
  AWS_BEDROCK_FORCE_HTTP1=1
  HTTPS_PROXY=http://127.0.0.1:18214 https_proxy=http://127.0.0.1:18214
  HTTP_PROXY=http://127.0.0.1:18214 http_proxy=http://127.0.0.1:18214
  ALL_PROXY=http://127.0.0.1:18214 all_proxy=http://127.0.0.1:18214
  NO_PROXY=127.0.0.1,localhost,::1 no_proxy=127.0.0.1,localhost,::1
  NODE_EXTRA_CA_CERTS=$R/proxy/cert.pem
  GIT_CONFIG_GLOBAL=$H/.gitconfig GIT_CONFIG_NOSYSTEM=1
)
u() { env -i "${UENV[@]}" "$@"; }
# the same person without the proxy (for `npm install` alone, which asks the registry)
unet() { env -i PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin HOME=$H XDG_DATA_HOME=$H/.local/share XDG_CONFIG_HOME=$H/.config XDG_CACHE_HOME=$H/.cache TMPDIR=$S/t "$@"; }
# tmux of that person, on its own socket
tm() { env -i "${UENV[@]}" tmux -L h214 "$@"; }
