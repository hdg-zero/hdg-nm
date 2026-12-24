#!/usr/bin/env bash
# Photographie la fenêtre avec le réseau fictif, dans un compositeur sans écran.
#
#   tests/ui/capture.sh DOSSIER [NOM[:TOUCHES]...]
#
# TOUCHES : suite de touches séparées par des virgules, au format de wtype (Down,Return). Une
# touche précédée de « ^ » est combinée à Ctrl, « + » à Maj ; « =texte » saisit un texte.
# Sans NOM, photographie chaque page, après avoir vérifié que la fenêtre s'ouvre, reste unique
# et se ferme sans laisser de processus.
# SIZE donne les dimensions de la fenêtre (1040x700 par défaut).
# Demande sway, grim, wtype, quickshell et le programme compilé (HDG_NM, target/debug par défaut).
# Échoue si l'interface signale une erreur.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
out="${1:?dossier de sortie}"
shift
complete=
[ $# -gt 0 ] || complete=1
[ $# -gt 0 ] || set -- \
    liste \
    detail:Down,Return \
    mot-de-passe:Down,Down,Down,Down,space \
    editeur:2,Down,Return,e \
    partage:Down,Return,p \
    ajout:^n \
    vpn:3 \
    appareils:4
mkdir -p "$out"
IFS=x read -r width height <<<"${SIZE:-1040x700}"

export HDG_NM_PROGRAM="${HDG_NM:-$here/target/debug/hdg-nm}" HDG_NM_DEMO="${HDG_NM_DEMO-1}"
export XDG_RUNTIME_DIR; XDG_RUNTIME_DIR="$(mktemp -d)"
export WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1
export LIBGL_ALWAYS_SOFTWARE=1 LC_ALL="${LC_ALL:-C.UTF-8}"
trap 'kill $(jobs -p) 2>/dev/null || true; rm -rf "$XDG_RUNTIME_DIR"' EXIT

cat >"$XDG_RUNTIME_DIR/config" <<CONF
output HEADLESS-1 resolution 2160x1480 scale 2
default_border none
for_window [app_id="hdg-nm"] floating enable, resize set $width $height, move position 20 20
CONF
# Le paquet donne à sway une capacité que les conteneurs refusent ; une copie ne l'a pas.
cp "$(command -v sway)" "$XDG_RUNTIME_DIR/sway"
"$XDG_RUNTIME_DIR/sway" -c "$XDG_RUNTIME_DIR/config" >"$out/sway.log" 2>&1 &
for _ in $(seq 100); do
    WAYLAND_DISPLAY="$(cd "$XDG_RUNTIME_DIR" && find . -maxdepth 1 -name "wayland-?" -printf "%f" -quit)"
    [ -n "$WAYLAND_DISPLAY" ] && break
    sleep 0.1
done
export WAYLAND_DISPLAY

check_launch() {
    HDG_NM_UI="$here/ui" "$HDG_NM_PROGRAM" ui --demo >"$out/lancement.log" 2>&1 & ui=$!
    sleep "${SETTLE:-3}"
    HDG_NM_UI="$here/ui" "$HDG_NM_PROGRAM" ui
    [ "$(pgrep -fc "$HDG_NM_PROGRAM bridge")" = 1 ]
    HDG_NM_UI="$here/ui" "$HDG_NM_PROGRAM" ui --toggle
    wait "$ui"
    sleep 0.5
    if pgrep -f "$HDG_NM_PROGRAM bridge"; then
        echo "La fenêtre fermée laisse un processus." >&2
        exit 1
    fi
}
[ -z "$complete" ] || check_launch

failed=0
for shot in "$@"; do
    name="${shot%%:*}" keys="${shot#"$name"}" keys="${keys#:}"
    quickshell --path "$here/ui" --no-color >"$out/$name.log" 2>&1 & ui=$!
    sleep "${SETTLE:-3}"
    typing=
    if [ -n "$keys" ]; then
        IFS=, read -ra list <<<"$keys"
        # Un seul appel : chaque lancement de wtype crée un clavier, dont le départ retire le focus.
        arguments=(-s 300)
        for key in "${list[@]}"; do
            case "$key" in
                ^*) arguments+=(-M ctrl -k "${key#^}" -m ctrl) ;;
                +*) arguments+=(-M shift -k "${key#+}" -m shift) ;;
                =*) arguments+=("${key#=}") ;;
                *) arguments+=(-k "$key") ;;
            esac
            arguments+=(-s 350)
        done
        arguments+=(-s 2500)
        wtype "${arguments[@]}" & typing=$!
        sleep "$(awk "BEGIN { print 1.6 + ${#list[@]} * 0.36 }")"
    fi
    grim -g "20,20 ${width}x$height" "$out/$name.png"
    [ -z "$typing" ] || wait "$typing"
    kill "$ui" 2>/dev/null || true
    wait "$ui" 2>/dev/null || true
    if grep -m 5 -E "ERROR|TypeError|ReferenceError|Unable to assign|Binding loop|Cannot" "$out/$name.log"; then
        echo "$name : l'interface signale une erreur" >&2
        failed=1
    fi
done
exit "$failed"
