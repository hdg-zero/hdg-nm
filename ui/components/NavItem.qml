import QtQuick
import QtQuick.Controls.Basic
import "../theme"

// Entrée de la barre latérale. `compact` n'en garde que le pictogramme.
AbstractButton {
    id: root

    property string glyph: ""
    property bool current: false
    property bool compact: false
    readonly property color ink: current ? Theme.textPrimary : hovered ? Theme.textSecondary : Theme.textMuted

    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    implicitHeight: 36
    Accessible.role: Accessible.PageTab
    Accessible.name: text
    Accessible.selected: current

    HoverHandler { cursorShape: Qt.PointingHandCursor }
    Tip {
        visible: root.compact && root.hovered
        text: root.text
    }

    background: Rectangle {
        radius: Theme.radius
        color: root.current ? Theme.control : "transparent"

        FocusRing { visible: root.visualFocus }
    }
    contentItem: Item {
        Glyph {
            anchors.verticalCenter: parent.verticalCenter
            x: root.compact ? (parent.width - width) / 2 : 10
            size: 17
            text: root.glyph
            color: root.current ? Theme.accent : root.ink
        }
        UiText {
            visible: !root.compact
            anchors.verticalCenter: parent.verticalCenter
            x: 42
            width: parent.width - x - 10
            text: root.text
            color: root.ink
            font.pixelSize: Theme.fontSizeName
        }
    }
}
