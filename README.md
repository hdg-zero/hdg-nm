<div align="center">

<img src="data/hdg-nm.svg" alt="Icône de hdg-nm" width="96">

# hdg-nm

**NetworkManager en fenêtre et en mode texte : une alternative à `nmtui`, rapide et agréable, pour Arch Linux.**

[![CI](https://github.com/hdg-zero/hdg-nm/actions/workflows/ci.yml/badge.svg)](https://github.com/hdg-zero/hdg-nm/actions/workflows/ci.yml)
[![Arch Linux](https://img.shields.io/badge/Arch_Linux-testé-8297a6?style=flat-square&logo=archlinux&logoColor=white)](https://archlinux.org)
[![Rust](https://img.shields.io/badge/Rust-1.89%2B-8297a6?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Licence MIT](https://img.shields.io/badge/licence-MIT-8297a6?style=flat-square)](LICENSE)

<img src="docs/captures/fenetre-liste.webp" width="100%" alt="Fenêtre, vue Wi-Fi : connexion active, réseaux connus et réseaux à proximité">

<img src="docs/captures/fenetre-detail.webp" width="49%" alt="Page d'un réseau : débit en direct, adresses et signal"> <img src="docs/captures/fenetre-mot-de-passe.webp" width="49%" alt="Saisie du mot de passe d'un nouveau réseau">

**[Essayer le mode texte dans le navigateur](https://hdg-zero.github.io/hdg-nm/)** · [Utilisation](docs/utilisation.md) · [Architecture](docs/architecture.md) · [Contribuer](CONTRIBUTING.md)

</div>

## Une fenêtre et un mode texte

| | Ouvrir | Pour |
|:---|:---|:---|
| **Fenêtre** | `hdg-nm ui`, ou *hdg-nm* dans le menu | Le bureau. Interface sans contour ni ornement, avec la palette et la famille d'icônes de [hdg-disk](https://github.com/hdg-zero/hdg-disk) |
| **Mode texte** | `hdg-nm` | Un terminal, une console, une session distante |

Les deux appliquent les mêmes règles et font la même chose.

![Mode texte, vue Wi-Fi : réseaux à portée, connexion active et débit en direct](docs/captures/wifi.svg)

## Ce que fait hdg-nm

- **Wi-Fi** : réseaux triés et regroupés par nom, connexion en deux touches, WPA2, WPA3, OWE et 802.1X. Un mot de passe refusé est redemandé aussitôt, sans laisser de profil inutile en cas d'abandon.
- **Profils** : Ethernet, Wi-Fi et VLAN, avec adresses, DNS, routes et priorité, vérifiés à la saisie. Les réglages que l'éditeur n'affiche pas sont conservés.
- **WireGuard et VPN** : import des fichiers `wg-quick`, activation des VPN déjà configurés.
- **Partage** : code QR d'un réseau enregistré, lisible par un téléphone.
- **Suivi en direct** : étapes de connexion, adresses, débit, accès à Internet.
- **Clavier et souris** dans les deux interfaces. Le mode texte tient dans 40 colonnes. La palette est celle de [hdg-hyprland](https://github.com/hdg-zero/hdg-hyprland).

Le mode texte occupe 4,7 Mo de mémoire, contre 11,2 Mo pour nmtui. La fenêtre repose sur Quickshell et s'arrête entièrement à sa fermeture : aucun service ne reste. Au repos, rien ne réveille le processeur ; une connexion active ajoute une lecture des compteurs du noyau par seconde.

<sub>Mesures dans un conteneur Arch Linux avec NetworkManager 1.58.1.</sub>

## Installer

```sh
curl -LO https://github.com/hdg-zero/hdg-nm/releases/latest/download/hdg-nm-x86_64.pkg.tar.zst
sudo pacman -U hdg-nm-x86_64.pkg.tar.zst
```

Le paquet contient les deux interfaces, l'entrée de menu, la page de manuel et les complétions bash, zsh et fish. Quickshell et les polices sont installés avec lui. La même commande installe les versions suivantes.

<details>
<summary>Vérifier l'origine du paquet, ou installer autrement</summary>

Chaque fichier publié a une attestation qui le relie au commit et au flux qui l'ont produit :

```sh
gh attestation verify hdg-nm-x86_64.pkg.tar.zst --repo hdg-zero/hdg-nm
```

| Autre méthode | Commande |
|:---|:---|
| Compiler le paquet | `makepkg -si` dans le dossier `packaging` |
| Compiler la branche principale, mode texte seul | `cargo install --locked --git https://github.com/hdg-zero/hdg-nm hdg-nm` |
| Binaire statique, mode texte seul, toute distribution x86_64 | archive `.tar.gz` de la [dernière version](https://github.com/hdg-zero/hdg-nm/releases/latest) |

</details>

NetworkManager doit être actif (`systemctl enable --now NetworkManager`). Dans un terminal, les icônes demandent une [Nerd Font](https://www.nerdfonts.com) ; `hdg-nm --simple` s'en passe.

## Démarrer

```sh
hdg-nm ui                  # fenêtre
hdg-nm ui --toggle         # l'ouvre ou la ferme, pour un raccourci clavier
hdg-nm                     # mode texte, vue Wi-Fi
hdg-nm --vue connexions    # directement sur les profils
hdg-nm ui --demo           # réseau fictif, rien n'est modifié
```

Dans la fenêtre, <kbd>1</kbd> à <kbd>4</kbd> changent de vue, <kbd>↓</kbd> entre dans la liste, <kbd>Espace</kbd> connecte ou déconnecte, <kbd>⏎</kbd> ouvre le détail et <kbd>Échap</kbd> revient en arrière. Dans le mode texte :

| Touche | Action | Touche | Action |
|:---:|:---|:---:|:---|
| <kbd>⏎</kbd> | Connecter ou déconnecter | <kbd>p</kbd> | Partager par code QR |
| <kbd>r</kbd> | Rechercher les réseaux | <kbd>w</kbd> | Allumer ou éteindre le Wi-Fi |
| <kbd>n</kbd> | Nouveau profil | <kbd>/</kbd> | Filtrer |
| <kbd>e</kbd> | Modifier | <kbd>?</kbd> | Tous les raccourcis |

## Fonctionnement

```mermaid
flowchart LR
  F[Fenêtre QML] <-- demandes, état en JSON --> A[État]
  T[Terminal] -- touches --> A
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
