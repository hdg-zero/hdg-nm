pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io

// Lien avec `hdg-nm bridge`, lancé et arrêté avec la fenêtre. Il envoie l'état complet à chaque
// changement ; l'interface l'affiche et renvoie des demandes, sans rien décider elle-même.
Singleton {
    id: root

    readonly property var idle: ({
        ready: false, unavailable: null, hostname: "", version: "", program: "",
        wifi: { present: false, enabled: false, hardware: true },
        scanning: false, groups: [], devices: [], opened: null, dialog: null, notice: null
    })
    property var state: idle

    readonly property var wifi: state.wifi
    readonly property var groups: state.groups
    readonly property var devices: state.devices
    readonly property var opened: state.opened
    readonly property var dialog: state.dialog
    readonly property string dialogKind: dialog?.kind ?? ""
    // Garde sa valeur pendant une relance du pont.
    property string program: ""
    readonly property bool available: state.ready && state.unavailable === null

    // Ligne sans contenu, avant le premier état.
    readonly property var blank: ({
        name: "", kind: "other", caption: "", detail: "", state: "", limited: false,
        bars: null, status: "idle", action: null, highlights: []
    })

    // Vues de la barre latérale. Sans carte Wi-Fi, la sienne n'apparaît que s'il reste des profils à gérer.
    readonly property var views: [
        { name: "wifi", title: qsTr("Wi-Fi") },
        { name: "wired", title: qsTr("Filaire") },
        { name: "vpn", title: qsTr("VPN") },
        { name: "machine", title: qsTr("Appareils") }
    ].filter(view => view.name !== "wifi" || !available || wifi.present || groups.some(group => group.place === "wifi"))

    // Lignes et appareils, par identifiant.
    readonly property var items: {
        const items = {};
        for (const list of [...groups.map(group => group.items), devices]) {
            for (const item of list) {
                items[item.id] = item;
            }
        }
        return items;
    }

    onStateChanged: if (state.program !== "") program = state.program

    function request(method, params) {
        if (process.running) {
            process.write(JSON.stringify(Object.assign({ method: method }, params)) + "\n");
        }
    }

    Process {
        id: process
        running: true
        stdinEnabled: true
        command: {
            const program = Quickshell.env("HDG_NM_PROGRAM") || "hdg-nm";
            return [program, "bridge"].concat(Quickshell.env("HDG_NM_DEMO") === "1" ? ["--demo"] : []);
        }
        stdout: SplitParser { onRead: line => root.state = JSON.parse(line) }
        onExited: {
            root.state = root.idle;
            retry.start();
        }
    }

    Timer {
        id: retry
        interval: 1000
        onTriggered: process.running = true
    }
}
