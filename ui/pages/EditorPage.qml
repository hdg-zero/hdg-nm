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

        RowLayout {
            Layout.fillWidth: true
            Layout.margins: Theme.spacingLg
            Layout.rightMargin: Theme.spacingXl
            spacing: Theme.spacingSm

            IconButton {
                focus: true
                glyph: Glyphs.back
                text: qsTr("Retour")
                onClicked: Bridge.request("cancel")
            }
            UiText {
                Layout.fillWidth: true
                text: root.editor?.title ?? ""
                font.pixelSize: Theme.fontSizeLarge
                font.weight: Font.DemiBold
                Accessible.role: Accessible.Heading
            }
            PillButton {
                primary: true
                enabled: root.editor?.modified ?? false
                text: qsTr("Enregistrer")
                onClicked: root.save()
            }
        }

        // Quitter avec des changements demande une confirmation.
        Rectangle {
            visible: root.editor?.leaving ?? false
            Layout.fillWidth: true
            Layout.leftMargin: Theme.spacingXl
            Layout.rightMargin: Theme.spacingXl
            Layout.bottomMargin: Theme.spacingMd
            implicitHeight: leaving.implicitHeight + 2 * Theme.spacingSm
            radius: Theme.radiusMedium
            color: Theme.withAlpha(Theme.warning, 0.08)
            border.width: 1
            border.color: Theme.withAlpha(Theme.warning, 0.35)
            Accessible.role: Accessible.AlertMessage
            Accessible.name: message.text

            RowLayout {
                id: leaving
                anchors.centerIn: parent
                width: parent.width - 2 * Theme.spacingMd
                spacing: Theme.spacingSm

                UiText {
                    id: message
                    Layout.fillWidth: true
                    text: qsTr("Abandonner les changements ?")
                    color: Theme.warning
                }
                PillButton {
                    danger: true
                    text: qsTr("Abandonner")
                    onClicked: Bridge.request("cancel")
                }
            }
        }

        ScrollColumn {
            id: view
            Layout.fillWidth: true
            Layout.fillHeight: true

            Repeater {
                model: ScriptModel { values: (root.editor?.sections ?? []).map(section => section.title) }

                Section {
                    id: section
                    required property string modelData

                    title: modelData

                    Repeater {
                        model: ScriptModel {
                            values: root.editor?.sections.find(other => other.title === section.modelData)
                                ?.fields.map(field => field.key) ?? []
                        }

                        EditorField {
                            required property string modelData
                            key: modelData
                            field: root.fields[modelData] ?? null
                            onAccepted: root.save()
                        }
                    }
                }
            }
        }
    }
}
