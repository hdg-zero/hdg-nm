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
    implicitHeight: 38
    leftPadding: Theme.spacingMd
    rightPadding: masked ? 42 : Theme.spacingMd
    echoMode: masked && !revealed ? TextInput.Password : TextInput.Normal
    inputMethodHints: masked ? Qt.ImhSensitiveData | Qt.ImhNoPredictiveText : Qt.ImhNoPredictiveText
    selectByMouse: true
    color: Theme.textPrimary
    placeholderTextColor: Theme.textDisabled
    selectionColor: Theme.accent
    selectedTextColor: Theme.accentInk
    font.family: Theme.fontFamily
    font.pixelSize: Theme.fontSizeRegular

    background: Rectangle {
        radius: Theme.radiusSmall
        color: Theme.fillSubtle
        border.width: root.activeFocus ? 2 : 1
        border.color: root.faulty ? Theme.danger : root.activeFocus ? Theme.accent : Theme.rim
    }

    IconButton {
        visible: root.masked
        anchors.right: parent.right
        anchors.rightMargin: 3
        anchors.verticalCenter: parent.verticalCenter
        glyph: root.revealed ? Glyphs.hide : Glyphs.show
        text: root.revealed ? qsTr("Masquer") : qsTr("Montrer")
        onClicked: root.revealed = !root.revealed
    }
}
