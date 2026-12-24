import QtQuick
import QtQuick.Layouts
import "../components"
import "../services"
import "../theme"

// Résultat de la dernière action, en bas de la page.
Rectangle {
    id: root

    readonly property var notice: Bridge.state.notice
    // Dernier message : il reste lisible pendant qu'il s'efface.
    property var last: null
    readonly property bool shown: notice !== null || (hover.hovered && last !== null)
    readonly property color tint: ({ error: Theme.danger, success: Theme.success })[last?.level] ?? Theme.accent

    onNoticeChanged: if (notice !== null) last = notice

    anchors.horizontalCenter: parent.horizontalCenter
    anchors.bottom: parent.bottom
    anchors.bottomMargin: Theme.spacingLg
    visible: opacity > 0
    opacity: shown ? 1 : 0
    width: Math.min(parent.width - 2 * Theme.spacingLg, content.implicitWidth + 24)
    height: content.height + 18
    radius: 8
    color: Theme.card
    border.width: 1
    border.color: Theme.withAlpha(tint, 0.45)
    Accessible.role: Accessible.AlertMessage
    Accessible.name: last?.text ?? ""

    Behavior on opacity { NumberAnimation { duration: Theme.animDuration } }

    HoverHandler { id: hover }
    TapHandler { onTapped: Bridge.request("dismiss") }

    RowLayout {
        id: content
        anchors.centerIn: parent
        width: parent.width - 24
        spacing: Theme.spacingSm

        Glyph {
            size: 14
            text: ({ error: Glyphs.warning, success: Glyphs.check })[root.last?.level] ?? Glyphs.info
            color: root.tint
        }
        UiText {
            Layout.fillWidth: true
            text: root.last?.text ?? ""
            wrapMode: Text.Wrap
            maximumLineCount: 5
        }
    }
}
