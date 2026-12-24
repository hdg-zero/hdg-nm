pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import "../components"
import "../services"
import "../theme"

// La machine : son nom et ses cartes réseau.
Page {
    id: root

    signal closed()

    IconButton {
        x: Theme.spacingLg
        y: Theme.spacingLg
        z: 1
        focus: true
        glyph: Glyphs.back
        text: qsTr("Retour")
        onClicked: root.closed()
    }

    ScrollColumn {
        anchors.fill: parent
        anchors.topMargin: Theme.spacingLg

        Rectangle {
            Layout.alignment: Qt.AlignHCenter
            Layout.topMargin: Theme.spacingSm
            implicitWidth: 96
            implicitHeight: 96
            radius: 48
            color: Theme.fillSubtle

            Glyph {
                anchors.centerIn: parent
                size: 42
                text: Glyphs.computer
            }
            GlassRim {
                anchors.fill: parent
                radius: 48
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2

            UiText {
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignHCenter
                text: Bridge.state.hostname
                font.pixelSize: Theme.fontSizeHeader
                font.weight: Font.DemiBold
                Accessible.role: Accessible.Heading
            }
            UiText {
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignHCenter
                secondary: true
                text: qsTr("NetworkManager %1").arg(Bridge.state.version)
            }
        }

        PillButton {
            Layout.alignment: Qt.AlignHCenter
            glyph: Glyphs.edit
            text: qsTr("Renommer")
            onClicked: Bridge.request("hostname")
        }

        Section {
            title: qsTr("Appareils")

            Repeater {
                model: Bridge.devices.map(device => device.id)

                NetworkRow {
                    required property string modelData
                    Layout.fillWidth: true
                    itemId: modelData
                    focusPolicy: Qt.StrongFocus
                    selected: visualFocus
                }
            }
        }
    }
}
