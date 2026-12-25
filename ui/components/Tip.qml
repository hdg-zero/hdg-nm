import QtQuick
import QtQuick.Controls.Basic
import "../theme"

// Infobulle.
ToolTip {
    delay: 500
    font.family: Theme.fontFamily
    font.pixelSize: Theme.fontSizeSmall
    palette.toolTipText: Theme.textPrimary
    background: Rectangle {
        radius: Theme.radius
        color: Theme.controlHover
    }
}
