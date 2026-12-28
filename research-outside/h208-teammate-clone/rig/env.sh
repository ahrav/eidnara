# Seat h208's three people. `as ada <command>` runs a command as that person. After seat h206's env.sh
# (origin/eid-outside/eid-1/outside-h206-usability). Each person: a HOME, data home, configuration home, Pi agent
# directory and temp dir of their own (a "machine" each), the repository's fixture key for Bedrock, a proxy of their
# own with the seat's certificate, a tmux server on a socket of their own, a git configuration of their own.
# The login's own configuration is not read and not written.
S=/data/tsw/tmp/h208.Ni8ZSD
R=/home/tsw/research/outside
port_of() { case "$1" in ada) echo 18281;; ben) echo 18282;; cyd) echo 18283;; esac; }
uenv() {
  local who=$1 h=$S/home/$1 p; p=$(port_of "$1")
  echo PATH=/opt/node/line-24/bin:$S/inst/node_modules/.bin:/home/tsw/.local/bin:/usr/local/bin:/usr/bin:/bin
  echo HOME=$h XDG_DATA_HOME=$h/.local/share XDG_CONFIG_HOME=$h/.config XDG_CACHE_HOME=$h/.cache XDG_STATE_HOME=$h/.local/state
  echo PI_CODING_AGENT_DIR=$h/.pi/agent
  echo TERM=xterm-256color LANG=C.UTF-8 SHELL=/bin/bash USER=$who LOGNAME=$who TMPDIR=$S/tmp-$who
  echo AWS_ACCESS_KEY_ID=AKIDBEDROCKONLYE2E AWS_SECRET_ACCESS_KEY=bedrock/only+e2e/secret AWS_SESSION_TOKEN=bedrock-only-e2e-session-token AWS_REGION=us-east-1
  echo AWS_BEDROCK_FORCE_HTTP1=1
  echo HTTPS_PROXY=http://127.0.0.1:$p https_proxy=http://127.0.0.1:$p HTTP_PROXY=http://127.0.0.1:$p http_proxy=http://127.0.0.1:$p
  echo ALL_PROXY=http://127.0.0.1:$p all_proxy=http://127.0.0.1:$p
  echo NO_PROXY=127.0.0.1,localhost,::1 no_proxy=127.0.0.1,localhost,::1
  echo NODE_EXTRA_CA_CERTS=$R/proxy-$who/cert.pem
  echo GIT_CONFIG_GLOBAL=$h/.gitconfig GIT_CONFIG_NOSYSTEM=1
}
as() { local who=$1; shift; env -i $(uenv "$who") "$@"; }
# tmux of that person, on its own socket.
tm() { local who=$1; shift; env -i $(uenv "$who") tmux -L h208$who "$@"; }
# what a pane shows now
shot() { tm "$1" capture-pane -p -t "$2" | sed -e 's/[[:space:]]*$//' | cat -s; }
