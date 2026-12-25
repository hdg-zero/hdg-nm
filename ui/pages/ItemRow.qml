import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "../components"
import "../services"
import "../theme"

// Réseau, profil ou carte. Un clic ouvre le détail ; Espace ou le bouton connecte. Le bouton d'une ligne
// au repos n'apparaît qu'au survol ou au clavier.
AbstractButton {
    id: root

    required property string itemId
    readonly property var live: Bridge.items[itemId] ?? null
    // Dernier état connu : la ligne reste lisible pendant qu'elle disparaît.
    property var item: Bridge.blank
    readonly property bool navigable: true
    readonly property bool engaged: item.status !== "idle"
    readonly property string summary: [item.detail, item.caption].filter(part => part !== "").join(" · ")

    onLiveChanged: if (live !== null) item = live

    Layout.fillWidth: true
    // Le survol déborde un peu du texte, qui reste aligné sur le titre.
    Layout.leftMargin: -Theme.spacingMd
    Layout.rightMargin: -Theme.spacingMd
    leftPadding: Theme.spacingMd
    rightPadding: Theme.spacingMd
    implicitHeight: engaged ? 58 : 44
    focusPolicy: Qt.StrongFocus
    onClicked: Bridge.request("open", { id: itemId })
    Keys.onSpacePressed: if (item.action !== null) Bridge.request("activate", { id: itemId })
    Accessible.name: item.name
    Accessible.description: [item.state, summary].filter(part => part !== "").join(", ")

    HoverHandler {
        id: pointer
        cursorShape: Qt.PointingHandCursor
    }

    background: Rectangle {
        radius: Theme.radius
        color: pointer.hovered ? Theme.surface : "transparent"

        FocusRing { visible: root.visualFocus }
    }

    contentItem: RowLayout {
        spacing: Theme.spacingMd

        Glyph {
            size: 17
            text: Glyphs.item(root.item)
            color: root.engaged ? Theme.accent : Theme.textSecondary
        }
        ColumnLayout {
            Layout.fillWidth: true
            spacing: 3

            UiText {
                Layout.fillWidth: true
                text: root.item.name
                font.pixelSize: Theme.fontSizeName
                font.weight: root.engaged ? Font.Medium : Font.Normal
            }
            StatusLine {
                visible: root.engaged
                status: root.item.state
                tint: Theme.status(root.item)
                detail: [root.item.detail, ...root.item.highlights].filter(part => part !== "").join(" · ")
            }
        }
        Spinner {
            visible: root.item.status === "busy"
            size: 14
        }
        // Le bouton prend la place du résumé : rien ne bouge au survol.
        Item {
            implicitWidth: Math.max(root.engaged ? 0 : aside.implicitWidth, action.implicitWidth)
            Layout.maximumWidth: Math.max(root.width * 0.45, action.implicitWidth)
            implicitHeight: action.implicitHeight

            UiText {
                id: aside
                visible: !root.engaged && !action.visible
                anchors.fill: parent
                horizontalAlignment: Text.AlignRight
                verticalAlignment: Text.AlignVCenter
                text: root.summary
                muted: true
                font.pixelSize: Theme.fontSizeSmall
            }
            ActionButton {
                id: action
                visible: root.item.action !== null && (root.engaged || pointer.hovered || root.visualFocus)
                anchors.right: parent.right
                focusPolicy: Qt.NoFocus
                text: root.item.action ?? ""
                onClicked: Bridge.request("activate", { id: root.itemId })
            }
        }
    }
}
