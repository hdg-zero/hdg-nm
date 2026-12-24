import QtQuick
import QtQuick.Layouts
import "../theme"

// Page vide : ce qui se passe, et l'action qui en sort.
Panel {
    id: root

    property string glyph: ""
    property string heading: ""
    property string detail: ""
    // Commande à copier dans un terminal, le cas échéant.
    property string command: ""

    Glyph {
        Layout.topMargin: Theme.spacingMd
        Layout.alignment: Qt.AlignHCenter
        text: root.glyph
        size: 30
        color: Theme.textMuted
    }
    UiText {
        Layout.fillWidth: true
        horizontalAlignment: Text.AlignHCenter
        text: root.heading
        font.pixelSize: Theme.fontSizeHeading
        font.weight: Font.Medium
        wrapMode: Text.Wrap
    }
    UiText {
        Layout.fillWidth: true
        Layout.bottomMargin: Theme.spacingMd
        visible: text !== ""
        horizontalAlignment: Text.AlignHCenter
        text: root.detail
        secondary: true
        wrapMode: Text.Wrap
    }
    TextEdit {
        visible: root.command !== ""
        Layout.fillWidth: true
        Layout.bottomMargin: Theme.spacingMd
        horizontalAlignment: Text.AlignHCenter
        text: root.command
        readOnly: true
        selectByMouse: true
        wrapMode: Text.WrapAnywhere
        color: Theme.accent
        selectionColor: Theme.accent
        selectedTextColor: Theme.accentInk
        font.family: Theme.monoFontFamily
        font.pixelSize: Theme.fontSizeSmall
    }
}
