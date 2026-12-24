pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Dialogs
import QtQuick.Layouts
import "../components"
import "../services"
import "../theme"

// Choix de la famille d'un nouveau profil.
Card {
    id: root

    title: qsTr("Ajouter")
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
                focusPolicy: Qt.StrongFocus
                hoverEnabled: true
                padding: Theme.spacingMd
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
                    radius: Theme.radiusMedium
                    color: choice.pressed ? Theme.active : choice.hovered ? Theme.hover : "transparent"

                    SelectionLens {
                        anchors.fill: parent
                        radius: Theme.radiusMedium
                        shown: choice.visualFocus
                    }
                }
                contentItem: RowLayout {
                    spacing: Theme.spacingMd

                    Glyph {
                        size: 22
                        text: Glyphs.kinds[choice.modelData.kind]
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 1

                        UiText {
                            text: choice.modelData.title
                            font.pixelSize: Theme.fontSizeRegular
                            font.weight: Font.Medium
                        }
                        UiText {
                            Layout.fillWidth: true
                            text: choice.modelData.detail
                            secondary: true
                            font.pixelSize: Theme.fontSizeTiny
                        }
                    }
                }
            }
        }
    }

    PillButton {
        Layout.alignment: Qt.AlignHCenter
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
