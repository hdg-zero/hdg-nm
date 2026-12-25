pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import "../components"
import "../services"
import "../theme"

// La machine : son nom et ses cartes réseau.
Page {
    ScrollColumn {
        focus: true
        anchors.fill: parent

        PageTitle {
            title: qsTr("Appareils")
            detail: Bridge.state.hostname

            IconButton {
                enabled: Bridge.available
                glyph: Glyphs.edit
                text: qsTr("Renommer la machine")
                onClicked: Bridge.request("hostname")
            }
        }
        ColumnLayout {
            visible: Bridge.devices.length > 0
            Layout.fillWidth: true
            spacing: 2

            Repeater {
                model: ScriptModel { values: Bridge.devices.map(device => device.id) }

                ItemRow {
                    required property string modelData
                    itemId: modelData
                }
            }
        }
        Notice {
            visible: Bridge.devices.length === 0
            glyph: Glyphs.views.machine
            heading: qsTr("Aucune carte réseau")
        }
        UiText {
            visible: Bridge.available
            Layout.fillWidth: true
            text: qsTr("hdg-nm %1 · NetworkManager %2").arg(Bridge.program).arg(Bridge.state.version)
            muted: true
            font.pixelSize: Theme.fontSizeSmall
        }
    }
}
