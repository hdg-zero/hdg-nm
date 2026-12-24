pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import "../components"
import "../services"
import "../theme"

// Question posée au-dessus du reste : mot de passe, nom de la machine ou confirmation.
Card {
    id: root

    readonly property var question: Bridge.dialogKind === "prompt" || Bridge.dialogKind === "confirm" ? Bridge.dialog : null
    // Dernière question : la carte reste remplie pendant qu'elle s'efface.
    property var last: null
    readonly property bool confirms: last?.kind === "confirm"

    open: question !== null
    title: last?.title ?? ""
    text: last?.text ?? ""
    glyph: confirms ? Glyphs.info : last?.id === "hostname" ? Glyphs.computer : Glyphs.lock
    onDismissed: Bridge.request("cancel")

    onQuestionChanged: {
        if (question === null) {
            return;
        }
        const fresh = last?.id !== question.id || !visible;
        last = question;
        if (fresh) {
            for (let index = 0; index < fields.count; index++) {
                fields.itemAt(index).reset();
            }
            const first = fields.count > 0 ? fields.itemAt(0).entry : accept;
            first.forceActiveFocus();
        }
    }

    function answer() {
        const values = [];
        for (let index = 0; index < fields.count; index++) {
            values.push(fields.itemAt(index).entry.text);
        }
        Bridge.request("accept", { values: values });
    }

    Repeater {
        id: fields
        model: root.last?.fields?.length ?? 0

        ColumnLayout {
            id: line
            required property int index
            readonly property alias entry: input
            readonly property var field: root.last?.fields?.[index] ?? null

            function reset() {
                input.text = field?.value ?? "";
                input.revealed = false;
                input.selectAll();
            }

            Layout.fillWidth: true
            spacing: 6

            UiText {
                visible: fields.count > 1
                text: line.field?.label ?? ""
                secondary: true
            }
            InputField {
                id: input
                masked: line.field?.masked ?? false
                faulty: root.last?.error != null
                placeholderText: fields.count > 1 ? "" : line.field?.label ?? ""
                Accessible.name: line.field?.label ?? ""
                onAccepted: {
                    if (line.index + 1 < fields.count) {
                        fields.itemAt(line.index + 1).entry.forceActiveFocus();
                    } else {
                        root.answer();
                    }
                }
            }
        }
    }

    UiText {
        visible: root.last?.error != null
        Layout.fillWidth: true
        Layout.topMargin: -Theme.spacingSm
        horizontalAlignment: Text.AlignHCenter
        text: root.last?.error ?? ""
        color: Theme.danger
        font.pixelSize: Theme.fontSizeTiny
        wrapMode: Text.Wrap
        Accessible.role: Accessible.AlertMessage
    }

    RowLayout {
        Layout.alignment: Qt.AlignHCenter
        spacing: Theme.spacingSm

        PillButton {
            text: root.confirms ? qsTr("Plus tard") : qsTr("Annuler")
            onClicked: root.dismissed()
        }
        PillButton {
            id: accept
            primary: true
            text: root.last?.accept ?? ""
            onClicked: root.answer()
        }
    }
}
