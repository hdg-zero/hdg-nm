#!/usr/bin/env bash
# Lance les tests Wi-Fi avec des radios simulées par le noyau (mac80211_hwsim).
#
#   tests/wifi.sh             dans un conteneur Arch jetable (podman ou docker)
#   tests/wifi.sh --inside    directement, dans un conteneur déjà prêt (CI)
#
# Le conteneur démarre une machine virtuelle dont la racine est sa propre arborescence, en
# lecture seule. Le noyau de l'hôte et sa carte Wi-Fi ne sont jamais touchés, et aucun
# privilège n'est nécessaire. KVM est utilisé s'il est accessible.
set -euo pipefail

cd "$(dirname "$0")/.."

readonly packages=(
  busybox cpio dnsmasq gcc hostapd iproute2 iw kmod linux networkmanager procps-ng
  qemu-system-x86 rust wpa_supplicant
)
readonly success='hdg-nm : tests Wi-Fi réussis'

# Construit un initramfs minimal : les pilotes virtio et 9p, puis bascule sur la racine.
build_initramfs() {
  local kernel=$1 output=$2 root module
  root=$(mktemp -d)
  mkdir -p "$root"/{bin,modules,lower,layer,new}
  cp /usr/bin/busybox "$root/bin/"
  for module in virtio_pci 9pnet_virtio 9p overlay; do
    modprobe --set-version "$kernel" --show-depends "$module"
  done | awk '$1 == "insmod" && !seen[$2]++ { print $2 }' > "$root/list"
  local index=100
  while read -r module; do
    zstd -dqc "$module" > "$root/modules/$index.ko"
    index=$((index + 1))
  done < "$root/list"
  # Le dépôt n'est pas au même endroit dans tous les conteneurs : /src ici, /__w en CI.
  cat > "$root/init" <<INIT
#!/bin/busybox sh
for module in /modules/*.ko; do /bin/busybox insmod "\$module"; done
/bin/busybox mount -t 9p -o trans=virtio,version=9p2000.L,ro,cache=loose,msize=512000 racine /lower
/bin/busybox mount -t tmpfs tmpfs /layer
/bin/busybox mkdir /layer/up /layer/work
/bin/busybox mount -t overlay -o lowerdir=/lower,upperdir=/layer/up,workdir=/layer/work overlay /new
exec /bin/busybox switch_root /new /usr/bin/bash "$PWD/tests/wifi.sh" --vm
INIT
  chmod +x "$root/init"
  (cd "$root" && find . | cpio --quiet -o -H newc) > "$output"
  rm -r "$root"
}

inside() {
  local kernel binary scratch acceleration=tcg cpu=max
  scratch=$(mktemp -d)
  cargo test --locked --test wifi --no-run --message-format=json \
    | sed -n 's/.*"executable":"\([^"]*wifi-[^"]*\)".*/\1/p' > "$scratch/binary"
  binary=$(< "$scratch/binary")
  kernel=$(basename "$(dirname "$(ls /usr/lib/modules/*/vmlinuz)")")
  build_initramfs "$kernel" "$scratch/initramfs"
  [[ -w /dev/kvm ]] && acceleration=kvm cpu=host
  timeout 900 qemu-system-x86_64 \
    -accel "$acceleration" -cpu "$cpu" -smp 2 -m 1024 \
    -display none -serial stdio -monitor none -no-reboot -nic none \
    -kernel "/usr/lib/modules/$kernel/vmlinuz" -initrd "$scratch/initramfs" \
    -append "console=ttyS0 quiet panic=-1 hdg.binary=$binary" \
    -virtfs local,path=/,mount_tag=racine,security_model=none,readonly=on,multidevs=remap \
    < /dev/null | tee "$scratch/log"
  grep -q "$success" "$scratch/log"
}

# Processus 1 de la machine virtuelle.
vm() {
  export PATH=/usr/bin HOME=/root LANG=C.UTF-8
  trap 'sync; echo b > /proc/sysrq-trigger; sleep 5' EXIT
  mount -t proc proc /proc
  mount -t sysfs sysfs /sys
  mount -t devtmpfs devtmpfs /dev
  mount -t tmpfs tmpfs /run
  mount -t tmpfs tmpfs /tmp
  mkdir -p /run/dbus /run/netns /etc/NetworkManager/conf.d
  local binary
  binary=$(sed 's/.*hdg\.binary=\([^ ]*\).*/\1/' /proc/cmdline)

  /usr/lib/systemd/systemd-udevd --daemon
  modprobe mac80211_hwsim radios=3
  udevadm trigger --settle

  # Les deux points d'accès vivent dans leur propre espace réseau, comme deux box.
  local index name security
  for index in 1 2; do
    ip netns add "ap$index"
    iw phy "phy$index" set netns name "ap$index"
    if [[ $index == 1 ]]; then
      name='Café;1' security='wpa_key_mgmt=WPA-PSK'
    else
      name='hdg-wpa3' security=$'wpa_key_mgmt=SAE\nieee80211w=2'
    fi
    printf '%s\n' "interface=wlan$index" driver=nl80211 "ssid=$name" hw_mode=g "channel=$((index * 5))" \
      ieee80211n=1 wpa=2 rsn_pairwise=CCMP "$security" 'wpa_passphrase=correct horse' \
      > "/tmp/ap$index.conf"
    ip netns exec "ap$index" bash -c "
      ip link set lo up
      hostapd -B /tmp/ap$index.conf
      ip address add 192.0.2.1/24 dev wlan$index
      dnsmasq --conf-file=/dev/null --port=0 --interface=wlan$index --bind-interfaces \
        --dhcp-range=192.0.2.50,192.0.2.99 --dhcp-leasefile=/tmp/leases$index"
  done

  printf '%s\n' '[main]' plugins=keyfile dns=none 'no-auto-default=*' \
    > /etc/NetworkManager/conf.d/hdg-nm-test.conf
  dbus-uuidgen --ensure
  dbus-daemon --system --fork
  wpa_supplicant -B -u -s
  NetworkManager
  if "$binary" --ignored --test-threads=1; then
    echo "$success"
  fi
}

case "${1:-}" in
  --inside) inside; exit ;;
  --vm) vm; exit ;;
esac

engine=$(command -v podman || command -v docker) || {
  echo "podman ou docker est requis." >&2
  exit 1
}
devices=()
[[ -w /dev/kvm ]] && devices=(--device /dev/kvm)
"$engine" run --rm "${devices[@]}" \
  --volume "$PWD:/src:ro" --workdir /src \
  --env CARGO_TARGET_DIR=/tmp/target \
  docker.io/library/archlinux:latest \
  bash -c "pacman -Syu --noconfirm --needed --assume-installed initramfs ${packages[*]} && tests/wifi.sh --inside"
