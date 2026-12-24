<div align="center">

# hdg-nm

**NetworkManager en mode texte : une alternative à `nmtui`, rapide et agréable, pour Arch Linux.**

[![CI](https://github.com/hdg-zero/hdg-nm/actions/workflows/ci.yml/badge.svg)](https://github.com/hdg-zero/hdg-nm/actions/workflows/ci.yml)
[![Arch Linux](https://img.shields.io/badge/Arch_Linux-testé-8297a6?style=flat-square&logo=archlinux&logoColor=white)](https://archlinux.org)
[![Rust](https://img.shields.io/badge/Rust-1.89%2B-8297a6?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Licence MIT](https://img.shields.io/badge/licence-MIT-8297a6?style=flat-square)](LICENSE)

![Vue Wi-Fi : réseaux à portée, connexion active et débit en direct](docs/captures/wifi.svg)

**[Essayer dans le navigateur](https://hdg-zero.github.io/hdg-nm/)** · [Utilisation](docs/utilisation.md) · [Architecture](docs/architecture.md) · [Contribuer](CONTRIBUTING.md)

</div>

## Ce que fait hdg-nm

- **Wi-Fi** : réseaux triés et regroupés par nom, connexion en deux touches, WPA2, WPA3, OWE et 802.1X. Un mot de passe refusé est redemandé aussitôt, sans laisser de profil inutile en cas d'abandon.
- **Profils** : Ethernet, Wi-Fi et VLAN, avec adresses, DNS, routes et priorité, vérifiés à la saisie. Les réglages que l'éditeur n'affiche pas sont conservés.
- **WireGuard et VPN** : import des fichiers `wg-quick`, activation des VPN déjà configurés.
- **Partage** : code QR d'un réseau enregistré, lisible par un téléphone.
- **Suivi en direct** : étapes de connexion, adresses, débit, accès à Internet.
- **Clavier et souris**, chiffres AZERTY compris, dès 40 colonnes. La palette est celle de [hdg-hyprland](https://github.com/hdg-zero/hdg-hyprland).

Le programme occupe 4,7 Mo de mémoire, contre 11,2 Mo pour nmtui, et ne réveille pas le processeur au repos. Une connexion active ajoute une lecture des compteurs du noyau par seconde.

<sub>Mesures dans un conteneur Arch Linux avec NetworkManager 1.58.1.</sub>

## Installer

```sh
curl -LO https://github.com/hdg-zero/hdg-nm/releases/latest/download/hdg-nm-x86_64.pkg.tar.zst
sudo pacman -U hdg-nm-x86_64.pkg.tar.zst
```

Le paquet contient le programme, la page de manuel et les complétions bash, zsh et fish. La même commande installe les versions suivantes.

<details>
<summary>Vérifier l'origine du paquet, ou installer autrement</summary>

Chaque fichier publié a une attestation qui le relie au commit et au flux qui l'ont produit :

```sh
gh attestation verify hdg-nm-x86_64.pkg.tar.zst --repo hdg-zero/hdg-nm
```

| Autre méthode | Commande |
|:---|:---|
| Compiler le paquet | `makepkg -si` dans le dossier `packaging` |
| Compiler la branche principale | `cargo install --locked --git https://github.com/hdg-zero/hdg-nm hdg-nm` |
| Binaire statique, toute distribution x86_64 | archive `.tar.gz` de la [dernière version](https://github.com/hdg-zero/hdg-nm/releases/latest) |

</details>

NetworkManager doit être actif (`systemctl enable --now NetworkManager`). Les icônes demandent une [Nerd Font](https://www.nerdfonts.com) ; `hdg-nm --simple` s'en passe.

## Démarrer

```sh
hdg-nm                     # vue Wi-Fi
hdg-nm --vue connexions    # directement sur les profils
hdg-nm --demo              # réseau fictif, rien n'est modifié
```

| Touche | Action | Touche | Action |
|:---:|:---|:---:|:---|
| <kbd>⏎</kbd> | Connecter ou déconnecter | <kbd>p</kbd> | Partager par code QR |
| <kbd>r</kbd> | Rechercher les réseaux | <kbd>w</kbd> | Allumer ou éteindre le Wi-Fi |
| <kbd>n</kbd> | Nouveau profil | <kbd>/</kbd> | Filtrer |
| <kbd>e</kbd> | Modifier | <kbd>?</kbd> | Tous les raccourcis |

## Fonctionnement

```mermaid
flowchart LR
  T[Terminal] -- touches --> A[État]
  A --> R[Rendu] -- image --> T
  A -- commandes --> C[Client D-Bus]
  C -- instantanés --> A
  C <--> NM[(NetworkManager)]
  NM -- mot de passe requis --> G[Agent de secrets] --> A
```

L'état et le rendu ne font aucune entrée-sortie. Ils se testent sans réseau et s'exécutent tels quels dans la [démonstration en ligne](https://hdg-zero.github.io/hdg-nm/). Le détail est dans [docs/architecture.md](docs/architecture.md).

## Limites

- Les ponts et agrégats s'affichent et s'activent, mais ne se créent pas ici.
- Les certificats clients (EAP-TLS) se configurent avec `nmcli`.
- WEP n'est pas pris en charge.
- Les tests portent sur NetworkManager 1.58.1 ; les versions antérieures n'ont pas été essayées.

## Licence

[MIT](LICENSE). La police de la démonstration, JetBrains Mono Nerd Font, est sous [OFL](docs/site/polices/OFL.txt).
