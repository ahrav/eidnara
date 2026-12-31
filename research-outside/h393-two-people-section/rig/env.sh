# Seat h393's two people, mira and otto, under ONE login. `as mira <command>` runs a command as that person.
# After seat h239's env.sh (origin/eid-outside/eid-1/outside-h239-usability), which follows h208's and h206's.
# What differs from h239's: the two people here share what one login shares. One HOME, one configuration home
# (~/.config, so one user file), one temporary directory, one install directory. A person has of their own only what
# the README's section "Two people on one machine" tells them to set apart: XDG_DATA_HOME and PI_CODING_AGENT_DIR,
# as the arrangement file says. The proxy with the scripted model is the seat's instrument: one a person, so that a
# model request can be laid to a person. EIDNARA_WHO is the person's name for a user file that reads `{env:EIDNARA_WHO}`.
# The login's own configuration is not read and not written: HOME is the seat's scratch home.
S=/data/tsw/tmp/h393.sltjlF
R=/home/tsw/research/outside
H=$S/home
port_of() { case "$1" in mira) echo 18391;; otto) echo 18392;; esac; }
# arrangement: DH_<who> the data home, PD_<who> the Pi directory (unset: Pi's default under the one HOME)
[ -f $R/rig/arrangement.sh ] && . $R/rig/arrangement.sh
dh_of() { local v=DH_$1; echo "${!v:-$H/.local/share}"; }
pd_of() { local v=PD_$1; echo "${!v:-}"; }
uenv() {
  local who=$1 p pd; p=$(port_of "$1"); pd=$(pd_of "$1")
  echo PATH=/opt/node/line-24/bin:$H/eidnara-install/node_modules/.bin:/home/tsw/.local/bin:/home/tsw/.pi/agent/bin:/usr/local/bin:/usr/bin:/bin
  echo HOME=$H XDG_DATA_HOME=$(dh_of "$who")
  [ -n "$pd" ] && echo PI_CODING_AGENT_DIR=$pd
  echo TERM=xterm-256color LANG=C.UTF-8 SHELL=/bin/bash USER=dev LOGNAME=dev TMPDIR=$S/tmp
  echo EIDNARA_WHO=$who
  echo AWS_ACCESS_KEY_ID=AKIDBEDROCKONLYE2E AWS_SECRET_ACCESS_KEY=bedrock/only+e2e/secret AWS_SESSION_TOKEN=bedrock-only-e2e-session-token AWS_REGION=us-east-1
  echo AWS_BEDROCK_FORCE_HTTP1=1
  echo HTTPS_PROXY=http://127.0.0.1:$p https_proxy=http://127.0.0.1:$p HTTP_PROXY=http://127.0.0.1:$p http_proxy=http://127.0.0.1:$p
  echo ALL_PROXY=http://127.0.0.1:$p all_proxy=http://127.0.0.1:$p
  echo NO_PROXY=127.0.0.1,localhost,::1 no_proxy=127.0.0.1,localhost,::1
  echo NODE_EXTRA_CA_CERTS=$R/proxy-$who/cert.pem
  echo GIT_CONFIG_GLOBAL=$H/.gitconfig GIT_CONFIG_NOSYSTEM=1
}
as() { local who=$1; shift; env -i $(uenv "$who") "$@"; }
# the login without the proxy (for `npm install` alone, which asks the registry)
asnet() { env -i PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin HOME=$H TMPDIR=$S/tmp "$@"; }
# tmux of that person, on its own socket (the socket stands in the real /tmp, outside the product's reach).
tm() { local who=$1; shift; env -i $(uenv "$who") tmux -L h393$who "$@"; }
# what a pane shows now
shot() { tm "$1" capture-pane -p -t "$2" | sed -e 's/[[:space:]]*$//' | cat -s; }
