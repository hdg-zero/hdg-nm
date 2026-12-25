import QtQuick
import QtQuick.Controls.Basic
import "../theme"

// Bouton. `primary` : l'action attendue ; `danger` : ce qui ne se défait pas.
AbstractButton {
    id: root

    property bool primary: false
    property bool danger: false
    property bool busy: false
    readonly property bool lit: hovered || pressed
    readonly property color ink: primary ? Theme.accentInk : danger ? Theme.danger : Theme.textPrimary

    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    leftPadding: 13
    rightPadding: 13
    implicitHeight: 30
    opacity: enabled ? 1 : 0.4
    Accessible.name: text

    HoverHandler { cursorShape: Qt.PointingHandCursor }

    background: Rectangle {
        radius: Theme.radius
        color: root.primary ? (root.lit ? Theme.accentHover : Theme.accent)
            : root.lit ? Theme.controlHover : Theme.control

        Behavior on color { ColorAnimation { duration: Theme.animDuration } }

        FocusRing {
            anchors.margins: root.primary ? -3 : 0
            radius: Theme.radius - anchors.margins
            visible: root.visualFocus
        }
    }

    contentItem: Row {
        spacing: 7

        Spinner {
            visible: root.busy
            anchors.verticalCenter: parent.verticalCenter
            size: 13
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
