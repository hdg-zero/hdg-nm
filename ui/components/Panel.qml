import QtQuick
import QtQuick.Layouts
import "../theme"

// Panneau bordé, avec un titre facultatif.
Rectangle {
    id: root

    property string title: ""
    default property alias content: body.data
    property alias spacing: body.spacing

    Layout.fillWidth: true
    implicitHeight: body.implicitHeight + 2 * Theme.spacingMd
    radius: Theme.radiusCard
    color: Theme.card
    border.width: 1
    border.color: Theme.line

    ColumnLayout {
        id: body
        x: Theme.spacingMd
        y: Theme.spacingMd
        width: parent.width - 2 * Theme.spacingMd
        spacing: Theme.spacingSm

        UiText {
            visible: root.title !== ""
            Layout.fillWidth: true
            text: root.title
            font.weight: Font.Medium
            Accessible.role: Accessible.Heading
        }
    }
}
