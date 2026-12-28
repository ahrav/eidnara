# Seat h212's two machines. `as mara <command>` runs a command as the person on the old machine (m1),
# `as mkessler <command>` as the same person under the new machine's user name (m2).
# After seat h208's env.sh (origin/eid-outside/eid-1/outside-h208-ergonomics), which follows h206's.
# Each machine: a HOME, data home, configuration home, Pi agent directory and temp dir of its own, the repository's
# fixture key for Bedrock, a proxy of its own with the seat's certificate, a tmux server on a socket of its own,
# a git configuration of its own. The login's own configuration is not read and not written.
S=/data/tsw/tmp/h212.vXi7qf
R=/home/tsw/research/outside
home_of() { case "$1" in mara) echo $S/m1/home/mara;; mkessler) echo $S/m2/home/mkessler;; esac; }
port_of() { case "$1" in mara) echo 18291;; mkessler) echo 18292;; esac; }
uenv() {
  local who=$1 h p; h=$(home_of "$1"); p=$(port_of "$1")
  echo PATH=/opt/node/line-24/bin:$h/eidnara-install/node_modules/.bin:/home/tsw/.local/bin:/usr/local/bin:/usr/bin:/bin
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
# the same person's environment without the proxy (for `npm install` alone, which asks the registry)
asnet() { local who=$1 h; h=$(home_of "$1"); shift; env -i PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin HOME=$h XDG_DATA_HOME=$h/.local/share XDG_CONFIG_HOME=$h/.config XDG_CACHE_HOME=$h/.cache TMPDIR=$S/tmp-$who "$@"; }
# tmux of that person, on its own socket.
tm() { local who=$1; shift; env -i $(uenv "$who") tmux -L h212$who "$@"; }
# what a pane shows now
shot() { tm "$1" capture-pane -p -t "$2" | sed -e 's/[[:space:]]*$//' | cat -s; }
