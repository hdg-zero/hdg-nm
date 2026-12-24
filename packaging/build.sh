#!/usr/bin/env bash
# Construit le paquet Arch du dernier commit dans un conteneur, puis l'y installe pour essai.
#
#   packaging/build.sh DOSSIER    écrit DOSSIER/hdg-nm-x86_64.pkg.tar.zst
#
# Le PKGBUILD récupère l'étiquette de la version ; ici, seule la source est remplacée par le
# dépôt local, pour vérifier un paquet avant de publier.
set -euo pipefail

readonly package=hdg-nm-x86_64.pkg.tar.zst

inside() {
  # Arch ne prend pas en charge les mises à jour partielles : tout est mis à jour.
  # Les dépendances du paquet viennent du PKGBUILD : leur nom est vérifié au passage.
  local dependencies
  # shellcheck disable=SC1091,SC2154
  dependencies=$(source /depot/packaging/PKGBUILD && printf '%s\n' "${depends[@]}")
  # shellcheck disable=SC2086  # un nom de paquet par mot
  pacman -Syu --noconfirm --needed base-devel cargo git $dependencies
  # makepkg refuse de tourner en root.
  useradd --create-home constructeur
  git config --system --add safe.directory '*'
  local work=/home/constructeur/paquet version
  mkdir "$work"
  sed 's|^source=.*|source=("hdg-nm::git+file:///depot")|' /depot/packaging/PKGBUILD > "$work/PKGBUILD"
  chown -R constructeur "$work"
  SOURCE_DATE_EPOCH=$(git -C /depot log -1 --format=%ct)
  export SOURCE_DATE_EPOCH
  (cd "$work" && runuser -u constructeur -- env HOME=/home/constructeur makepkg --noconfirm)

  pacman -U --noconfirm "$work"/hdg-nm-*.pkg.tar.zst
  version=$(sed -n 's/^pkgver=//p' "$work/PKGBUILD")
  [[ "$(hdg-nm --version)" == "hdg-nm $version" ]]
  [[ -f /usr/share/hdg-nm/ui/shell.qml && -f /usr/share/applications/hdg-nm.desktop ]]
  install -m644 "$work"/hdg-nm-*.pkg.tar.zst "/sortie/$package"
}

if [[ "${1:-}" == --inside ]]; then
  inside
  exit
fi

output=${1:?usage : packaging/build.sh DOSSIER}
mkdir -p "$output"
output=$(realpath "$output")
cd "$(dirname "$0")/.."
engine=$(command -v docker || command -v podman) || {
  echo "podman ou docker est requis." >&2
  exit 1
}
"$engine" run --rm --volume "$PWD:/depot:ro" --volume "$output:/sortie" \
  docker.io/library/archlinux:latest bash /depot/packaging/build.sh --inside
