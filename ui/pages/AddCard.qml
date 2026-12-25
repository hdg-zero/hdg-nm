pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Dialogs
import QtQuick.Layouts
import "../components"
import "../services"
import "../theme"

// Choix de la famille d'un nouveau profil.
Modal {
    id: root

    title: qsTr("Ajouter un profil")
    onOpenChanged: if (open) choices.itemAt(0).forceActiveFocus()

    ColumnLayout {
        Layout.fillWidth: true
        spacing: 2

        Repeater {
            id: choices
            model: [
                { kind: "wifi", title: qsTr("Wi-Fi"), detail: qsTr("Réseau masqué ou hors de portée") },
                { kind: "ethernet", title: qsTr("Ethernet"), detail: qsTr("Adresse fixe ou automatique") },
                { kind: "vlan", title: qsTr("VLAN"), detail: qsTr("Réseau étiqueté sur une interface") },
                { kind: "vpn", title: qsTr("WireGuard"), detail: qsTr("Fichier de configuration .conf") }
            ]

            AbstractButton {
                id: choice
                required property var modelData

                Layout.fillWidth: true
                Layout.leftMargin: -10
                Layout.rightMargin: -10
                focusPolicy: Qt.StrongFocus
                hoverEnabled: true
                padding: 10
                Accessible.name: modelData.title
                Accessible.description: modelData.detail
                onClicked: {
                    root.dismissed();
                    if (modelData.kind === "vpn") {
                        files.open();
                    } else {
                        Bridge.request("create", { kind: modelData.kind });
                    }
                }

                HoverHandler { cursorShape: Qt.PointingHandCursor }

                background: Rectangle {
                    radius: Theme.radius
                    color: choice.hovered ? Theme.control : "transparent"

                    FocusRing { visible: choice.visualFocus }
                }
                contentItem: RowLayout {
                    spacing: Theme.spacingMd

                    Glyph {
                        size: 17
                        text: Glyphs.kinds[choice.modelData.kind]
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 1

                        UiText {
                            text: choice.modelData.title
                        }
                        UiText {
                            Layout.fillWidth: true
                            text: choice.modelData.detail
                            muted: true
                            font.pixelSize: Theme.fontSizeSmall
                        }
                    }
                }
            }
        }
    }

    actions: ActionButton {
        text: qsTr("Annuler")
        onClicked: root.dismissed()
    }

    // Aussi appelée par le glisser-déposer de la fenêtre.
    function load(url) {
        Bridge.request("import", { path: decodeURIComponent(url.toString().replace(/^file:\/\//, "")) });
    }

    FileDialog {
        id: files
        title: qsTr("Importer un tunnel WireGuard")
        nameFilters: [qsTr("Configuration WireGuard (*.conf)"), qsTr("Tous les fichiers (*)")]
        onAccepted: root.load(selectedFile)
    }
}
