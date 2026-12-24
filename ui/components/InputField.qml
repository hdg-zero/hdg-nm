import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "../services"
import "../theme"

// Champ de saisie d'une ligne. `masked` cache un mot de passe, avec un bouton pour le montrer.
TextField {
    id: root

    property bool masked: false
    property bool revealed: false
    property bool faulty: false

    Layout.fillWidth: true
    implicitHeight: 32
    leftPadding: 10
    rightPadding: masked ? 36 : 10
    echoMode: masked && !revealed ? TextInput.Password : TextInput.Normal
    inputMethodHints: masked ? Qt.ImhSensitiveData | Qt.ImhNoPredictiveText : Qt.ImhNoPredictiveText
    selectByMouse: true
    color: Theme.textPrimary
    placeholderTextColor: Theme.textMuted
    selectionColor: Theme.accent
    selectedTextColor: Theme.accentInk
    font.family: Theme.fontFamily
    font.pixelSize: Theme.fontSizeBody

    background: Rectangle {
        radius: Theme.radiusControl
        color: Theme.canvas
        border.width: 1
        border.color: root.faulty ? Theme.danger : root.activeFocus ? Theme.accent : Theme.lineStrong
    }

    IconButton {
        visible: root.masked
        anchors.right: parent.right
        anchors.rightMargin: 2
        anchors.verticalCenter: parent.verticalCenter
        glyph: root.revealed ? Glyphs.hide : Glyphs.show
        text: root.revealed ? qsTr("Masquer") : qsTr("Montrer")
        onClicked: root.revealed = !root.revealed
    }
}
