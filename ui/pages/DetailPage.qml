pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import "../components"
import "../services"
import "../theme"

// Détail d'une ligne : connexion, débit, informations et réglages.
Page {
    id: root

    // Dernier état connu : la page reste remplie pendant qu'elle se retire.
    property var item: null
    property bool confirming: false
    readonly property var current: Bridge.opened
    readonly property bool active: item?.status === "active"
    readonly property bool busy: item?.status === "busy"

    shown: current !== null
    onCurrentChanged: {
        if (current === null) {
            return;
        }
        if (item?.id !== current.id) {
            confirming = false;
            view.contentY = 0;
        }
        item = current;
    }

    IconButton {
        x: Theme.spacingLg
        y: Theme.spacingLg
        z: 1
        focus: true
        glyph: Glyphs.back
        text: qsTr("Retour")
        onClicked: Bridge.request("open", { id: null })
    }

    ScrollColumn {
        id: view
        anchors.fill: parent
        anchors.topMargin: Theme.spacingLg
        visible: root.item !== null

        // --- Identité ------------------------------------------------------------------------
        Rectangle {
            Layout.alignment: Qt.AlignHCenter
            Layout.topMargin: Theme.spacingSm
            implicitWidth: 96
            implicitHeight: 96
            radius: 48
            color: Theme.fillSubtle

            SelectionLens {
                anchors.fill: parent
                shown: root.active
            }
            Glyph {
                anchors.centerIn: parent
                size: 42
                text: root.item ? Glyphs.item(root.item) : ""
                color: root.active ? Theme.accent : Theme.textSecondary
            }
            GlassRim {
                anchors.fill: parent
                radius: 48
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2

            UiText {
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignHCenter
                text: root.item?.name ?? ""
                font.pixelSize: Theme.fontSizeHeader
                font.weight: Font.DemiBold
                wrapMode: Text.WrapAtWordBoundaryOrAnywhere
                maximumLineCount: 2
                Accessible.role: Accessible.Heading
            }
            UiText {
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignHCenter
                secondary: true
                text: root.item?.state ?? ""
            }
        }

        RowLayout {
            Layout.alignment: Qt.AlignHCenter
            spacing: Theme.spacingSm

            PillButton {
                visible: root.item?.action != null || root.busy
                primary: !root.active && !root.busy
                busy: root.busy
                enabled: root.item?.action != null
                text: root.item?.action ?? qsTr("Déconnexion…")
                onClicked: Bridge.request("activate", { id: root.item.id })
            }
            PillButton {
                visible: root.item?.profile != null
                glyph: Glyphs.edit
                text: qsTr("Modifier")
                onClicked: Bridge.request("edit", { id: root.item.id })
            }
            PillButton {
                visible: root.item?.profile?.shareable ?? false
                glyph: Glyphs.share
                text: qsTr("Partager")
                onClicked: Bridge.request("share", { id: root.item.id })
            }
        }

        // --- Débit ---------------------------------------------------------------------------
        Section {
            visible: root.item?.traffic != null
            title: qsTr("Débit")

            RowLayout {
                Layout.fillWidth: true
                Layout.margins: Theme.spacingSm
                spacing: Theme.spacingLg

                Repeater {
                    model: [
                        { key: "received", glyph: Glyphs.receive, label: qsTr("Réception"), color: Theme.accent },
                        { key: "sent", glyph: Glyphs.send, label: qsTr("Envoi"), color: Theme.success }
                    ]

                    ColumnLayout {
                        id: flow
                        required property var modelData
                        readonly property var series: root.item?.traffic?.[modelData.key] ?? null

                        Layout.fillWidth: true
                        Layout.preferredWidth: 1
                        spacing: Theme.spacingXs

                        RowLayout {
                            spacing: Theme.spacingXs

                            Glyph {
                                size: 13
                                text: flow.modelData.glyph
                                color: flow.modelData.color
                            }
                            UiText {
                                Layout.fillWidth: true
                                text: flow.modelData.label
                                secondary: true
                                font.pixelSize: Theme.fontSizeTiny
                            }
                        }
                        UiText {
                            Layout.fillWidth: true
                            text: flow.series?.label ?? ""
                            font.pixelSize: Theme.fontSizeMedium
                            font.weight: Font.Medium
                            font.features: ({ tnum: 1 })
                        }
                        Sparkline {
                            Layout.fillWidth: true
                            values: flow.series?.values ?? []
                            color: flow.modelData.color
                        }
                    }
                }
            }
        }

        // --- Réglages --------------------------------------------------------------------------
        Section {
            visible: root.item?.profile != null
            title: qsTr("Réglages")

            SettingRow {
                Layout.fillWidth: true
                Layout.margins: Theme.spacingSm
                title: qsTr("Connexion automatique")
                detail: qsTr("Se connecter dès que le réseau est disponible.")
                checked: root.item?.profile?.autoconnect ?? false
                onToggled: Bridge.request("toggle-autoconnect", { id: root.item.id })
            }
        }

        // --- Informations ------------------------------------------------------------------------
        Repeater {
            model: root.item?.sections.length ?? 0

            Section {
                id: section
                required property int index
                readonly property var facts: root.item?.sections[index] ?? null

                title: facts?.title ?? ""

                Repeater {
                    model: section.facts?.rows.length ?? 0

                    InfoRow {
                        required property int index
                        label: section.facts?.rows[index]?.[0] ?? ""
                        value: section.facts?.rows[index]?.[1] ?? ""
                    }
                }
            }
        }

        // Oublier demande une confirmation : le mot de passe sera à saisir de nouveau.
        RowLayout {
            visible: root.item?.profile != null
            Layout.alignment: Qt.AlignHCenter
            spacing: Theme.spacingSm

            PillButton {
                danger: true
                glyph: Glyphs.remove
                text: root.confirming ? qsTr("Confirmer la suppression") : qsTr("Supprimer ce profil")
                onClicked: {
                    if (!root.confirming) {
                        root.confirming = true;
                        return;
                    }
                    root.confirming = false;
                    Bridge.request("forget", { id: root.item.id });
                    Bridge.request("open", { id: null });
                }
            }
            PillButton {
                visible: root.confirming
                text: qsTr("Annuler")
                onClicked: root.confirming = false
            }
        }
    }
}
