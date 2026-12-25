# Changelog

Le format est basé sur [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et le projet suit le [versionnage sémantique](https://semver.org/lang/fr/).

## [Unreleased]

## [0.3.0] - 2026-12-25

### Modifié
- Fenêtre épurée : plus de panneaux bordés, de filets, de jauges, de compteurs ni de bandeau. Les lignes ne gardent que le nom, la protection et la bande ; le reste est dans le détail.
- Le bouton d'une ligne au repos apparaît au survol ou au clavier. La recherche, l'ajout et l'interrupteur du Wi-Fi sont en haut de la vue.
- Les versions de hdg-nm et de NetworkManager sont dans la vue Appareils.

### Corrigé
- Les messages et la recherche restaient affichés, et le débit figé, si l'horloge reculait en se synchronisant à la connexion.
- Une annulation de mot de passe pouvait masquer un échec sans rapport survenu plus tard.
- Le profil d'une première connexion qui échouait aussitôt pouvait rester enregistré.
- Un tunnel WireGuard complet écrit en deux moitiés (`0.0.0.0/1, 128.0.0.0/1`) laissait des requêtes DNS sortir du tunnel.
- Un fichier WireGuard commençant par une marque d'ordre des octets était refusé.
- Un réseau dont le nom n'est pas du texte donnait un code QR inutilisable ; il n'est plus proposé au partage.

### Sécurité
- Un autre processus de la machine pouvait faire afficher un faux échec de connexion : seuls les signaux de NetworkManager sont désormais acceptés.
- Un mot de passe validé à l'instant où une autre question remplaçait la première lui était transmis.
- Les mots de passe ne restent plus dans la fenêtre après la fermeture d'une question, ni dans une image mémoire en cas de plantage.
- Un nom de réseau ne peut plus en imiter un autre avec des marques de sens de lecture.

## [0.2.0] - 2026-12-24

### Ajouté
- Fenêtre graphique, `hdg-nm ui` ou *hdg-nm* dans le menu, dans le style de hdg-disk : vues Wi-Fi, Filaire, VPN et Appareils, détail avec débit en direct, éditeur de profil, partage par code QR et nom de la machine.
- `hdg-nm ui --toggle` pour un raccourci clavier, `--demo` pour un essai sans toucher au réseau.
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

[Unreleased]: https://github.com/hdg-zero/hdg-nm/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/hdg-zero/hdg-nm/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/hdg-zero/hdg-nm/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/hdg-zero/hdg-nm/releases/tag/v0.1.0
