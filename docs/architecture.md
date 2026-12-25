# Architecture

Une version interactive de ce schéma, étape par étape, est sur le [site de démonstration](https://hdg-zero.github.io/hdg-nm/#fonctionnement).

## Vue d'ensemble

```mermaid
flowchart LR
  Q[ui/*.qml<br>fenêtre Quickshell]
  subgraph systeme [Système, fonctionnalité « system »]
    T[terminal.rs<br>touches, affichage]
    S[gui<br>demandes et état en JSON]
    C[nm/mod.rs<br>client D-Bus]
    G[nm/agent.rs<br>agent de secrets]
  end
  subgraph coeur [Cœur, sans entrée-sortie]
    A[app<br>état]
    U[ui<br>rendu]
    D[demo.rs<br>NetworkManager simulé]
  end
  Q <-- entrée et sortie standard --> S
  S -- Request --> A
  A -- State --> S
  T -- Key, Mouse --> A
  A -- Command --> C
  C -- Event --> A
  G -- Event::SecretsRequested --> A
  A --> U -- grille, zones cliquables --> T
  C <-- D-Bus --> NM[(NetworkManager)]
  NM -- GetSecrets --> G
  A <-. Command, Event .-> D
```

Le flux est à sens unique. `App` reçoit des touches et des événements, se met à jour et renvoie des `Command`. `ui::render` dessine l'état sans le modifier. Le cœur se compile sans la fonctionnalité `system`, donc en WebAssembly : `web/` relie la même interface à `demo.rs`.

| Module | Responsabilité |
|:---|:---|
| `model.rs` | Types du domaine, sans D-Bus |
| `message.rs` | `Command` et `Event`, seul vocabulaire entre l'interface et le système |
| `app/` | État, dialogues, raccourcis (`keymap.rs` alimente aussi l'aide et le site) |
| `draft.rs` | Champs de l'éditeur et leur validation |
| `src/ui/` | Rendu du mode texte, thème et glyphes |
| `gui/protocol.rs` | Demandes de la fenêtre et état qu'elle reçoit |
| `gui/session.rs` | Traduction entre ce dialogue et `App`, sans entrée-sortie |
| `gui/mod.rs` | Lancement de Quickshell et boucle de `hdg-nm bridge` |
| `backend.rs` | Client D-Bus ou démonstration, commun aux deux interfaces |
| `ui/` (racine) | Fenêtre QML : `theme`, `components`, `services`, `pages` |
| `nm/snapshot.rs` | Objets D-Bus vers `Snapshot` |
| `nm/settings.rs` | Réglages D-Bus vers `Draft`, et retour |
| `wireguard.rs`, `share.rs` | Fichiers `wg-quick`, codes QR |

## La fenêtre

```mermaid
sequenceDiagram
  participant P as hdg-nm ui
  participant Q as Quickshell
  participant B as hdg-nm bridge
  participant N as NetworkManager
  P->>Q: remplace son processus
  Q->>B: lance, garde l'entrée et la sortie
  B->>N: D-Bus
  B-->>Q: état complet, une ligne JSON
  Q->>B: {"method":"activate","id":"…"}
  B->>N: ActivateConnection
  N-->>B: signaux
  B-->>Q: nouvel état
  Q-xB: fenêtre fermée, fin de l'entrée
```

- **Un seul cerveau.** `gui::Session` pilote le même `App` que le mode texte : questions, validation, reprise après un refus et messages sont identiques. Le QML ne contient aucune règle, seulement de la présentation.
- **Un état complet à chaque fois.** La fenêtre remplace ce qu'elle affiche ; elle ne peut pas diverger. Un état identique au précédent n'est pas envoyé, donc rien n'est redessiné au repos.
- **Pas de service.** Contrairement à hdg-bluetooth, dont l'agent répond aussi quand la fenêtre est fermée, NetworkManager fait déjà ce travail. Un processus fils suffit, sans socket ni unité systemd.
- **Rien qui ne serve à lire ou à agir.** Fond noir pur, aucun contour au repos : l'espacement et la typographie portent la hiérarchie. Un aplat signale ce qui se touche, l'accent un état, et le seul trait est le repère du clavier. La palette est celle de hdg-disk ; toutes les valeurs sont dans `ui/theme`.

## Première connexion à un réseau

```mermaid
sequenceDiagram
  actor U as Utilisateur
  participant A as App
  participant C as Client D-Bus
  participant N as NetworkManager
  U->>A: ⏎, mot de passe
  A->>C: ConnectNetwork
  C->>N: AddAndActivateConnection
  N-->>C: signaux d'état
  C-->>A: Snapshot (relu après 60 ms)
  opt mot de passe refusé
    N->>C: GetSecrets (REQUEST_NEW)
    C-->>A: SecretsRequested
    A->>U: nouvelle saisie
    U->>A: réponse ou abandon
    A->>C: AnswerSecrets
  end
  alt connexion établie
    N-->>C: activé
    C-->>A: profil conservé
  else échec ou abandon
    N-->>C: désactivé
    C->>N: Delete du profil provisoire
  end
```

## Choix de conception

### Relire l'état plutôt que l'accumuler

Appliquer chaque signal à un état local crée des écarts difficiles à reproduire. Ici, un signal ne fait que programmer une relecture complète par un unique appel `GetManagedObjects`. Une rafale est regroupée sur 60 ms. L'abonnement précède la première lecture, donc aucun changement ne se perd. Un redémarrage de NetworkManager est un cas ordinaire : l'état est relu à son retour.

### Ne rien perdre en enregistrant

`Update` remplace le profil entier. hdg-nm part donc des réglages existants, y ajoute les secrets que `GetSettings` omet, puis ne modifie que les champs édités.

- Si un secret est illisible, l'enregistrement est refusé plutôt que de l'effacer.
- `GetSecrets` renvoie pour WireGuard des pairs réduits à leurs clés : ils sont fusionnés par clé publique.
- Les anciennes formes (`addresses`, `routes`, `dns`) sont retirées lorsque leur équivalent `*-data` existe, faute de quoi elles entreraient en conflit.

### Coût au repos

L'exécution tient sur un seul fil. Sans transition ni message affiché, aucune minuterie d'interface ne tourne. Les compteurs de débit sont lus dans `/sys` une fois par seconde, seulement si un appareil est connecté.

### Sécurité

- Le programme n'a aucun privilège : NetworkManager et polkit décident des droits.
- L'agent de secrets n'accepte que les appels du service NetworkManager. Un autre processus ne peut pas provoquer une fausse demande de mot de passe.
- Les signaux ne sont crus que s'ils viennent du nom unique de NetworkManager. Le filtre du bus ne suffit pas : un message adressé directement au client y échappe.
- La réponse à une question porte son identifiant. Si une autre question l'a remplacée entre-temps, le mot de passe saisi n'est pas transmis.
- Les mots de passe ne sont ni journalisés ni écrits par hdg-nm. Entre la fenêtre et `hdg-nm bridge`, ils passent par un tube privé, que seuls ces deux processus tiennent. Leur type masque sa valeur dans `Debug`, la fenêtre les oublie en se refermant, et l'image mémoire en cas de plantage est désactivée.
- Les textes venus de l'extérieur (SSID, messages de VPN, erreurs) perdent avant l'affichage leurs caractères de contrôle, et les noms de réseaux leurs marques de sens de lecture, qui permettent d'imiter un autre nom.
- `unsafe` est interdit dans tout le dépôt.

## Technologies

| Choix | Raison |
|:---|:---|
| Rust | Binaire unique, sans environnement d'exécution, mémoire réduite |
| ratatui et crossterm | Rendu par différence, testable sans terminal |
| zbus | D-Bus en Rust pur, sans libnm ni GLib |
| tokio, un seul fil | Signaux, saisie et minuteries dans une même boucle |
| Quickshell et QML | Déjà le socle de hdg-hyprland et de hdg-bluetooth : rien de plus à installer, et le client D-Bus reste un processus séparé |
| wasm-bindgen | La documentation exécute la vraie interface |

## Tests

| Niveau | Fichier | Moyen |
|:---|:---|:---|
| Unitaires | `src/**` | Conversions, validation, analyse des fichiers |
| Interface | `tests/interface.rs` | Touches et souris sur la démonstration, rendu de référence, entrées aléatoires |
| Fenêtre, logique | `tests/gui.rs` | Demandes JSON sur la démonstration, état de référence, demandes aléatoires |
| Fenêtre, affichage | `tests/ui/capture.sh` | Chaque page ouverte au clavier dans un compositeur sans écran ; échoue à la première erreur QML |
| NetworkManager | `tests/network_manager.rs` | Service réel dans un conteneur Arch |
| Wi-Fi | `tests/wifi.rs` | `mac80211_hwsim`, `hostapd` et `wpa_supplicant` dans une machine virtuelle |
| Documentation | `examples/assets.rs` | Captures régénérées et comparées en CI |
