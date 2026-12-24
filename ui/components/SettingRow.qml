import QtQuick
import QtQuick.Layouts
import "../theme"

// Réglage : un intitulé, une explication, un interrupteur.
RowLayout {
    id: root

    property string title: ""
    property string detail: ""
    property bool checked: false

    signal toggled()

    Layout.fillWidth: true
    spacing: Theme.spacingMd

    ColumnLayout {
        Layout.fillWidth: true
        spacing: 2

        UiText {
            Layout.fillWidth: true
            text: root.title
        }
        UiText {
            Layout.fillWidth: true
            text: root.detail
            muted: true
            font.pixelSize: Theme.fontSizeSmall
            wrapMode: Text.Wrap
        }
    }
    Toggle {
        checked: root.checked
        Accessible.name: root.title
        onToggled: root.toggled()
    }
}
