# Changelog

Le format est basé sur [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et le projet suit le [versionnage sémantique](https://semver.org/lang/fr/).

## [Unreleased]

## [0.2.0] - 2026-12-24

### Ajouté
- Fenêtre graphique, `hdg-nm ui` ou *Réseau* dans le menu, dans le style de hdg-bluetooth : liste des connexions, détail avec débit en direct, éditeur de profil, partage par code QR, appareils et nom de la machine.
- `hdg-nm ui --toggle` pour un raccourci clavier, `--demo` pour un essai sans toucher au réseau, `HDG_NM_OPAQUE=1` pour un fond plein.
- Import d'un fichier WireGuard par glisser-déposer.
- Icône et entrée de menu.

### Modifié
- Le paquet Arch dépend de Quickshell, d'Inter et de JetBrains Mono Nerd Font. L'archive du binaire statique reste limitée au mode texte.

## [0.1.0] - 2026-12-24

### Ajouté
- Vues Wi-Fi, Connexions et Appareils, au clavier et à la souris, à partir de 40 colonnes sur 10 lignes.
- Connexion aux réseaux ouverts, OWE, WPA2, WPA3 et 802.1X (PEAP, TTLS), réseaux masqués compris.
- Agent de secrets : un mot de passe absent ou refusé est demandé dans l'interface.
- Éditeur de profils Ethernet, Wi-Fi et VLAN : adresses, passerelle, DNS, routes, priorité, MTU, adresse MAC.
- Import des fichiers WireGuard `wg-quick`.
- Partage d'un réseau Wi-Fi par code QR.
- Débit en direct, état de l'accès à Internet, nom de la machine.
- Mode `--demo`, et la même démonstration dans le navigateur.
- Paquet Arch prêt à installer, page de manuel et complétions bash, zsh et fish.

[Unreleased]: https://github.com/hdg-zero/hdg-nm/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/hdg-zero/hdg-nm/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/hdg-zero/hdg-nm/releases/tag/v0.1.0
