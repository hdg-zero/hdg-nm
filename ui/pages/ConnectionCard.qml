import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "../components"
import "../services"
import "../theme"

// Connexion active ou carte réseau : son état, ses valeurs clés et son action. Un clic ouvre le détail.
AbstractButton {
    id: root

    required property string itemId
    readonly property var live: Bridge.items[itemId] ?? null
    // Dernier état connu : la carte reste lisible pendant qu'elle disparaît.
    property var item: Bridge.blank
    readonly property bool navigable: true
    readonly property bool wide: width > 560

    onLiveChanged: if (live !== null) item = live

    Layout.fillWidth: true
    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    padding: Theme.spacingMd
    onClicked: Bridge.request("open", { id: itemId })
    Keys.onSpacePressed: if (item.action !== null) Bridge.request("activate", { id: itemId })
    Accessible.name: item.name
    Accessible.description: item.detail + ", " + item.state

    HoverHandler { cursorShape: Qt.PointingHandCursor }

    background: Rectangle {
        radius: Theme.radiusCard
        color: Theme.card
        border.width: 1
        border.color: root.visualFocus ? Theme.accent : root.hovered ? Theme.lineStrong : Theme.line
    }

    contentItem: ColumnLayout {
        spacing: 10

        RowLayout {
            Layout.fillWidth: true
            spacing: Theme.spacingSm

            Glyph {
                size: 18
                text: Glyphs.item(root.item)
                color: root.item.status === "idle" ? Theme.textSecondary : Theme.accent
            }
            UiText {
                Layout.fillWidth: !root.wide
                Layout.maximumWidth: root.wide ? root.width * 0.4 : Number.POSITIVE_INFINITY
                text: root.item.name
                font.pixelSize: Theme.fontSizeHeading
                font.weight: Font.Medium
            }
            Badge {
                visible: root.wide
                Layout.leftMargin: 2
                text: root.item.detail
            }
            UiText {
                visible: root.wide
                Layout.fillWidth: true
                text: root.item.caption
                muted: true
                font.family: Theme.monoFontFamily
                font.pixelSize: Theme.fontSizeMono
            }
            Spinner {
                visible: root.item.status === "busy"
                size: 14
            }
            StateBadge { item: root.item }
            ActionButton {
                visible: root.item.action !== null
                focusPolicy: Qt.NoFocus
                text: root.item.action ?? ""
                onClicked: Bridge.request("activate", { id: root.itemId })
            }
        }
        Metrics {
            visible: root.item.metrics.length > 0
            Layout.fillWidth: true
            values: root.item.metrics
        }
    }
}
