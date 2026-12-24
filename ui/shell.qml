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

        // Vue choisie : wifi, wired, vpn ou machine.
        property string chosen: "wifi"
        readonly property string view: Bridge.views.some(view => view.name === chosen) ? chosen : Bridge.views[0].name
        readonly property string viewTitle: Bridge.views.find(view => view.name === window.view).title
        property bool adding: false
        readonly property bool detailed: Bridge.opened !== null
        readonly property bool editing: Bridge.dialogKind === "editor"
        // Une question est posée au-dessus des pages.
        readonly property bool asking: adding || (Bridge.dialog !== null && !editing)

        title: "hdg-nm"
        implicitWidth: 1040
        implicitHeight: 700
        minimumSize: Qt.size(420, 480)
        color: Theme.canvas
        onClosed: Qt.quit()

        // Échap : referme ce qui est au-dessus, puis la fenêtre.
        function leave() {
            if (adding) {
                adding = false;
            } else if (Bridge.dialog !== null) {
                Bridge.request("cancel");
            } else if (detailed) {
                Bridge.request("open", { id: null });
            } else {
                Qt.quit();
            }
        }

        function show(name) {
            chosen = name;
            if (detailed) {
                Bridge.request("open", { id: null });
            }
        }

        function scan() {
            if (Bridge.available && Bridge.wifi.present && Bridge.wifi.enabled) {
                show("wifi");
                Bridge.request("scan");
            }
        }

        Item {
            id: surface
            anchors.fill: parent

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
                    window.scan();
                } else if (control && event.key === Qt.Key_N && Bridge.available) {
                    window.adding = true;
                } else if (event.key === Qt.Key_Backspace && window.detailed) {
                    window.leave();
                } else if (window.detailed && Bridge.opened.profile !== null && event.key === Qt.Key_E) {
                    Bridge.request("edit", { id: Bridge.opened.id });
                } else if (window.detailed && Bridge.opened.profile?.shareable && event.key === Qt.Key_P) {
                    Bridge.request("share", { id: Bridge.opened.id });
                } else if (Bridge.views[rank(event.text)]) {
                    window.show(Bridge.views[rank(event.text)].name);
                } else {
                    return;
                }
                event.accepted = true;
            }

            // Rangée des chiffres, en QWERTY comme en AZERTY.
            function rank(text) {
                return text === "" ? -1 : Math.max("1234".indexOf(text), "&é\"'".indexOf(text));
            }

            function press() {
                const target = Window.activeFocusItem;
                if (target instanceof AbstractButton && target.enabled) {
                    target.click();
                }
            }

            RowLayout {
                anchors.fill: parent
                enabled: !window.asking
                spacing: 0

                Sidebar {
                    Layout.fillHeight: true
                    // La saisie en cours passe avant un changement de vue.
                    enabled: !window.editing
                    view: window.view
                    compact: window.width < 760
                    onSelected: name => window.show(name)
                }
                ColumnLayout {
                    spacing: 0

                    Toolbar {
                        Layout.fillWidth: true
                        enabled: !window.editing
                        onScanned: window.scan()
                        onAdded: window.adding = true
                    }
                    FocusScope {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        focus: true

                        NetworksPage {
                            focus: true
                            shown: window.view !== "machine" && !window.detailed && !window.editing
                            view: window.view === "machine" ? "wifi" : window.view
                        }
                        MachinePage {
                            shown: window.view === "machine" && !window.detailed && !window.editing
                        }
                        DetailPage {
                            shown: window.detailed && !window.editing
                            parentTitle: window.viewTitle
                        }
                        EditorPage {
                            id: editor
                        }

                        Toast {}
                    }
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
                    font.pixelSize: Theme.fontSizeBrand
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
