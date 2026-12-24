import QtQuick
import "../theme"

// Page plein cadre. Elle entre par la droite et s'efface quand une autre la recouvre.
FocusScope {
    id: root

    property bool shown: true
    property bool covered: false

    width: parent.width
    height: parent.height
    x: !shown ? width : covered ? -width * 0.25 : 0
    opacity: covered ? 0 : 1
    visible: x < width && opacity > 0
    enabled: shown && !covered
    // Le clavier suit la page affichée.
    onEnabledChanged: if (enabled) forceActiveFocus()

    Behavior on x { NumberAnimation { duration: Theme.animDurationSlow; easing.type: Theme.easingType } }
    Behavior on opacity { NumberAnimation { duration: Theme.animDurationFast } }
}
