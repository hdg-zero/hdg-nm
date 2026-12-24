import QtQuick
import QtQuick.Layouts
import "../components"
import "../services"
import "../theme"

// Bandeau : actions valables sur toutes les pages, et l'état du réseau.
Rectangle {
    id: root

    signal scanned()
    signal added()

    implicitHeight: 58
    color: Theme.canvas

    Rectangle {
        anchors.bottom: parent.bottom
        width: parent.width
        height: 1
        color: Theme.line
    }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: Theme.spacingLg
        anchors.rightMargin: Theme.spacingLg
        spacing: Theme.spacingSm

        ActionButton {
            visible: Bridge.wifi.present
            enabled: Bridge.wifi.enabled
            primary: true
            glyph: Glyphs.search
            busy: Bridge.state.scanning
            text: Bridge.state.scanning ? qsTr("Recherche…") : qsTr("Rechercher")
            onClicked: root.scanned()
        }
        ActionButton {
            enabled: Bridge.available
            glyph: Glyphs.add
            text: qsTr("Ajouter")
            onClicked: root.added()
        }
        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true

            Badge {
                visible: Bridge.available
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                width: Math.min(implicitWidth, parent.width)
                implicitHeight: 26
                radius: Theme.radiusControl
                text: Bridge.state.summary
            }
        }
    }
}
