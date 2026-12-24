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
    implicitHeight: 30
    leftPadding: 10
    rightPadding: 8
    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    Accessible.role: Accessible.RadioButton
    Accessible.name: text
    Accessible.checked: current

    HoverHandler { cursorShape: Qt.PointingHandCursor }

    background: Rectangle {
        radius: 7
        color: root.hovered ? Theme.hover : "transparent"

        FocusRing {
            radius: 7
            visible: root.visualFocus
        }
    }
    contentItem: RowLayout {
        UiText {
            Layout.fillWidth: true
            text: root.text
            secondary: !root.current
        }
        Glyph {
            visible: root.current
            size: 13
            text: Glyphs.check
            color: Theme.accent
        }
    }
}
