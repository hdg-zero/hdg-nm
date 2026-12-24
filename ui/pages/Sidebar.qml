pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import "../components"
import "../services"
import "../theme"

// Barre latérale : les vues, puis l'interrupteur du Wi-Fi. Étroite, elle ne garde que les pictogrammes.
Rectangle {
    id: root

    property string view: ""
    property bool compact: false
    property bool switching: false
    readonly property bool wifiOn: Bridge.wifi.enabled

    signal selected(string view)

    implicitWidth: compact ? 60 : 226
    color: Theme.canvas
    onWifiOnChanged: switching = false

    // Une demande refusée ne change rien : l'attente a une fin.
    Timer {
        running: root.switching
        interval: 5000
        onTriggered: root.switching = false
    }

    component Caption: UiText {
        visible: !root.compact
        Layout.topMargin: 10
        Layout.bottomMargin: 2
        muted: true
        font.pixelSize: Theme.fontSizeSmall
    }

    Rectangle {
        anchors.right: parent.right
        width: 1
        height: parent.height
        color: Theme.line
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 12
        anchors.rightMargin: 13
        anchors.topMargin: 14
        anchors.bottomMargin: 14
        spacing: 6

        RowLayout {
            Layout.bottomMargin: Theme.spacingSm
            spacing: 12

            Logo {}
            ColumnLayout {
                visible: !root.compact
                spacing: 0

                UiText {
                    text: "hdg-nm"
                    font.pixelSize: Theme.fontSizeBrand
                    font.weight: Font.Medium
                }
                UiText {
                    text: "v" + Bridge.program
                    muted: true
                    font.pixelSize: Theme.fontSizeSmall
                }
            }
        }

        Caption { text: qsTr("RÉSEAU") }
        Repeater {
            model: Bridge.views.filter(view => view.name !== "machine")
            delegate: entry
        }
        Caption { text: qsTr("MACHINE") }
        Repeater {
            model: Bridge.views.filter(view => view.name === "machine")
            delegate: entry
        }
        Item { Layout.fillHeight: true }

        // --- Wi-Fi -------------------------------------------------------------------------
        Rectangle {
            visible: Bridge.wifi.present
            Layout.fillWidth: true
            implicitHeight: 40
            radius: 8
            color: Theme.canvas
            border.width: root.compact ? 0 : 1
            border.color: Theme.line

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: root.compact ? 0 : 10
                anchors.rightMargin: root.compact ? 0 : 10
                spacing: Theme.spacingSm

                Glyph {
                    visible: !root.compact
                    size: 15
                    text: root.wifiOn ? Glyphs.wifi : Glyphs.wifiOff
                    color: root.wifiOn ? Theme.success : Theme.textMuted
                }
                UiText {
                    visible: !root.compact
                    Layout.fillWidth: true
                    text: !Bridge.wifi.hardware ? qsTr("Wi-Fi bloqué") : root.wifiOn ? qsTr("Wi-Fi allumé") : qsTr("Wi-Fi éteint")
                    secondary: true
                    font.pixelSize: Theme.fontSizeSmall
                }
                Toggle {
                    Layout.alignment: Qt.AlignCenter
                    enabled: Bridge.wifi.hardware
                    checked: root.wifiOn
                    busy: root.switching
                    Accessible.name: qsTr("Wi-Fi")
                    onToggled: {
                        root.switching = true;
                        Bridge.request("toggle-wifi");
                    }
                }
            }
        }
        UiText {
            visible: !root.compact && Bridge.available
            Layout.fillWidth: true
            Layout.topMargin: 2
            text: qsTr("NetworkManager %1").arg(Bridge.state.version)
            muted: true
            font.pixelSize: Theme.fontSizeSmall
        }
    }

    Component {
        id: entry

        NavItem {
            required property var modelData

            Layout.fillWidth: true
            glyph: Glyphs.views[modelData.name]
            text: modelData.title
            badge: modelData.count > 0 ? modelData.count : ""
            current: root.view === modelData.name
            compact: root.compact
            onClicked: root.selected(modelData.name)
        }
    }
}
