# Sourced by every script here. H265_SCR names a scratch directory of the caller's own (at most 60 bytes, so that a data
# root below it stays within the 84 bytes the product takes); H265_REPO the checkout whose build is under test.
: "${H265_SCR:?set H265_SCR to a scratch directory of your own, at most 60 bytes}"
export SCR="$H265_SCR"
export TOOLS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export H265_REPO="${H265_REPO:-$(cd "$TOOLS/../.." && pwd)}"
export PATH=/opt/node/line-24/bin:$PATH
export EHOST="${EHOST:-$SCR/build/payload/bin/eidnara-host}"
[ -f "$SCR/build/payload-manifest.json" ] && export DIGEST="$(head -c -1 "$SCR/build/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)"
# H265_HOME names the home whose .config/eidnara/eidnara.jsonc the daemon reads (default $SCR/home); H265_PIDAY the Pi
# session script that day.sh and asksnap.sh run (default piday.ts; piday-extract.ts answers capture's prompt as well).
# host <root> <args...>: the launcher under the data root $SCR/<root>, with a home and a configuration directory of the
# test's own, so that the login's configuration is neither read nor written.
host() { local root="$1"; shift; HOME="${H265_HOME:-$SCR/home}" XDG_CONFIG_HOME="${H265_HOME:-$SCR/home}/.config" XDG_DATA_HOME="$SCR/$root" "$EHOST" "$@"; }
