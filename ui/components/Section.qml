import QtQuick
import QtQuick.Layouts
import "../theme"

// Bloc de réglages ou d'informations sous un intitulé.
ColumnLayout {
    id: root

    property string title: ""
    default property alias content: body.data

    Layout.fillWidth: true
    spacing: Theme.spacingSm

    UiText {
        Layout.leftMargin: Theme.spacingXs
        text: root.title
        secondary: true
        font.pixelSize: Theme.fontSizeTiny
        font.weight: Font.Medium
        Accessible.role: Accessible.Heading
    }
    Rectangle {
        Layout.fillWidth: true
        implicitHeight: body.implicitHeight + 2 * Theme.spacingXs
        radius: Theme.radiusMedium
        color: Theme.fillSubtle
        border.width: 1
        border.color: Theme.fillSubtleEdge

        ColumnLayout {
            id: body
            x: Theme.spacingXs
            y: Theme.spacingXs
            width: parent.width - 2 * Theme.spacingXs
            spacing: 0
        }
    }
}
