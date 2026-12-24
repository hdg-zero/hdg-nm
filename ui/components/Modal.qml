import QtQuick
import QtQuick.Layouts
import "../theme"

// Fenêtre posée au-dessus du reste. Un clic sur le voile, comme Échap, l'abandonne.
FocusScope {
    id: root

    property bool open: false
    property string title: ""
    property string text: ""
    default property alias content: body.data
    property alias actions: actions.data

    signal dismissed()

    anchors.fill: parent
    visible: opacity > 0
    enabled: open
    opacity: open ? 1 : 0

    Behavior on opacity { NumberAnimation { duration: Theme.animDuration } }

    Rectangle {
        anchors.fill: parent
        color: Theme.scrim
        // Rien ne doit traverser le voile.
        MouseArea {
            anchors.fill: parent
            hoverEnabled: true
            onClicked: root.dismissed()
            onWheel: event => event.accepted = true
        }
    }

    Rectangle {
        anchors.centerIn: parent
        width: Math.min(parent.width - 2 * Theme.spacingLg, 400)
        height: column.implicitHeight + 40
        radius: Theme.radiusModal
        color: Theme.card
        border.width: 1
        border.color: Theme.lineModal
        Accessible.role: Accessible.Dialog
        Accessible.name: root.title

        MouseArea { anchors.fill: parent }

        ColumnLayout {
            id: column
            x: 20
            y: 20
            width: parent.width - 40
            spacing: Theme.spacingMd

            ColumnLayout {
                Layout.fillWidth: true
                spacing: Theme.spacingXs

                UiText {
                    Layout.fillWidth: true
                    text: root.title
                    font.pixelSize: Theme.fontSizeHeading
                    font.weight: Font.Medium
                    wrapMode: Text.Wrap
                    maximumLineCount: 2
                }
                UiText {
                    visible: text !== ""
                    Layout.fillWidth: true
                    secondary: true
                    text: root.text
                    wrapMode: Text.Wrap
                    lineHeight: 1.2
                }
            }
            ColumnLayout {
                id: body
                Layout.fillWidth: true
                // Sans cela, la colonne se limite à la largeur de ses éléments fixes.
                Layout.maximumWidth: Number.POSITIVE_INFINITY
                spacing: 10
            }
            RowLayout {
                id: actions
                Layout.alignment: Qt.AlignRight
                spacing: Theme.spacingSm
            }
        }
    }
}
