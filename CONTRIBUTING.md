# Contribuer

## Mise en place

Rust 1.89 ou plus récent suffit pour l'essentiel. `podman` ou `docker` sert aux tests d'intégration.

```sh
cargo run -- --demo                  # interface avec un réseau fictif
cargo test                           # tests unitaires et d'interface
cargo clippy --workspace --all-targets
tests/integration.sh                 # contre un vrai NetworkManager, en conteneur
tests/wifi.sh                        # Wi-Fi simulé, en machine virtuelle
```

Les deux derniers scripts ne touchent pas au réseau de la machine.

## Fichiers générés

| Commande | Résultat |
|:---|:---|
| `cargo run --example assets -- captures docs/captures` | Captures SVG ; à relancer après un changement visuel |
| `INSTA_UPDATE=always cargo test --test interface` | Rendus de référence, à relire avant de les valider |
| `web/build.sh` | Site complet dans `dist/site` (cible `wasm32-unknown-unknown` et `wasm-bindgen` requis) |

## Règles

- Le cœur (`app`, `ui`, `model`, `demo`) ne fait aucune entrée-sortie.
- Un raccourci s'ajoute dans `src/app/keymap.rs` : le pied de page, l'aide et le site suivent.
- Un défaut corrigé s'accompagne d'un test qui l'aurait détecté.
- Interface, commentaires et documentation sont en français.
- Messages de commit au format [Conventional Commits](https://www.conventionalcommits.org/fr/) ; un changement visible par l'utilisateur est noté dans [CHANGELOG.md](CHANGELOG.md).
- Aucune donnée réelle (SSID, adresses, clés) dans les tests et les captures : utiliser les plages de documentation.

## CI

| Flux | Déclenchement | Contenu |
|:---|:---|:---|
| `ci.yml` | PR et `main`, hors documentation seule | Format, clippy, tests, captures, scripts |
| `integration.yml` | PR et `main`, si le client D-Bus ou ses tests changent | NetworkManager réel, Wi-Fi simulé |
| `site.yml` | `main`, si le site ou l'interface change | Publication sur GitHub Pages |
| `release.yml` | étiquette `v*` | Binaire statique, somme de contrôle, attestation |

Un nouveau commit annule l'exécution précédente de la même branche. Seule `main` écrit dans le cache, partagé par les PR.

## Publier une version

1. Mettre à jour `version` dans `Cargo.toml` et dater la section du CHANGELOG.
2. Fusionner, puis étiqueter : `git tag v0.1.0 && git push origin v0.1.0`.
