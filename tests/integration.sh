#!/usr/bin/env bash
# Lance les tests d'intégration contre un véritable NetworkManager.
#
#   tests/integration.sh             dans un conteneur Arch jetable (podman ou docker)
#   tests/integration.sh --inside    directement, dans un conteneur déjà prêt (CI)
#
# Le mode --inside démarre D-Bus et NetworkManager et modifie le réseau : il refuse de
# tourner ailleurs que dans un conteneur.
set -euo pipefail

cd "$(dirname "$0")/.."

readonly packages=(gcc rust networkmanager iproute2 procps-ng)

inside() {
  if [[ ! -e /.dockerenv && ! -e /run/.containerenv ]]; then
    echo "Refus : --inside ne se lance que dans un conteneur jetable." >&2
    exit 1
  fi
  mkdir -p /run/dbus /etc/NetworkManager/conf.d
  # Seule l'interface de test est gérée. NetworkManager se passe d'udev parce que /sys est
  # en lecture seule, comme dans tout conteneur non privilégié.
  cat > /etc/NetworkManager/conf.d/hdg-nm-test.conf <<'CONF'
[main]
plugins=keyfile
dns=none
no-auto-default=*

[keyfile]
unmanaged-devices=except:interface-name:hdgt0
CONF
  ip link show hdgt0 > /dev/null 2>&1 || ip link add hdgt0 type veth peer name hdgt1
  ip link set hdgt1 up
  dbus-uuidgen --ensure
  pgrep -x dbus-daemon > /dev/null || { rm -f /run/dbus/pid; dbus-daemon --system --fork; }
  pgrep -x NetworkManager > /dev/null || NetworkManager
  cargo test --locked --test network_manager -- --ignored --test-threads=1 "$@"
}

if [[ "${1:-}" == --inside ]]; then
  shift
  inside "$@"
  exit
fi

engine=$(command -v podman || command -v docker) || {
  echo "podman ou docker est requis." >&2
  exit 1
}
"$engine" run --rm --cap-add NET_ADMIN \
  --volume "$PWD:/src:ro" --workdir /src \
  --env CARGO_TARGET_DIR=/tmp/target \
  docker.io/library/archlinux:latest \
  bash -c "pacman -Syu --noconfirm --needed ${packages[*]} && tests/integration.sh --inside"
