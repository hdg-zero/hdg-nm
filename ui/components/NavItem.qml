import QtQuick
import QtQuick.Controls.Basic
import "../theme"

// Entrée de la barre latérale. `compact` n'en garde que le pictogramme.
AbstractButton {
    id: root

    property string glyph: ""
    property string badge: ""
    property bool current: false
    property bool compact: false
    readonly property bool lit: current || hovered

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
        radius: 8
        color: root.current ? Theme.withAlpha(Theme.accent, 0.12) : root.hovered ? Theme.elevated : "transparent"

        Rectangle {
            visible: root.current
            y: 6
            width: 3
            height: parent.height - 12
            radius: 2
            color: Theme.accent
        }
        FocusRing {
            radius: 8
            visible: root.visualFocus
        }
    }
    contentItem: Item {
        Glyph {
            id: glyph
            anchors.verticalCenter: parent.verticalCenter
            x: root.compact ? (parent.width - width) / 2 : 9
            size: 17
            text: root.glyph
            color: root.current ? Theme.accent : root.lit ? Theme.textPrimary : Theme.textSecondary
        }
        UiText {
            visible: !root.compact
            anchors.verticalCenter: parent.verticalCenter
            x: 38
            width: parent.width - x - count.width - 14
            text: root.text
            color: root.lit ? Theme.textPrimary : Theme.textSecondary
            font.pixelSize: Theme.fontSizeName
        }
        Rectangle {
            id: count
            visible: !root.compact && root.badge !== ""
            anchors.verticalCenter: parent.verticalCenter
            x: parent.width - width - 8
            width: Math.max(18, number.implicitWidth + 12)
            height: 18
            radius: 9
            color: root.current ? Theme.withAlpha(Theme.accent, 0.16) : Theme.elevated

            UiText {
                id: number
                anchors.centerIn: parent
                text: root.badge
                color: root.current ? Theme.accent : Theme.textMuted
                font.pixelSize: Theme.fontSizeMono
            }
        }
    }
}
