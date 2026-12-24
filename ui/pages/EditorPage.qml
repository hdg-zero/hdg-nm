pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import "../components"
import "../services"
import "../theme"

// Éditeur de profil. Les champs, leur validation et leur visibilité viennent de hdg-nm.
Page {
    id: root

    // Dernier état connu : la page reste remplie pendant qu'elle se retire.
    property var editor: null
    readonly property var current: Bridge.dialogKind === "editor" ? Bridge.dialog : null
    readonly property var fields: {
        const fields = {};
        for (const section of editor?.sections ?? []) {
            for (const field of section.fields) {
                fields[field.key] = field;
            }
        }
        return fields;
    }

    shown: current !== null
    onCurrentChanged: if (current !== null) editor = current
    onShownChanged: if (shown) view.contentY = 0

    function save() {
        Bridge.request("accept");
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        PageTitle {
            Layout.margins: Theme.spacingLg
            Layout.bottomMargin: 0
            focus: true
            title: root.editor?.title ?? ""
            detail: root.editor?.leaving ? "" : qsTr("Ctrl+S enregistre, Échap revient")
            parentTitle: qsTr("abandonner")
            onReturned: Bridge.request("cancel")

            // Quitter avec des changements demande une confirmation.
            UiText {
                visible: root.editor?.leaving ?? false
                text: qsTr("Abandonner les changements ?")
                color: Theme.warning
                Accessible.role: Accessible.AlertMessage
            }
            ActionButton {
                visible: root.editor?.leaving ?? false
                danger: true
                text: qsTr("Abandonner")
                onClicked: Bridge.request("cancel")
            }
            ActionButton {
                primary: true
                enabled: root.editor?.modified ?? false
                text: qsTr("Enregistrer")
                onClicked: root.save()
            }
        }

        ScrollColumn {
            id: view
            Layout.fillWidth: true
            Layout.fillHeight: true

            Repeater {
                model: ScriptModel { values: (root.editor?.sections ?? []).map(section => section.title) }

                Panel {
                    id: section
                    required property string modelData

                    title: modelData
                    spacing: Theme.spacingMd

                    Repeater {
                        model: ScriptModel {
                            values: root.editor?.sections.find(other => other.title === section.modelData)
                                ?.fields.map(field => field.key) ?? []
                        }

                        EditorField {
                            required property string modelData
                            key: modelData
                            field: root.fields[modelData] ?? null
                            wide: root.width > 560
                            onAccepted: root.save()
                        }
                    }
                }
            }
        }
    }
}
