import QtQuick
import QtQuick.Layouts
import "../theme"

// Carte posée au-dessus du reste. Un clic sur le voile, comme Échap, l'abandonne.
FocusScope {
    id: root

    property bool open: false
    property string glyph: ""
    property string title: ""
    property string text: ""
    default property alias content: body.data

    signal dismissed()

    anchors.fill: parent
    visible: opacity > 0
    enabled: open
    opacity: open ? 1 : 0

    Behavior on opacity { NumberAnimation { duration: Theme.animDurationFast; easing.type: Theme.easingType } }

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
        width: Math.min(parent.width - 2 * Theme.spacingXl, 360)
        height: card.implicitHeight + 2 * Theme.spacingXl
        radius: Theme.radiusLarge
        color: Theme.plate
        scale: root.open ? 1 : 0.96
        Accessible.role: Accessible.Dialog
        Accessible.name: root.title

        Behavior on scale { NumberAnimation { duration: Theme.animDurationSlow; easing.type: Theme.easingType } }

        MouseArea { anchors.fill: parent }

        ColumnLayout {
            id: card
            x: Theme.spacingXl
            y: Theme.spacingXl
            width: parent.width - 2 * Theme.spacingXl
            spacing: Theme.spacingLg

            Glyph {
                visible: root.glyph !== ""
                Layout.alignment: Qt.AlignHCenter
                size: 32
                color: Theme.accent
                text: root.glyph
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: Theme.spacingXs

                UiText {
                    Layout.fillWidth: true
                    horizontalAlignment: Text.AlignHCenter
                    text: root.title
                    font.pixelSize: Theme.fontSizeLarge
                    font.weight: Font.DemiBold
                    wrapMode: Text.Wrap
                    maximumLineCount: 2
                }
                UiText {
                    visible: text !== ""
                    Layout.fillWidth: true
                    horizontalAlignment: Text.AlignHCenter
                    secondary: true
                    text: root.text
                    wrapMode: Text.Wrap
                    lineHeight: 1.25
                }
            }

            ColumnLayout {
                id: body
                Layout.fillWidth: true
                // Sans cela, la colonne se limite à la largeur de ses éléments fixes.
                Layout.maximumWidth: Number.POSITIVE_INFINITY
                spacing: Theme.spacingLg
            }
        }

        GlassRim {
            anchors.fill: parent
            radius: parent.radius
        }
    }
}
