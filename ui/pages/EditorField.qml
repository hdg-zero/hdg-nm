pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "../components"
import "../services"
import "../theme"

// Champ de l'éditeur : texte, mot de passe, choix ou interrupteur. L'explication apparaît avec la saisie.
ColumnLayout {
    id: root

    required property string key
    required property var field
    readonly property string input: field?.input ?? ""
    readonly property string error: field?.error ?? ""
    property bool expanded: false

    signal accepted()

    Layout.fillWidth: true
    spacing: Theme.spacingXs

    onFieldChanged: {
        // Le texte en cours de frappe est plus récent que l'état reçu.
        if (field && !entry.activeFocus && entry.text !== field.value) {
            entry.text = field.value;
        }
    }
    onErrorChanged: if (error !== "") entry.forceActiveFocus()

    SettingRow {
        visible: root.input === "toggle"
        Layout.fillWidth: true
        Layout.margins: Theme.spacingSm
        title: root.field?.label ?? ""
        detail: root.field?.hint ?? ""
        checked: root.field?.value === "Oui"
        onToggled: Bridge.request("toggle", { field: root.key })
    }

    ColumnLayout {
        visible: root.input === "text" || root.input === "secret"
        Layout.fillWidth: true
        Layout.margins: Theme.spacingSm
        spacing: 6

        UiText {
            text: root.field?.label ?? ""
            secondary: true
        }
        InputField {
            id: entry
            masked: root.input === "secret"
            faulty: root.error !== ""
            Accessible.name: root.field?.label ?? ""
            Accessible.description: root.field?.hint ?? ""
            onTextEdited: Bridge.request("set-text", { field: root.key, value: text })
            onAccepted: root.accepted()
        }
        UiText {
            visible: entry.activeFocus || root.error !== ""
            Layout.fillWidth: true
            text: root.error !== "" ? root.error : root.field?.hint ?? ""
            color: root.error !== "" ? Theme.danger : Theme.textSecondary
            font.pixelSize: Theme.fontSizeTiny
            wrapMode: Text.Wrap
        }
    }

    // La liste s'ouvre sur place, sous le choix retenu.
    ColumnLayout {
        visible: root.input === "choice"
        Layout.fillWidth: true
        spacing: 0

        AbstractButton {
            id: choice
            Layout.fillWidth: true
            focusPolicy: Qt.StrongFocus
            hoverEnabled: true
            padding: Theme.spacingSm
            Accessible.role: Accessible.ComboBox
            Accessible.name: (root.field?.label ?? "") + " : " + (root.field?.value ?? "")
            onClicked: root.expanded = !root.expanded

            HoverHandler { cursorShape: Qt.PointingHandCursor }

            background: Rectangle {
                radius: Theme.radiusSmall
                color: choice.pressed ? Theme.active : choice.hovered ? Theme.hover : "transparent"
                border.width: choice.visualFocus ? 2 : 0
                border.color: Theme.accent
            }
            contentItem: RowLayout {
                spacing: Theme.spacingSm

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 2

                    UiText {
                        text: root.field?.label ?? ""
                        secondary: true
                    }
                    UiText {
                        Layout.fillWidth: true
                        text: root.field?.value ?? ""
                        font.pixelSize: Theme.fontSizeRegular
                    }
                }
                Glyph {
                    text: Glyphs.expand
                    rotation: root.expanded ? 180 : 0

                    Behavior on rotation {
                        NumberAnimation { duration: Theme.animDurationFast; easing.type: Theme.easingType }
                    }
                }
            }
        }

        Repeater {
            model: root.expanded ? root.field?.options ?? [] : []

            ChoiceRow {
                required property string modelData
                required property int index
                text: modelData
                current: modelData === root.field?.value
                onClicked: {
                    Bridge.request("choose", { field: root.key, index: index });
                    choice.forceActiveFocus();
                    root.expanded = false;
                }
            }
        }
    }
}
