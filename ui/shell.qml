//@ pragma AppId hdg-nm
//@ pragma UseQApplication
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import Quickshell
import Quickshell.Io
import "components"
import "pages"
import "services"
import "theme"

// Fenêtre du gestionnaire réseau. Le processus s'arrête quand elle se ferme : rien ne tourne en son absence.
ShellRoot {
    id: shell

    FloatingWindow {
        id: window

        property bool computer: false
        property bool adding: false
        readonly property bool detailed: Bridge.opened !== null
        readonly property bool editing: Bridge.dialogKind === "editor"
        // Une carte est posée au-dessus des pages.
        readonly property bool asking: adding || (Bridge.dialog !== null && !editing)

        title: qsTr("Réseau")
        implicitWidth: 440
        implicitHeight: 680
        minimumSize: Qt.size(360, 480)
        color: "transparent"
        onClosed: Qt.quit()

        // Échap : referme ce qui est au-dessus, puis la fenêtre.
        function leave() {
            if (adding) {
                adding = false;
            } else if (Bridge.dialog !== null) {
                Bridge.request("cancel");
            } else if (detailed) {
                Bridge.request("open", { id: null });
            } else if (computer) {
                computer = false;
            } else {
                Qt.quit();
            }
        }

        Rectangle {
            id: surface
            anchors.fill: parent
            color: Theme.glass

            Keys.onEscapePressed: window.leave()
            // Entrée active le bouton qui a le clavier, comme Espace.
            Keys.onReturnPressed: press()
            Keys.onEnterPressed: press()
            Keys.onPressed: event => {
                const control = event.modifiers & Qt.ControlModifier;
                if (control && (event.key === Qt.Key_W || event.key === Qt.Key_Q)) {
                    Qt.quit();
                } else if (window.asking) {
                    return;
                } else if (window.editing) {
                    if (!control || event.key !== Qt.Key_S) {
                        return;
                    }
                    editor.save();
                } else if (event.key === Qt.Key_F5 || (control && event.key === Qt.Key_R)) {
                    list.scan();
                } else if (control && event.key === Qt.Key_N && Bridge.available) {
                    window.adding = true;
                } else if (event.key === Qt.Key_Backspace && (window.detailed || window.computer)) {
                    window.leave();
                } else {
                    return;
                }
                event.accepted = true;
            }

            function press() {
                const target = Window.activeFocusItem;
                if (target instanceof AbstractButton && target.enabled) {
                    target.click();
                }
            }

            FocusScope {
                id: pages
                anchors.fill: parent
                focus: true
                enabled: !window.asking
                clip: true

                NetworkList {
                    id: list
                    focus: true
                    covered: window.computer || window.detailed || window.editing
                    onComputerOpened: window.computer = true
                    onAdded: window.adding = true
                }
                ComputerPage {
                    shown: window.computer
                    covered: window.detailed || window.editing
                    onClosed: window.computer = false
                }
                DetailPage {
                    covered: window.editing
                }
                EditorPage {
                    id: editor
                }
            }

            // Message de la dernière action.
            Rectangle {
                id: toast

                readonly property var notice: Bridge.state.notice
                // Dernier message : il reste lisible pendant qu'il se retire.
                property var last: null
                readonly property bool shown: notice !== null || (hover.hovered && last !== null)

                onNoticeChanged: if (notice !== null) last = notice

                anchors.horizontalCenter: parent.horizontalCenter
                y: shown ? parent.height - height - Theme.spacingLg : parent.height
                visible: y < parent.height
                width: Math.min(parent.width - 2 * Theme.spacingLg, content.implicitWidth + 2 * Theme.spacingLg)
                height: content.height + 2 * Theme.spacingMd
                radius: Theme.radiusMedium
                color: Theme.plate
                Accessible.role: Accessible.AlertMessage
                Accessible.name: last?.text ?? ""

                Behavior on y { NumberAnimation { duration: Theme.animDurationSlow; easing.type: Theme.easingType } }

                HoverHandler { id: hover }
                TapHandler { onTapped: Bridge.request("dismiss") }

                RowLayout {
                    id: content
                    anchors.centerIn: parent
                    width: parent.width - 2 * Theme.spacingLg
                    spacing: Theme.spacingSm

                    Glyph {
                        text: ({ error: Glyphs.warning, success: Glyphs.check })[toast.last?.level] ?? Glyphs.info
                        color: ({ error: Theme.danger, success: Theme.success })[toast.last?.level] ?? Theme.accent
                    }
                    UiText {
                        Layout.fillWidth: true
                        text: toast.last?.text ?? ""
                        wrapMode: Text.Wrap
                        maximumLineCount: 5
                    }
                }
                GlassRim {
                    anchors.fill: parent
                    radius: parent.radius
                }
            }

            PromptCard {}
            ShareCard {}
            AddCard {
                id: add
                open: window.adding
                onDismissed: window.adding = false
            }
        }

        // Fichier WireGuard glissé sur la fenêtre.
        DropArea {
            id: drop
            anchors.fill: parent
            enabled: Bridge.available && !window.asking && !window.editing
            keys: ["text/uri-list"]
            onDropped: event => event.urls.forEach(url => add.load(url))

            Rectangle {
                anchors.fill: parent
                visible: drop.containsDrag
                color: Theme.scrim

                UiText {
                    anchors.centerIn: parent
                    text: qsTr("Déposer un fichier WireGuard")
                    font.pixelSize: Theme.fontSizeLarge
                    font.weight: Font.DemiBold
                }
            }
        }
    }

    // Commandes de `hdg-nm ui`.
    IpcHandler {
        target: "window"

        // Refermer puis rouvrir ramène la fenêtre sur le bureau courant, au premier plan.
        function show(): void {
            window.visible = false;
            window.visible = true;
        }

        function toggle(): void {
            Qt.quit();
        }
    }
}
