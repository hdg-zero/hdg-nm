import QtQuick
import "../theme"

// Jauge horizontale, de 0 à 1.
Rectangle {
    id: root

    property real value: 0
    property color tint: Theme.accent

    implicitWidth: 120
    implicitHeight: 5
    radius: height / 2
    color: Theme.line
    Accessible.ignored: true

    Rectangle {
        width: Math.max(root.height, root.width * Math.min(1, root.value))
        height: root.height
        radius: root.radius
        color: root.tint
    }
}
