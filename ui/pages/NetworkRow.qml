import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "../components"
import "../services"
import "../theme"

// Réseau ou profil au repos. Un clic ouvre le détail ; Espace ou le bouton connecte.
AbstractButton {
    id: root

    required property string itemId
    readonly property var live: Bridge.items[itemId] ?? null
    // Dernier état connu : la ligne reste lisible pendant qu'elle disparaît.
    property var item: Bridge.blank
    readonly property bool navigable: true
    readonly property bool wide: width > 560

    onLiveChanged: if (live !== null) item = live

    Layout.fillWidth: true
    // Le survol déborde un peu du texte, qui reste aligné sur le titre du panneau.
    Layout.leftMargin: -Theme.spacingSm
    Layout.rightMargin: -Theme.spacingSm
    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    leftPadding: Theme.spacingSm
    rightPadding: Theme.spacingSm
    implicitHeight: 48
    onClicked: Bridge.request("open", { id: itemId })
    Keys.onSpacePressed: if (item.action !== null) Bridge.request("activate", { id: itemId })
    Accessible.name: item.name
    Accessible.description: item.detail

    HoverHandler { cursorShape: Qt.PointingHandCursor }

    background: Rectangle {
        radius: 8
        color: root.hovered ? Theme.elevated : "transparent"

        FocusRing {
            radius: 8
            visible: root.visualFocus
        }
    }

    contentItem: RowLayout {
        spacing: Theme.spacingMd

        Glyph {
            Layout.rightMargin: -4
            size: 16
            text: Glyphs.item(root.item)
        }
        ColumnLayout {
            Layout.fillWidth: true
            Layout.preferredWidth: 3
            spacing: 1

            UiText {
                Layout.fillWidth: true
                text: root.item.name
                font.pixelSize: Theme.fontSizeName
            }
            UiText {
                visible: text !== ""
                Layout.fillWidth: true
                text: root.wide ? root.item.caption
                    : [root.item.caption, root.item.detail].filter(part => part !== "").join(" · ")
                muted: true
                font.family: Theme.monoFontFamily
                font.pixelSize: Theme.fontSizeMono
            }
        }
        RowLayout {
            visible: root.wide && root.item.strength !== null
            spacing: 10

            Meter {
                implicitWidth: 110
                value: (root.item.strength ?? 0) / 100
                tint: root.item.bars <= 1 ? Theme.warning : Theme.accent
            }
            UiText {
                Layout.preferredWidth: 36
                text: qsTr("%1 %").arg(root.item.strength ?? 0)
                secondary: true
                font.pixelSize: Theme.fontSizeSmall
                font.features: ({ tnum: 1 })
            }
        }
        RowLayout {
            visible: root.wide
            Layout.fillWidth: true
            Layout.preferredWidth: 2
            spacing: 6

            Glyph {
                visible: root.item.locked
                size: 12
                text: Glyphs.lock
                color: Theme.textMuted
            }
            UiText {
                Layout.fillWidth: true
                text: root.item.detail
                secondary: true
                font.pixelSize: Theme.fontSizeSmall
            }
        }
        // Place réservée : les colonnes restent alignées d'une ligne à l'autre.
        Item {
            implicitWidth: root.wide ? 92 : button.width
            implicitHeight: button.height

            ActionButton {
                id: button
                anchors.right: parent.right
                visible: root.item.action !== null
                focusPolicy: Qt.NoFocus
                text: root.item.action ?? ""
                onClicked: Bridge.request("activate", { id: root.itemId })
            }
        }
    }
}
