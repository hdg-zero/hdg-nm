import QtQuick
import "../theme"

// Étiquette d'état : bord et fond teintés de la couleur du texte.
Rectangle {
    id: root

    property string text: ""
    property color tint: Theme.textSecondary

    implicitWidth: label.implicitWidth + 16
    implicitHeight: 20
    radius: 10
    color: Theme.withAlpha(tint, 0.10)
    border.width: 1
    border.color: Theme.withAlpha(tint, 0.35)

    UiText {
        id: label
        anchors.centerIn: parent
        width: Math.min(implicitWidth, root.width - 16)
        text: root.text
        color: root.tint
        font.pixelSize: Theme.fontSizeSmall
        font.weight: Font.Medium
    }
}
