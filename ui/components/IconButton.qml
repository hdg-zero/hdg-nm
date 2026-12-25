import QtQuick
import QtQuick.Controls.Basic
import "../theme"

// Bouton réduit à son pictogramme. `text` nomme l'action pour l'infobulle et les lecteurs d'écran.
AbstractButton {
    id: root

    property string glyph: ""

    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    implicitWidth: 30
    implicitHeight: 30
    Accessible.name: text

    HoverHandler { cursorShape: Qt.PointingHandCursor }
    Tip {
        visible: root.hovered
        text: root.text
    }

    background: Rectangle {
        radius: Theme.radius
        color: root.pressed ? Theme.controlHover : root.hovered ? Theme.control : "transparent"

        FocusRing { visible: root.visualFocus }
    }
    contentItem: Item {
        Glyph {
            anchors.centerIn: parent
            text: root.glyph
            color: root.hovered ? Theme.textPrimary : Theme.textSecondary
        }
    }
}
