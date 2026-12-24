import QtQuick
import QtQuick.Layouts
import "../services"
import "../theme"

// Titre d'une page, avec un retour facultatif et des actions à droite.
RowLayout {
    id: root

    property string title: ""
    property string detail: ""
    // Page à laquelle ramène le bouton de retour.
    property string parentTitle: ""
    default property alias actions: actions.data

    signal returned()

    Layout.fillWidth: true
    spacing: Theme.spacingSm

    IconButton {
        id: back
        visible: root.parentTitle !== ""
        Layout.leftMargin: -6
        focus: visible
        glyph: Glyphs.back
        text: qsTr("Retour : %1").arg(root.parentTitle)
        onClicked: root.returned()
    }
    ColumnLayout {
        Layout.fillWidth: true
        spacing: 2

        UiText {
            Layout.fillWidth: true
            text: root.title
            font.pixelSize: Theme.fontSizeTitle
            font.weight: Font.Medium
            Accessible.role: Accessible.Heading
        }
        UiText {
            visible: text !== ""
            Layout.fillWidth: true
            text: root.detail
            secondary: true
            font.pixelSize: Theme.fontSizeSmall
        }
    }
    RowLayout {
        id: actions
        spacing: Theme.spacingSm
    }
}
