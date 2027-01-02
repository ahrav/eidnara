#!/bin/sh
# Gives the Eidnara daemon of one login a system user of its own, so that no command of that login can read the daemon's
# store or the keys that it holds.
#
#   sh own-user.sh install <login> [<folder outside the home with projects> ...]
#   sh own-user.sh models <login> < <the file of 'eidnara daemon start-file'>
#   sh own-user.sh models <login> lay
#   sh own-user.sh remove <login>
#
# Root runs it from the unpacked package, in a directory that root alone can change: the daemon's program is copied from
# there. `install` once more updates the program. Each says what it has done and what is left for the login. `models` takes
# the login's keys, harnesses and addresses for summaries: it shows them first, and lays what it has shown when it is told.
set -eu
umask 022

fail() {
    echo "own-user: $*" >&2
    exit 1
}

[ "$(id -u)" = 0 ] || fail "only root can do this"
usage="usage: own-user.sh install <login> [<folder> ...], models <login> [lay], or remove <login>"
[ $# -ge 2 ] || fail "$usage"
act=$1
login=$2
shift 2
case $login in
    *[!a-z0-9_-]* | -* | "") fail "no login that this script takes: $login" ;;
esac
uid=$(id -u "$login") || fail "no such login"
gid=$(id -g "$login")
[ "$uid" != 0 ] || fail "root needs no daemon of this kind"
home=$(getent passwd "$login" | cut -d: -f6)
home=$(readlink -f "$home") || fail "the login has no home"
case $home in
    / | *[!A-Za-z0-9/._-]*) fail "no home that this script takes: $home" ;;
esac

name=eidnara-$login
package=$(dirname "$(readlink -f "$0")")
programs=/usr/local/lib/$name
data=/var/lib/$name
run=/run/$name
units=/etc/systemd/system
# The daemon gets this file at its start and cannot read it later. What else an administrator puts there stays.
settings=/etc/eidnara/$login.json
theirs=$home/.local/share/eidnara

# In the home only the login itself reads and writes: root would follow a link that a command of the login put there.
as_login() {
    setpriv --reuid "$uid" --regid "$gid" --init-groups env -i -C / HOME="$home" PATH=/usr/bin:/bin "$@"
}

as_daemon() {
    setpriv --reuid "$name" --regid "$name" --clear-groups env -i -C / PATH=/usr/bin:/bin "$@"
}

# Whether the user of $1 finds a store in the data home $2. The plugins keep files of their own beside one and without one.
has_store() {
    "$1" test -e "$2/eidnara/context/store.db" || "$1" test -e "$2/eidnara/context/kernel"
}

# Copies the store in the data home $2, as the user of $1, to the data home $4, as the user of $3: whole or not at all.
# The store alone goes: what lies beside it, as copies of programs, the daemon makes again. The daemon starts on no store
# that may have another account's memory: $5 is the file that says whose the copy is, for a copy that it gets.
copy_store() {
    coming=$4/eidnara.coming
    "$3" rm -rf "$coming"
    "$3" mkdir -p "$coming"
    # A pipe has the status of its last command alone, and a store that was read in part must not pass for a whole one.
    bad=$({ { "$1" tar -C "$2" -cf - --no-recursion eidnara --recursion eidnara/context || echo read >&3; } |
        "$3" tar -C "$coming" --no-same-owner -xpf - || echo write >&3; } 3>&1)
    [ -n "$bad" ] || bad=$("$3" find "$coming" ! -type d ! -type f)
    [ -z "$bad" ] || fail "the store in $2 was not copied ($bad). It is as it was"
    [ -z "${5:-}" ] || "$3" sh -c 'umask 077 && mkdir "$1" && printf %s "$2" >"$1/person.json"' - \
        "$coming/eidnara/harness-closures" "$5"
    if "$3" test -e "$4/eidnara"; then
        # No store, by the look ahead of this: what the plugins keep there goes on in the copy.
        "$3" cp -Rp "$4/eidnara/." "$coming/eidnara"
        "$3" mv "$4/eidnara" "$coming/before"
    fi
    "$3" mv "$coming/eidnara" "$4/eidnara"
    "$3" rm -rf "$coming"
}

[ "$act" = install ] || [ -e "$units/$name.service" ] || fail "$login has no daemon with a user of its own"
if [ "$act" = models ]; then
    # A command of the login can change its file at any time, so what root lays is the copy that root has seen.
    case $* in
        "")
            "$programs/package/payload/bin/eidnara-host" start-file "$settings" "$settings.new"
            echo "Nothing is laid yet. Look at each address, proxy and path above, then: sh own-user.sh models $login lay"
            ;;
        lay)
            [ -e "$settings.new" ] || fail "nothing was shown: give the login's file first"
            cp -p "$settings" "$settings.before"
            mv "$settings.new" "$settings"
            systemctl restart "$name.service" ||
                fail "the daemon does not start with it: see journalctl -u $name. $settings.before is the file of before"
            echo "The daemon of $login runs with it. $settings.before is the file of before."
            ;;
        *) fail "$usage" ;;
    esac
    exit 0
fi
if [ "$act" = remove ]; then
    [ $# = 0 ] || fail "remove takes a login alone"
    ! has_store as_login "$(dirname "$theirs")" || fail "$theirs holds a store already: move it away first"
    systemctl disable --now "$name.service" "$name-view.service"
    copy_store as_daemon "$data" as_login "$(dirname "$theirs")"
    # Out of the way of a later `install`, which takes the store that the login has by then.
    kept=$data/eidnara.$(date +%Y%m%d%H%M%S)
    as_daemon mv "$data/eidnara" "$kept"
    rm -rf "${units:?}/$name.service" "${units:?}/$name-view.service" "${programs:?}"
    rm -f "${settings:?}" "$settings.new" "$settings.before"
    systemctl daemon-reload
    echo "The store is back at $theirs. $kept still holds it: once you have seen the one, delete the other."
    echo "Left for $login: take host.connection_file out of the settings, and open the harness."
    exit 0
fi
[ "$act" = install ] || fail "$usage"

command -v systemctl >/dev/null || fail "this needs systemd"
digest=$(head -c -1 "$package/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
"$package/payload/bin/eidnara-host" --version >/dev/null || fail "the package's program does not run here"
id "$name" >/dev/null 2>&1 ||
    useradd --system --user-group --no-create-home --home-dir "$data" --shell /usr/sbin/nologin "$name"
systemctl stop "$name.service" "$name-view.service" 2>/dev/null || true
install -d -m 755 "$programs" "$programs/homes" /etc/eidnara
rm -rf "${programs:?}/package"
cp -R "$package" "$programs/package"
chown -R root:root "$programs/package"
install -d -m 700 -o "$name" -g "$name" "$data"
if [ ! -e "$data/eidnara" ] && has_store as_login "$(dirname "$theirs")"; then
    as_login "$programs/package/payload/bin/eidnara-host" status | grep -q '"state":"stopped"' ||
        fail "the daemon of $login runs: let $login close each harness and run 'eidnara daemon stop' first"
    move=yes
fi

# Each folder gets a view of its own, and the daemon sees it where the login has it.
views= binds= homes= umounts= folders= number=0
for folder in "$home" "$@"; do
    folder=$(readlink -f "$folder") && [ -d "$folder" ] || fail "no such folder"
    case $folder in
        / | *[!A-Za-z0-9/._-]*) fail "no folder that this script takes: $folder" ;;
    esac
    number=$((number + 1))
    place=$programs/homes/$number
    install -d -m 755 "$place"
    views="${views}ExecStart=$programs/package/payload/bin/eidnara-host view $folder $place $uid:$gid $(id -u "$name"):$(id -g "$name")
"
    umounts="${umounts}ExecStopPost=-umount $place
"
    binds="${binds}BindReadOnlyPaths=$place:$folder
"
    homes="$homes${homes:+,}\"$folder\""
    folders="$folders $folder"
done

person="{\"uid\":$uid,\"door\":\"$run/eidnara/run\",\"homes\":[$homes]}"
# What was shown ahead of this can have another person in it.
rm -f "$settings.new"
[ -e "$settings" ] || (umask 077 && echo '{"schema":2,"person":{}}' >"$settings")
sed -i "s|\"person\": *{[^}]*}|\"person\":$person|" "$settings"
grep -qF "$person" "$settings" || fail "$settings names no person: give it the member \"person\":$person"

cat >"$units/$name-view.service" <<UNIT
[Unit]
Description=The home of $login as its Eidnara daemon sees it
RequiresMountsFor=$folders
[Service]
Type=oneshot
RemainAfterExit=yes
${views}${umounts}
UNIT
cat >"$units/$name.service" <<UNIT
[Unit]
Description=Eidnara for $login
Requires=$name-view.service
After=$name-view.service
[Service]
Type=forking
User=$name
Group=$name
StateDirectory=$name
StateDirectoryMode=0700
RuntimeDirectory=$name/eidnara/run
RuntimeDirectoryMode=0755
Environment=XDG_DATA_HOME=$data HOME=$home
StandardInput=file:$settings
ExecStart=$programs/package/payload/bin/eidnara-host start --payload-dir $programs/package --payload-manifest-digest $digest
ExecStop=$programs/package/payload/bin/eidnara-host stop
Restart=on-failure
CapabilityBoundingSet=
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=tmpfs
PrivateTmp=yes
InaccessiblePaths=/etc/eidnara
${binds}
[Install]
WantedBy=multi-user.target
UNIT

if [ -n "${move:-}" ]; then
    copy_store as_login "$(dirname "$theirs")" as_daemon "$data" "$person"
    moved="The store of $login was copied to $data. Until $theirs is deleted, with any search-families and search-lifecycle beside it, a command of $login can read it there."
fi
systemctl daemon-reload
systemctl enable --now "$name.service"
echo "The daemon of $login runs as $name."
echo "${moved:-No store was copied: $data has one already, or there is none at $theirs.}"
echo "Left for $login: in ~/.config/eidnara/eidnara.jsonc set host.connection_file to $run/eidnara/run/connection.json."
for group in $(id -nG "$login"); do
    case $group in
        docker | sudo | wheel | admin) echo "$login is in the group $group: where that makes a command of $login root, this setup keeps nothing from it." ;;
    esac
done
