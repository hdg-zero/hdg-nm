pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import Quickshell
import "../components"
import "../services"
import "../theme"

// Connexions d'une vue : les actives en cartes, puis les réseaux et profils disponibles par groupe.
Page {
    id: root

    // Vue affichée : wifi, wired ou vpn.
    property string view: "wifi"
    // Groupes repliés que l'utilisateur a ouverts.
    property var unfolded: []
    readonly property var groups: Bridge.groups.filter(group => group.place === view)

    onViewChanged: scroll.contentY = 0
    function fold(title) {
        unfolded = unfolded.includes(title) ? unfolded.filter(other => other !== title) : [...unfolded, title];
    }

    ScrollColumn {
        id: scroll
        focus: true
        anchors.fill: parent

        PageTitle {
            title: ({ wifi: qsTr("Wi-Fi"), wired: qsTr("Filaire"), vpn: qsTr("VPN") })[root.view]
            detail: ({
                wifi: qsTr("Rejoindre un réseau, suivi en temps réel"),
                wired: qsTr("Ethernet, VLAN et autres liaisons"),
                vpn: qsTr("Tunnels WireGuard et VPN")
            })[root.view]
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
                spacing: Theme.spacingSm

                Repeater {
                    model: ScriptModel { values: section.connected ? section.ids : [] }

                    ConnectionCard {
                        required property string modelData
                        itemId: modelData
                    }
                }

                Panel {
                    visible: !section.connected
                    spacing: 0

                    AbstractButton {
                        id: heading
                        readonly property bool navigable: section.folds

                        Layout.fillWidth: true
                        enabled: section.folds
                        focusPolicy: section.folds ? Qt.StrongFocus : Qt.NoFocus
                        implicitHeight: 20
                        onClicked: root.fold(section.modelData)
                        Accessible.role: section.folds ? Accessible.Button : Accessible.Heading
                        Accessible.name: section.modelData

                        HoverHandler {
                            enabled: section.folds
                            cursorShape: Qt.PointingHandCursor
                        }
                        background: FocusRing {
                            anchors.margins: -5
                            visible: heading.visualFocus
                        }
                        contentItem: RowLayout {
                            spacing: Theme.spacingSm

                            UiText {
                                text: section.modelData
                                font.weight: Font.Medium
                            }
                            UiText {
                                Layout.fillWidth: true
                                text: section.ids.length
                                muted: true
                                font.pixelSize: Theme.fontSizeSmall
                            }
                            Glyph {
                                visible: section.folds
                                size: 15
                                text: section.open ? Glyphs.collapse : Glyphs.expand
                            }
                        }
                    }

                    Repeater {
                        model: ScriptModel { values: section.connected || !section.open ? [] : section.ids }

                        ColumnLayout {
                            id: line
                            required property string modelData

                            Layout.fillWidth: true
                            Layout.topMargin: 5
                            spacing: 5

                            Rule {}
                            NetworkRow { itemId: line.modelData }
                        }
                    }
                }
            }
        }
    }
}
