# Utilisation

Pour apprendre en manipulant sans rien modifier : `hdg-nm ui --demo` pour la fenêtre, `hdg-nm --demo` ou la [démonstration en ligne](https://hdg-zero.github.io/hdg-nm/) pour le mode texte.

- [La fenêtre](#la-fenêtre)
- [Les trois vues du mode texte](#les-trois-vues-du-mode-texte)
- [Se connecter à un réseau](#se-connecter-à-un-réseau)
- [Modifier un profil](#modifier-un-profil)
- [Importer un tunnel WireGuard](#importer-un-tunnel-wireguard)
- [Remplacer nmtui](#remplacer-nmtui)
- [Hyprland](#hyprland)
- [Dépannage](#dépannage)

## La fenêtre

`hdg-nm ui` l'ouvre, ou la ramène au premier plan si elle l'est déjà. `hdg-nm ui --toggle` l'ouvre ou la ferme.

<img src="captures/fenetre-liste.webp" width="49%" alt="Vue Wi-Fi"> <img src="captures/fenetre-appareils.webp" width="49%" alt="Vue Appareils">
<img src="captures/fenetre-detail.webp" width="49%" alt="Page d'un réseau"> <img src="captures/fenetre-editeur.webp" width="49%" alt="Éditeur de profil">

```mermaid
flowchart LR
  V[Vues<br>Wi-Fi, Filaire, VPN, Appareils] -- clic sur une ligne --> D[Détail<br>débit, adresses, réglages]
  V -- "+" --> N[Nouveau profil] --> E[Éditeur]
  D -- Modifier --> E
  D -- Partager --> Q[Code QR]
```

| Touche | Action |
|:---:|:---|
| <kbd>1</kbd> à <kbd>4</kbd> | Changer de vue, dans l'ordre de la barre latérale |
| <kbd>↓</kbd> <kbd>↑</kbd> <kbd>Tab</kbd> | Parcourir |
| <kbd>Espace</kbd> | Connecter ou déconnecter la ligne |
| <kbd>⏎</kbd> | Ouvrir le détail, activer un bouton, valider une saisie |
| <kbd>e</kbd> <kbd>p</kbd> | Modifier, partager, dans le détail |
| <kbd>F5</kbd> ou <kbd>Ctrl</kbd>+<kbd>R</kbd> | Rechercher les réseaux |
| <kbd>Ctrl</kbd>+<kbd>N</kbd> | Ajouter un profil |
| <kbd>Ctrl</kbd>+<kbd>S</kbd> | Enregistrer, dans l'éditeur |
| <kbd>Échap</kbd> | Revenir en arrière, puis fermer |

- Le bouton **Connecter** d'une ligne apparaît au survol ou quand le clavier l'atteint. Un clic ailleurs sur la ligne ouvre son détail.
- En haut à droite de la vue Wi-Fi : la recherche, l'ajout d'un profil et l'interrupteur du Wi-Fi. Une infobulle nomme chaque icône et son raccourci.
- Les réseaux enregistrés hors de portée et les interfaces créées par d'autres programmes (conteneurs, machines virtuelles) sont repliés en bas de leur vue.
- Un clic sur une information du détail la copie.
- Un fichier WireGuard `.conf` glissé sur la fenêtre est importé.
- Sous 760 pixels de large, la barre latérale se réduit à ses icônes : la fenêtre convient aussi à une demi-colonne.

La suite de ce guide donne les touches du mode texte ; les mêmes actions sont dans les boutons de la fenêtre.

## Les trois vues du mode texte

| Vue | Contenu | <kbd>⏎</kbd> |
|:---|:---|:---|
| **1 Wi-Fi** | Réseaux à portée : l'actif, puis les connus, puis par signal | Rejoint ou quitte le réseau |
| **2 Connexions** | Tous les profils enregistrés, VPN compris | Active ou désactive le profil |
| **3 Appareils** | Cartes et interfaces, avec adresses et débit | Active le profil le plus récent qui convient |

<kbd>?</kbd> affiche tous les raccourcis de la vue. Un clic sélectionne, un double clic active ; les onglets et le pied de page sont cliquables.

## Se connecter à un réseau

```mermaid
flowchart TD
  E([⏎ sur un réseau]) --> K{Déjà enregistré ?}
  K -- oui --> C[Connexion]
  K -- non --> S{Protection}
  S -- ouvert, OWE --> C
  S -- WPA2, WPA3 --> P[Saisie du mot de passe] --> C
  S -- 802.1X --> D[Éditeur : identifiant, méthode EAP] --> C
  C --> R{Résultat}
  R -- réussi --> G([Profil conservé])
  R -- mot de passe refusé --> P2[Nouvelle saisie]
  P2 -- corrigé --> C
  P2 -- Échap --> X([Profil supprimé s'il venait d'être créé])
```

**Réseau masqué** : <kbd>n</kbd>, puis *Wi-Fi*. L'option *Réseau masqué* est déjà activée.

**Partager** : <kbd>p</kbd> affiche un code QR lisible par Android et iOS ; <kbd>r</kbd> y révèle le mot de passe.

![Partage par code QR](captures/partage.svg)

## Modifier un profil

<kbd>e</kbd> ouvre l'éditeur sur le profil de la ligne. <kbd>Tab</kbd> change de champ, <kbd>←</kbd> et <kbd>→</kbd> changent un choix, <kbd>Ctrl</kbd>+<kbd>S</kbd> enregistre. Chaque champ a son explication en bas de la fenêtre, et une valeur incorrecte est signalée sur place.

![Éditeur de profil](captures/editeur.svg)

| Champ | Format | Exemple |
|:---|:---|:---|
| Adresses | `adresse/préfixe`, séparées par des virgules | `192.0.2.10/24, 192.0.2.11/24` |
| Serveurs DNS | adresses séparées par des virgules | `9.9.9.9, 149.112.112.112` |
| Routes | `destination/préfixe [passerelle] [métrique]` | `198.51.100.0/24 192.0.2.254 50` |
| Priorité | −999 à 999, la plus haute d'abord | `10` |
| Adresse MAC | adresse, ou `random`, `stable`, `permanent`, `preserve` | `random` |

- Un mot de passe laissé vide reste inchangé.
- Si le profil est actif, hdg-nm propose de le reconnecter : les changements ne s'appliquent qu'à ce moment.
- Les réglages absents de l'éditeur, posés par exemple avec `nmcli`, sont conservés.

## Importer un tunnel WireGuard

<kbd>n</kbd>, *WireGuard*, puis le chemin du fichier `.conf`. Le nom du fichier devient celui de l'interface. Le profil est créé sans connexion automatique ; <kbd>a</kbd> l'active.

`PreUp`, `PostUp`, `PreDown`, `PostDown` et `SaveConfig` n'ont pas d'équivalent dans NetworkManager. hdg-nm les ignore et le signale. Un script de `/etc/NetworkManager/dispatcher.d` peut les remplacer.

## Remplacer nmtui

Dans un shell :

```sh
alias nmtui=hdg-nm
```

Dans [hdg-hyprland](https://github.com/hdg-zero/hdg-hyprland), `nmtui` apparaît à trois endroits :

| Fichier | Rôle | Commande |
|:---|:---|:---|
| `.config/quickshell/bar/modules/NetworkModule.qml` | clic droit sur le module réseau | `["uwsm", "app", "--", "hdg-nm", "ui", "--toggle"]` |
| `.config/quickshell/bar/popups/NetworkPopup.qml` | bouton terminal de la fenêtre réseau | `["uwsm", "app", "--", "hdg-nm", "ui"]` |
| `.bashrc` | alias `wifi-config` | `hdg-nm` |

## Hyprland

En Lua, comme dans hdg-hyprland :

```lua
hl.bind(MAIN_MOD .. " + N", hl.dsp.exec_cmd("hdg-nm ui --toggle"), { description = "Réseau" })

hl.window_rule({
    name = "hdg-nm",
    match = { class = "^hdg-nm$" },
    float = true,
    center = true,
})
```

Le fond est noir et opaque, comme celui de hdg-disk : aucune règle de flou n'est nécessaire.

## Dépannage

| Symptôme | Cause probable | Solution |
|:---|:---|:---|
| « NetworkManager ne répond pas » | service arrêté | `systemctl enable --now NetworkManager` ; hdg-nm reprend seul |
| « Action refusée (polkit) » | session distante ou sans agent polkit | lancer un agent polkit, ou configurer une règle pour le groupe voulu |
| « La fenêtre n'est pas installée » | binaire seul, sans le paquet | installer le paquet Arch, ou utiliser le mode texte |
| Carrés à la place des icônes | police sans icônes Nerd Font | `hdg-nm --simple` |
| Couleurs approximatives | terminal sans `COLORTERM=truecolor` | définir la variable si le terminal gère le 24 bits |
| Aucune carte Wi-Fi | pilote ou micrologiciel absent | `ip link`, puis `journalctl -k -g firmware` |
| Le mot de passe est redemandé à chaque connexion | profil dont le secret n'est pas enregistré | le ressaisir dans l'éditeur (<kbd>e</kbd>) |
| Échec sans cause claire | détail connu de NetworkManager seul | `journalctl -u NetworkManager -e` |
