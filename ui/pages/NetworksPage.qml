pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import Quickshell
import "../components"
import "../services"
import "../theme"

// Connexions d'une vue : les actives, puis les réseaux et profils disponibles par groupe.
Page {
    id: root

    // Vue affichée : wifi, wired ou vpn.
    property string view: "wifi"
    // Groupes repliés que l'utilisateur a ouverts.
    property var unfolded: []
    readonly property var groups: Bridge.groups.filter(group => group.place === view)
    readonly property bool wifi: view === "wifi" && Bridge.wifi.present
    readonly property bool powered: Bridge.wifi.enabled
    // Bascule du Wi-Fi demandée, pas encore constatée.
    property bool switching: false

    signal scanned()
    signal added()

    onViewChanged: scroll.contentY = 0
    onPoweredChanged: switching = false

    // Une demande refusée ne change rien : l'attente a une fin.
    Timer {
        running: root.switching
        interval: 5000
        onTriggered: root.switching = false
    }

    function fold(title) {
        unfolded = unfolded.includes(title) ? unfolded.filter(other => other !== title) : [...unfolded, title];
    }

    ScrollColumn {
        id: scroll
        focus: true
        anchors.fill: parent

        PageTitle {
            title: ({ wifi: qsTr("Wi-Fi"), wired: qsTr("Filaire"), vpn: qsTr("VPN") })[root.view]

            Spinner {
                visible: root.wifi && Bridge.state.scanning
                Layout.rightMargin: 6
                size: 16
            }
            IconButton {
                visible: root.wifi && root.powered && !Bridge.state.scanning
                glyph: Glyphs.search
                text: qsTr("Rechercher (F5)")
                onClicked: root.scanned()
            }
            IconButton {
                enabled: Bridge.available
                glyph: Glyphs.add
                text: qsTr("Ajouter (Ctrl+N)")
                onClicked: root.added()
            }
            Toggle {
                visible: root.wifi
                Layout.leftMargin: Theme.spacingXs
                enabled: Bridge.wifi.hardware
                checked: root.powered
                busy: root.switching
                Accessible.name: qsTr("Wi-Fi")
                onToggled: {
                    root.switching = true;
                    Bridge.request("toggle-wifi");
                }
            }
        }

        // --- Vue vide ou Wi-Fi coupé ---------------------------------------------------------
        Notice {
            readonly property string kind: !Bridge.state.ready ? "waiting"
                : Bridge.state.unavailable !== null ? "stopped"
                : root.view !== "wifi" ? root.view
                : !Bridge.wifi.hardware ? "blocked"
                : !Bridge.wifi.enabled ? "off"
                : Bridge.state.scanning ? "searching" : "empty"

            visible: root.groups.length === 0 || (Bridge.available && root.view === "wifi" && !Bridge.wifi.enabled)
            glyph: ({
                stopped: Glyphs.offline, searching: Glyphs.search, off: Glyphs.wifiOff, blocked: Glyphs.wifiOff
            })[kind] ?? Glyphs.views[root.view]
            heading: ({
                waiting: qsTr("Lecture du réseau…"),
                stopped: qsTr("NetworkManager ne répond pas"),
                blocked: qsTr("Wi-Fi bloqué"),
                off: qsTr("Wi-Fi éteint"),
                searching: qsTr("Recherche en cours"),
                empty: qsTr("Aucun réseau à portée"),
                wired: qsTr("Aucune liaison filaire"),
                vpn: qsTr("Aucun tunnel")
            })[kind]
            detail: ({
                waiting: "",
                stopped: qsTr("La fenêtre se remplira dès que le service répondra. Pour le démarrer :"),
                blocked: qsTr("Un interrupteur matériel ou le mode avion coupe la radio."),
                off: qsTr("Les réseaux connus se reconnecteront dès que vous l'allumerez."),
                searching: qsTr("Les réseaux à portée apparaîtront ici."),
                empty: qsTr("« Ajouter » enregistre un réseau masqué ou hors de portée."),
                wired: qsTr("« Ajouter » crée un profil Ethernet ou VLAN."),
                vpn: qsTr("« Ajouter » importe un fichier WireGuard ; le glisser sur la fenêtre fonctionne aussi.")
            })[kind]
            command: kind === "stopped" ? "sudo systemctl start NetworkManager" : ""
        }

        // --- Groupes -------------------------------------------------------------------------
        Repeater {
            model: ScriptModel { values: root.groups.map(group => group.title) }

            ColumnLayout {
                id: section

                required property string modelData
                readonly property var group: root.groups.find(group => group.title === modelData) ?? null
                readonly property var ids: group?.items.map(item => item.id) ?? []
                readonly property bool connected: modelData === "Connecté"
                readonly property bool folds: group?.folded ?? false
                readonly property bool open: !folds || root.unfolded.includes(modelData)

                Layout.fillWidth: true
                spacing: 2

                AbstractButton {
                    id: heading
                    readonly property bool navigable: section.folds

                    visible: !section.connected
                    Layout.fillWidth: true
                    Layout.bottomMargin: Theme.spacingXs
                    enabled: section.folds
                    focusPolicy: section.folds ? Qt.StrongFocus : Qt.NoFocus
                    implicitHeight: 24
                    onClicked: root.fold(section.modelData)
                    Accessible.role: section.folds ? Accessible.Button : Accessible.Heading
                    Accessible.name: section.modelData

                    HoverHandler {
                        enabled: section.folds
                        cursorShape: Qt.PointingHandCursor
                    }
                    background: FocusRing {
                        anchors.leftMargin: -Theme.spacingMd
                        anchors.rightMargin: -Theme.spacingMd
                        visible: heading.visualFocus
                    }
                    contentItem: RowLayout {
                        spacing: Theme.spacingXs

                        UiText {
                            text: section.modelData
                            muted: true
                            font.pixelSize: Theme.fontSizeSmall
                        }
                        Glyph {
                            visible: section.folds
                            size: 14
                            text: section.open ? Glyphs.collapse : Glyphs.expand
                            color: Theme.textMuted
                        }
                        Item { Layout.fillWidth: true }
                    }
                }
                Repeater {
                    model: ScriptModel { values: section.open ? section.ids : [] }

                    ItemRow {
                        required property string modelData
                        itemId: modelData
                    }
                }
            }
        }
    }
}
