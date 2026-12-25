import QtQuick
import QtQuick.Layouts
import "../theme"

// Groupe d'une page : un titre, puis son contenu.
ColumnLayout {
    id: root

    property string title: ""

    Layout.fillWidth: true
    spacing: Theme.spacingSm

    UiText {
        visible: root.title !== ""
        Layout.fillWidth: true
        Layout.bottomMargin: Theme.spacingXs
        text: root.title
        font.weight: Font.Medium
        Accessible.role: Accessible.Heading
    }
}
