import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "../theme"

// Colonne défilante. L'élément qui reçoit le clavier reste toujours visible.
Flickable {
    id: root

    default property alias content: column.data
    property alias spacing: column.spacing
    readonly property Item focused: Window.activeFocusItem

    contentHeight: column.implicitHeight + 2 * Theme.spacingXl
    boundsBehavior: Flickable.StopAtBounds
    clip: true
    onFocusedChanged: reveal(focused)

    function reveal(item) {
        for (let parent = item; parent !== column; parent = parent.parent) {
            if (!parent) {
                return;
            }
        }
        const top = item.mapToItem(contentItem, 0, 0).y - Theme.spacingXl;
        const bottom = top + item.height + 2 * Theme.spacingXl;
        const limit = Math.max(0, contentHeight - height);
        if (top < contentY) {
            contentY = Math.max(0, top);
        } else if (bottom > contentY + height) {
            contentY = Math.min(limit, bottom - height);
        }
    }

    ScrollBar.vertical: ScrollBar {
        id: bar
        width: 6
        policy: ScrollBar.AsNeeded
        contentItem: Rectangle {
            radius: 3
            color: Theme.active
            opacity: bar.active && bar.size < 1 ? 1 : 0

            Behavior on opacity { NumberAnimation { duration: Theme.animDurationSlow } }
        }
    }

    ColumnLayout {
        id: column
        x: Theme.spacingXl
        width: root.width - 2 * Theme.spacingXl
        spacing: Theme.spacingLg
    }
}
