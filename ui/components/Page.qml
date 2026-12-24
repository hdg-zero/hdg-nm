import QtQuick
import "../theme"

// Page de la zone centrale. Une seule est affichée à la fois.
FocusScope {
    id: root

    property bool shown: true

    anchors.fill: parent
    visible: opacity > 0
    enabled: shown
    opacity: shown ? 1 : 0
    // Le clavier suit la page affichée.
    onShownChanged: if (shown) forceActiveFocus()

    // L'ancienne page s'efface aussitôt : deux textes ne se superposent jamais.
    Behavior on opacity {
        enabled: root.shown
        NumberAnimation { duration: Theme.animDuration }
    }
}
