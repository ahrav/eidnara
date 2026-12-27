# Environment of seat h156's product runs: a HOME, a data root and a configuration of its own,
# and a proxy in the way of every call that leaves the host.
export S=/data/tsw/tmp/h156.GNzbC2
export HOME=$S/home
export XDG_CONFIG_HOME=$S/home/.config
export XDG_DATA_HOME=$S/d
export XDG_CACHE_HOME=$S/home/.cache
export XDG_STATE_HOME=$S/home/.state
export PI_CODING_AGENT_DIR=$S/home/.pi/agent
export PATH=$S/bin:$S/install/node_modules/.bin:/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
export HTTPS_PROXY=http://127.0.0.1:18156
export HTTP_PROXY=http://127.0.0.1:18156
export ALL_PROXY=http://127.0.0.1:18156
export NO_PROXY=127.0.0.1,localhost
export NODE_EXTRA_CA_CERTS=$S/ca.pem
# The runs of 27 December used another made-up value here; no real key stood in this environment.
export ANTHROPIC_API_KEY=fixture-key-of-seat-h156
unset AWS_PROFILE AWS_ACCESS_KEY_ID AWS_SECRET_ACCESS_KEY AWS_SESSION_TOKEN OPENAI_API_KEY GEMINI_API_KEY
