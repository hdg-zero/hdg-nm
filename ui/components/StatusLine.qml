import QtQuick
import QtQuick.Layouts
import "../theme"

// État d'une connexion en couleur, suivi de précisions discrètes.
RowLayout {
    id: root

    property string status: ""
    property color tint: Theme.textSecondary
    property string detail: ""

    visible: status !== "" || detail !== ""
    Layout.fillWidth: true
    spacing: 0

    UiText {
        visible: text !== ""
        text: root.status
        color: root.tint
        font.pixelSize: Theme.fontSizeSmall
    }
    UiText {
        Layout.fillWidth: true
        text: (root.status !== "" && root.detail !== "" ? " · " : "") + root.detail
        muted: true
        font.pixelSize: Theme.fontSizeSmall
        font.features: ({ tnum: 1 })
    }
}
