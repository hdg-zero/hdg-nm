import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import Quickshell
import "../services"
import "../theme"

// Information : un intitulé et sa valeur, copiée d'un clic.
AbstractButton {
    id: root

    property string label: ""
    property string value: ""

    Layout.fillWidth: true
    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    padding: Theme.spacingSm
    Accessible.name: label + " : " + value
    Accessible.description: qsTr("Copier")
    onClicked: {
        Quickshell.clipboardText = value;
        copied.restart();
    }

    Timer { id: copied; interval: 1500 }
    HoverHandler { cursorShape: Qt.PointingHandCursor }

    background: Rectangle {
        radius: Theme.radiusSmall
        color: root.pressed ? Theme.active : root.hovered ? Theme.hover : "transparent"
        border.width: root.visualFocus ? 2 : 0
        border.color: Theme.accent
    }

    contentItem: RowLayout {
        spacing: Theme.spacingMd

        UiText {
            Layout.alignment: Qt.AlignTop
            Layout.preferredWidth: 88
            text: root.label
            secondary: true
        }
        UiText {
            Layout.fillWidth: true
            text: root.value
            wrapMode: Text.WrapAtWordBoundaryOrAnywhere
            font.features: ({ tnum: 1 })
            lineHeight: 1.2
        }
        Glyph {
            Layout.alignment: Qt.AlignTop
            implicitHeight: Theme.fontSizeMedium
            opacity: root.hovered || root.visualFocus || copied.running ? 1 : 0
            size: 13
            text: copied.running ? Glyphs.check : Glyphs.copy
            color: copied.running ? Theme.success : Theme.textSecondary
        }
    }
}
