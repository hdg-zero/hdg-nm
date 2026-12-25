import QtQuick
import QtQuick.Layouts
import "../services"
import "../theme"

// Titre d'une page, avec un retour facultatif et des actions à droite.
RowLayout {
    id: root

    property string title: ""
    // État mis en couleur, puis précisions.
    property string status: ""
    property color tint: Theme.textSecondary
    property string detail: ""
    // Page à laquelle ramène le bouton de retour.
    property string parentTitle: ""
    default property alias actions: actions.data

    signal returned()

    Layout.fillWidth: true
    spacing: Theme.spacingSm

    IconButton {
        visible: root.parentTitle !== ""
        Layout.leftMargin: -6
        Layout.alignment: Qt.AlignTop
        focus: visible
        glyph: Glyphs.back
        text: qsTr("Retour : %1").arg(root.parentTitle)
        onClicked: root.returned()
    }
    ColumnLayout {
        Layout.fillWidth: true
        spacing: Theme.spacingXs

        UiText {
            Layout.fillWidth: true
            text: root.title
            font.pixelSize: Theme.fontSizeTitle
            font.weight: Font.Medium
            Accessible.role: Accessible.Heading
        }
        StatusLine {
            status: root.status
            tint: root.tint
            detail: root.detail
        }
    }
    RowLayout {
        id: actions
        Layout.alignment: Qt.AlignTop
        spacing: Theme.spacingSm
    }
}
