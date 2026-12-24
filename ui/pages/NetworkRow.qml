import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "../components"
import "../services"
import "../theme"

// Ligne d'un réseau, d'un profil ou d'un appareil. Un clic ouvre le détail ; le bouton connecte ou déconnecte.
AbstractButton {
    id: root

    required property string itemId
    property bool selected: false
    readonly property var live: Bridge.items[itemId] ?? null
    // Dernier état connu : la ligne reste lisible pendant qu'elle disparaît.
    property var item: ({ name: "", detail: "", kind: "other", bars: null, locked: false, status: "idle", action: null })
    readonly property bool active: item.status === "active"
    readonly property bool busy: item.status === "busy"

    onLiveChanged: if (live !== null) item = live

    focusPolicy: Qt.NoFocus
    hoverEnabled: true
    leftPadding: Theme.spacingMd
    rightPadding: Theme.spacingMd
    implicitHeight: 60
    onClicked: Bridge.request("open", { id: itemId })
    Accessible.name: item.name
    Accessible.description: item.detail + (active ? qsTr(", connecté") : "")

    HoverHandler { cursorShape: Qt.PointingHandCursor }

    background: Rectangle {
        radius: Theme.radiusMedium
        color: root.pressed ? Theme.active : root.hovered ? Theme.hover : "transparent"

        SelectionLens {
            anchors.fill: parent
            radius: Theme.radiusMedium
            shown: root.active || root.selected
        }

        Behavior on color { ColorAnimation { duration: Theme.animDurationFast; easing.type: Theme.easingType } }
    }

    contentItem: RowLayout {
        spacing: Theme.spacingMd

        Glyph {
            size: 22
            text: Glyphs.item(root.item)
            color: root.active ? Theme.accent : Theme.textSecondary
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 1

            UiText {
                Layout.fillWidth: true
                text: root.item.name
                font.pixelSize: Theme.fontSizeRegular
                font.weight: Font.Medium
            }
            UiText {
                Layout.fillWidth: true
                secondary: true
                font.pixelSize: Theme.fontSizeTiny
                text: root.item.detail
            }
        }

        Glyph {
            visible: root.item.locked && !root.busy
            size: 13
            text: Glyphs.lock
        }
        Spinner {
            visible: root.busy
            Layout.rightMargin: 7
        }
        PillButton {
            visible: root.item.action !== null && (root.busy ? root.hovered || root.selected
                : root.hovered || root.selected || !root.active)
            focusPolicy: Qt.NoFocus
            text: root.item.action ?? ""
            onClicked: Bridge.request("activate", { id: root.itemId })
        }
    }
}
