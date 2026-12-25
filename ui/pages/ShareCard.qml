import QtQuick
import QtQuick.Layouts
import Quickshell
import "../components"
import "../services"
import "../theme"

// Partage d'un réseau : code QR lisible par un téléphone, et mot de passe à la demande.
Modal {
    id: root

    readonly property var current: Bridge.dialogKind === "share" ? Bridge.dialog : null
    property var last: null
    property bool revealed: false

    open: current !== null
    title: last?.title ?? ""
    text: qsTr("Scannez ce code pour rejoindre le réseau.")
    onDismissed: Bridge.request("cancel")
    onCurrentChanged: {
        if (current !== null) {
            last = current;
            revealed = false;
            close.forceActiveFocus();
        }
    }

    // Un mot de passe ne reste pas en mémoire après la fermeture.
    onVisibleChanged: if (!visible) last = null

    Rectangle {
        Layout.alignment: Qt.AlignHCenter
        implicitWidth: 228
        implicitHeight: 228
        radius: Theme.radius
        color: Theme.textPrimary
        Accessible.role: Accessible.Graphic
        Accessible.name: qsTr("Code QR")

        Canvas {
            id: code

            readonly property var rows: root.last?.rows ?? []
            // Modules entiers : des bords nets se lisent mieux.
            readonly property int cell: Math.floor(220 / Math.max(1, rows.length))

            anchors.centerIn: parent
            width: cell * rows.length
            height: width
            onRowsChanged: requestPaint()
            onPaint: {
                const context = getContext("2d");
                context.reset();
                context.fillStyle = Theme.accentInk;
                rows.forEach((row, y) => {
                    for (let x = 0; x < row.length; x++) {
                        if (row[x] === "1") {
                            context.fillRect(x * cell, y * cell, cell, cell);
                        }
                    }
                });
            }
        }
    }

    RowLayout {
        visible: (root.last?.password ?? "") !== ""
        Layout.alignment: Qt.AlignHCenter
        Layout.maximumWidth: parent.width
        spacing: Theme.spacingXs

        UiText {
            Layout.fillWidth: true
            text: root.revealed ? root.last?.password ?? "" : "••••••••••"
            wrapMode: Text.WrapAnywhere
            font.family: Theme.monoFontFamily
            Accessible.name: root.revealed ? text : qsTr("Mot de passe masqué")
        }
        IconButton {
            glyph: root.revealed ? Glyphs.hide : Glyphs.show
            text: root.revealed ? qsTr("Masquer") : qsTr("Montrer")
            onClicked: root.revealed = !root.revealed
        }
        IconButton {
            glyph: Glyphs.copy
            text: qsTr("Copier")
            onClicked: Quickshell.clipboardText = root.last?.password ?? ""
        }
    }

    actions: ActionButton {
        id: close
        text: qsTr("Fermer")
        onClicked: root.dismissed()
    }
}
