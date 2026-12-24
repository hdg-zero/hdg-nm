pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import "../components"
import "../services"

// La machine : son nom et ses cartes réseau.
Page {
    ScrollColumn {
        focus: true
        anchors.fill: parent

        PageTitle {
            title: qsTr("Appareils")
            detail: qsTr("Cartes réseau de %1").arg(Bridge.state.hostname)

            ActionButton {
                enabled: Bridge.available
                glyph: Glyphs.edit
                text: qsTr("Renommer la machine")
                onClicked: Bridge.request("hostname")
            }
        }
        Repeater {
            model: ScriptModel { values: Bridge.devices.map(device => device.id) }

            ConnectionCard {
                required property string modelData
                itemId: modelData
            }
        }
        Notice {
            visible: Bridge.devices.length === 0
            glyph: Glyphs.views.machine
            heading: qsTr("Aucune carte réseau")
        }
    }
}
