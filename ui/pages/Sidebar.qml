pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import "../components"
import "../services"
import "../theme"

// Barre latérale : les vues. Étroite, elle ne garde que les pictogrammes.
ColumnLayout {
    id: root

    property string view: ""
    property bool compact: false

    signal selected(string view)

    spacing: Theme.spacingXs

    RowLayout {
        Layout.topMargin: Theme.spacingLg
        Layout.leftMargin: root.compact ? 14 : Theme.spacingLg
        Layout.bottomMargin: Theme.spacingLg
        spacing: 10

        Logo {}
        UiText {
            visible: !root.compact
            text: "hdg-nm"
            font.pixelSize: Theme.fontSizeHeading
            font.weight: Font.Medium
        }
    }
    Repeater {
        model: Bridge.views

        NavItem {
            required property var modelData

            Layout.leftMargin: 12
            implicitWidth: root.compact ? 36 : 176
            glyph: Glyphs.views[modelData.name]
            text: modelData.title
            current: root.view === modelData.name
            compact: root.compact
            onClicked: root.selected(modelData.name)
        }
    }
    Item { Layout.fillHeight: true }
}
