import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "../services"
import "../theme"

// Choix exclusif dans une liste.
AbstractButton {
    id: root

    property bool current: false

    Layout.fillWidth: true
    implicitHeight: 38
    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    Accessible.role: Accessible.RadioButton
    Accessible.name: text
    Accessible.checked: current

    HoverHandler { cursorShape: Qt.PointingHandCursor }

    background: Rectangle {
        radius: Theme.radiusSmall
        color: root.pressed ? Theme.active : root.hovered ? Theme.hover : "transparent"
        border.width: root.visualFocus ? 2 : 0
        border.color: Theme.accent

        SelectionLens {
            anchors.fill: parent
            radius: Theme.radiusSmall
            shown: root.current
        }
    }
    contentItem: RowLayout {
        UiText {
            Layout.fillWidth: true
            Layout.leftMargin: Theme.spacingMd
            text: root.text
            secondary: !root.current
        }
        Glyph {
            Layout.rightMargin: Theme.spacingSm
            visible: root.current
            size: 14
            text: Glyphs.check
            color: Theme.accent
        }
    }
}
