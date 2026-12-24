import QtQuick
import QtQuick.Controls.Basic
import "../theme"

// Bouton. `primary` : l'action attendue ; `danger` : ce qui ne se défait pas.
AbstractButton {
    id: root

    property string glyph: ""
    property bool primary: false
    property bool danger: false
    property bool busy: false
    readonly property color ink: primary ? Theme.accentInk : danger ? Theme.danger : Theme.textPrimary

    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    leftPadding: 11
    rightPadding: 11
    implicitHeight: 29
    opacity: enabled ? 1 : 0.4
    Accessible.name: text

    HoverHandler { cursorShape: Qt.PointingHandCursor }

    background: Rectangle {
        radius: Theme.radiusControl
        color: root.primary ? (root.hovered || root.pressed ? Theme.accentHover : Theme.accent)
            : root.danger ? Theme.withAlpha(Theme.danger, root.hovered ? 0.18 : 0.08)
            : root.pressed ? Theme.pressed : root.hovered ? Theme.hover : Theme.elevated
        border.width: 1
        border.color: root.primary ? Theme.accentHover
            : root.danger ? Theme.withAlpha(Theme.danger, 0.45) : Theme.lineStrong

        Behavior on color { ColorAnimation { duration: Theme.animDuration } }

        FocusRing {
            anchors.margins: root.primary ? -3 : 0
            radius: Theme.radiusControl - anchors.margins
            visible: root.visualFocus
        }
    }

    contentItem: Row {
        spacing: 6

        Spinner {
            visible: root.busy
            anchors.verticalCenter: parent.verticalCenter
            size: 14
            color: root.ink
        }
        Glyph {
            visible: root.glyph !== "" && !root.busy
            anchors.verticalCenter: parent.verticalCenter
            width: 15
            height: 15
            size: 14
            text: root.glyph
            color: root.ink
        }
        UiText {
            anchors.verticalCenter: parent.verticalCenter
            text: root.text
            color: root.ink
            font.weight: root.primary ? Font.Medium : Font.Normal
        }
    }
}
