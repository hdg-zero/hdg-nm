pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "../components"
import "../services"
import "../theme"

// Champ de l'éditeur : texte, mot de passe, choix ou interrupteur. L'intitulé est à gauche, ou au-dessus
// si la place manque. L'explication apparaît avec la saisie.
GridLayout {
    id: root

    required property string key
    required property var field
    property bool wide: true
    readonly property string input: field?.input ?? ""
    readonly property string error: field?.error ?? ""
    property bool expanded: false

    signal accepted()

    Layout.fillWidth: true
    columns: wide ? 2 : 1
    columnSpacing: Theme.spacingMd
    rowSpacing: 5

    onFieldChanged: {
        // Le texte en cours de frappe est plus récent que l'état reçu.
        if (field && !entry.activeFocus && entry.text !== field.value) {
            entry.text = field.value;
        }
    }
    onErrorChanged: if (error !== "") entry.forceActiveFocus()

    SettingRow {
        visible: root.input === "toggle"
        Layout.columnSpan: root.columns
        title: root.field?.label ?? ""
        detail: root.field?.hint ?? ""
        checked: root.field?.value === "Oui"
        onToggled: Bridge.request("toggle", { field: root.key })
    }

    UiText {
        visible: root.input !== "toggle"
        Layout.preferredWidth: 170
        Layout.alignment: Qt.AlignTop
        Layout.topMargin: root.wide ? 8 : 0
        text: root.field?.label ?? ""
        secondary: true
    }

    ColumnLayout {
        visible: root.input === "text" || root.input === "secret"
        Layout.fillWidth: true
        spacing: 5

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
            color: root.error !== "" ? Theme.danger : Theme.textMuted
            font.pixelSize: Theme.fontSizeSmall
            wrapMode: Text.Wrap
        }
    }

    // La liste s'ouvre sur place, sous le choix retenu.
    Rectangle {
        visible: root.input === "choice"
        Layout.fillWidth: true
        implicitHeight: options.implicitHeight + 2
        radius: Theme.radiusControl
        color: Theme.canvas
        border.width: 1
        border.color: choice.visualFocus ? Theme.accent : Theme.lineStrong

        ColumnLayout {
            id: options
            x: 1
            y: 1
            width: parent.width - 2
            spacing: 0

            AbstractButton {
                id: choice
                Layout.fillWidth: true
                focusPolicy: Qt.StrongFocus
                hoverEnabled: true
                implicitHeight: 30
                leftPadding: 9
                rightPadding: 7
                Accessible.role: Accessible.ComboBox
                Accessible.name: (root.field?.label ?? "") + " : " + (root.field?.value ?? "")
                onClicked: root.expanded = !root.expanded

                HoverHandler { cursorShape: Qt.PointingHandCursor }

                contentItem: RowLayout {
                    UiText {
                        Layout.fillWidth: true
                        text: root.field?.value ?? ""
                    }
                    Glyph {
                        text: root.expanded ? Glyphs.collapse : Glyphs.expand
                        color: choice.hovered ? Theme.textPrimary : Theme.textSecondary
                    }
                }
            }
            Rule { visible: root.expanded }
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
}
