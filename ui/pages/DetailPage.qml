pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import "../components"
import "../services"
import "../theme"

// Détail d'une ligne : connexion, débit, informations et réglages.
Page {
    id: root

    // Vue à laquelle ramène le retour.
    property string parentTitle: ""
    // Dernier état connu : la page reste remplie pendant qu'elle se retire.
    property var item: null
    property bool confirming: false
    readonly property var current: Bridge.opened
    readonly property bool active: item?.status === "active"
    readonly property bool busy: item?.status === "busy"
    readonly property bool wide: width > 640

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

    // Panneaux empilés dans une colonne, dans l'ordre de `names`.
    component Facts: ColumnLayout {
        id: facts

        property var names: []
        readonly property var sections: (root.item?.sections ?? []).filter(section => names.includes(section.title))

        visible: sections.length > 0
        Layout.fillWidth: true
        Layout.preferredWidth: 1
        Layout.alignment: Qt.AlignTop
        spacing: Theme.spacingMd

        Repeater {
            model: facts.sections.length

            Panel {
                id: section
                required property int index
                readonly property var rows: facts.sections[index]?.rows ?? []

                spacing: 0
                title: facts.sections[index]?.title ?? ""

                Item { implicitHeight: 5 }
                Repeater {
                    model: section.rows.length

                    InfoRow {
                        required property int index
                        label: section.rows[index]?.[0] ?? ""
                        value: section.rows[index]?.[1] ?? ""
                    }
                }
            }
        }
    }

    ScrollColumn {
        id: view
        anchors.fill: parent
        visible: root.item !== null

        PageTitle {
            focus: true
            title: root.item?.name ?? ""
            detail: [root.item?.detail, root.item?.caption].filter(part => part).join(" · ")
            parentTitle: root.parentTitle
            onReturned: Bridge.request("open", { id: null })

            StateBadge {
                visible: root.wide && text !== ""
                item: root.item
            }
            ActionButton {
                visible: root.wide && root.item?.profile != null
                glyph: Glyphs.edit
                text: qsTr("Modifier")
                onClicked: Bridge.request("edit", { id: root.item.id })
            }
            IconButton {
                visible: !root.wide && root.item?.profile != null
                glyph: Glyphs.edit
                text: qsTr("Modifier")
                onClicked: Bridge.request("edit", { id: root.item.id })
            }
            ActionButton {
                visible: root.wide && (root.item?.profile?.shareable ?? false)
                glyph: Glyphs.share
                text: qsTr("Partager")
                onClicked: Bridge.request("share", { id: root.item.id })
            }
            IconButton {
                visible: !root.wide && (root.item?.profile?.shareable ?? false)
                glyph: Glyphs.share
                text: qsTr("Partager")
                onClicked: Bridge.request("share", { id: root.item.id })
            }
            ActionButton {
                visible: root.item?.action != null || root.busy
                primary: !root.active && !root.busy
                busy: root.busy
                enabled: root.item?.action != null
                text: root.item?.action ?? qsTr("Déconnexion…")
                onClicked: Bridge.request("activate", { id: root.item.id })
            }
        }

        // --- Débit ---------------------------------------------------------------------------
        Panel {
            visible: root.item?.traffic != null
            title: qsTr("Débit")

            RowLayout {
                Layout.fillWidth: true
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
                        spacing: 6

                        RowLayout {
                            spacing: 5

                            Glyph {
                                size: 12
                                text: flow.modelData.glyph
                                color: flow.modelData.color
                            }
                            UiText {
                                text: flow.modelData.label
                                muted: true
                                font.pixelSize: Theme.fontSizeSmall
                            }
                            UiText {
                                Layout.fillWidth: true
                                text: flow.series?.label ?? ""
                                font.weight: Font.Medium
                                font.features: ({ tnum: 1 })
                            }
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

        // --- Informations ------------------------------------------------------------------------
        GridLayout {
            Layout.fillWidth: true
            columns: root.wide ? 2 : 1
            columnSpacing: Theme.spacingMd
            rowSpacing: Theme.spacingMd

            Facts { names: ["Adresses", "Profil"] }
            Facts { names: ["Signal", "Carte"] }
        }

        // --- Réglages ------------------------------------------------------------------------
        Panel {
            visible: root.item?.profile != null
            title: qsTr("Réglages")
            spacing: Theme.spacingMd

            SettingRow {
                title: qsTr("Connexion automatique")
                detail: qsTr("Se connecter dès que le réseau est disponible.")
                checked: root.item?.profile?.autoconnect ?? false
                onToggled: Bridge.request("toggle-autoconnect", { id: root.item.id })
            }
            Rule {}
            // Supprimer demande une confirmation : le mot de passe sera à saisir de nouveau.
            Flow {
                Layout.fillWidth: true
                spacing: Theme.spacingSm

                ActionButton {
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
                ActionButton {
                    visible: root.confirming
                    text: qsTr("Annuler")
                    onClicked: root.confirming = false
                }
            }
        }
    }
}
