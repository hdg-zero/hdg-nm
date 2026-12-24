# Architecture

Une version interactive de ce schéma, étape par étape, est sur le [site de démonstration](https://hdg-zero.github.io/hdg-nm/#fonctionnement).

## Vue d'ensemble

```mermaid
flowchart LR
  subgraph systeme [Système, fonctionnalité « system »]
    T[terminal.rs<br>touches, affichage]
    C[nm/mod.rs<br>client D-Bus]
    G[nm/agent.rs<br>agent de secrets]
  end
  subgraph coeur [Cœur, sans entrée-sortie]
    A[app<br>état]
    U[ui<br>rendu]
    D[demo.rs<br>NetworkManager simulé]
  end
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
| `ui/` | Rendu, thème et glyphes |
| `nm/snapshot.rs` | Objets D-Bus vers `Snapshot` |
| `nm/settings.rs` | Réglages D-Bus vers `Draft`, et retour |
| `wireguard.rs`, `share.rs` | Fichiers `wg-quick`, codes QR |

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
- Les mots de passe ne sont ni journalisés ni écrits par hdg-nm. Leur type masque sa valeur dans `Debug`.
- Les textes venus de l'extérieur (SSID, messages de VPN) perdent leurs caractères de contrôle avant l'affichage.
- `unsafe` est interdit dans tout le dépôt.

## Technologies

| Choix | Raison |
|:---|:---|
| Rust | Binaire unique, sans environnement d'exécution, mémoire réduite |
| ratatui et crossterm | Rendu par différence, testable sans terminal |
| zbus | D-Bus en Rust pur, sans libnm ni GLib |
| tokio, un seul fil | Signaux, saisie et minuteries dans une même boucle |
| wasm-bindgen | La documentation exécute la vraie interface |

## Tests

| Niveau | Fichier | Moyen |
|:---|:---|:---|
| Unitaires | `src/**` | Conversions, validation, analyse des fichiers |
| Interface | `tests/interface.rs` | Touches et souris sur la démonstration, rendu de référence, entrées aléatoires |
| NetworkManager | `tests/network_manager.rs` | Service réel dans un conteneur Arch |
| Wi-Fi | `tests/wifi.rs` | `mac80211_hwsim`, `hostapd` et `wpa_supplicant` dans une machine virtuelle |
| Documentation | `examples/assets.rs` | Captures régénérées et comparées en CI |
