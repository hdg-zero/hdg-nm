# Contribuer

## Mise en place

Rust 1.89 ou plus récent suffit pour l'essentiel. `podman` ou `docker` sert aux tests d'intégration.

```sh
cargo run -- --demo                  # mode texte avec un réseau fictif
HDG_NM_UI=ui cargo run -- ui --demo  # fenêtre avec un réseau fictif ; se recharge à chaque sauvegarde
cargo test                           # tests unitaires et d'interface
cargo clippy --workspace --all-targets
tests/integration.sh                 # contre un vrai NetworkManager, en conteneur
tests/wifi.sh                        # Wi-Fi simulé, en machine virtuelle
scripts/qmllint.sh                   # contrôle statique du QML (Arch, avec quickshell)
tests/ui/capture.sh /tmp/captures    # ouvre et photographie chaque page de la fenêtre
```

Aucun de ces scripts ne touche au réseau de la machine.

## Fichiers générés

| Commande | Résultat |
|:---|:---|
| `cargo run --example assets -- captures docs/captures` | Captures SVG ; à relancer après un changement visuel |
| `tests/ui/capture.sh DOSSIER`, puis `cwebp -q 88` | Captures `docs/captures/fenetre-*.webp`, à relancer après un changement visuel |
| `INSTA_UPDATE=always cargo test --test interface --test gui` | Rendus de référence, à relire avant de les valider |
| `web/build.sh` | Site complet dans `dist/site` (cible `wasm32-unknown-unknown` et `wasm-bindgen` requis) |

## Règles

- Le cœur (`app`, `ui`, `model`, `demo`) ne fait aucune entrée-sortie.
- Une règle s'écrit dans `App`, jamais dans le QML : les deux interfaces en profitent et elle se teste sans écran.
- `ui/theme/Theme.qml` garde les valeurs de `theme.rs` de hdg-disk ; un changement se fait dans les deux dépôts. `data/hdg-nm.svg` sert au menu, au README et au site ; `ui/components/Logo.qml` en reprend le dessin.
- Un raccourci du mode texte s'ajoute dans `src/app/keymap.rs` : le pied de page, l'aide et le site suivent.
- Un défaut corrigé s'accompagne d'un test qui l'aurait détecté.
- Interface, commentaires et documentation sont en français.
- Messages de commit au format [Conventional Commits](https://www.conventionalcommits.org/fr/) ; un changement visible par l'utilisateur est noté dans [CHANGELOG.md](CHANGELOG.md).
- Aucune donnée réelle (SSID, adresses, clés) dans les tests et les captures : utiliser les plages de documentation.

## CI

| Flux | Déclenchement | Contenu |
|:---|:---|:---|
| `ci.yml` | PR et `main`, hors documentation seule | Format, clippy, tests, captures, scripts |
| `integration.yml` | PR et `main`, si le client D-Bus ou ses tests changent | NetworkManager réel, Wi-Fi simulé |
| `fenetre.yml` | PR et `main`, si la fenêtre change | qmllint, entrée de menu, ouverture de chaque page |
| `site.yml` | `main`, si le site ou l'interface change | Publication sur GitHub Pages |
| `release.yml` | étiquette `v*` | Paquet Arch, binaire statique, sommes de contrôle, attestations |

Un nouveau commit annule l'exécution précédente de la même branche. Seule `main` écrit dans le cache, partagé par les PR.

## Publier une version

1. Mettre à jour `version` dans `Cargo.toml` et `pkgver` dans `packaging/PKGBUILD`, puis dater la section du CHANGELOG. Le flux refuse une étiquette qui ne correspond pas aux trois.
2. Essayer le paquet : `packaging/build.sh dist` le construit et l'installe dans un conteneur Arch, à partir du dernier commit.
3. Fusionner, puis étiqueter `main` : `git tag v0.2.0 && git push origin v0.2.0`.
