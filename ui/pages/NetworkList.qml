pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import "../components"
import "../services"
import "../theme"

// Page principale : l'état en tête, puis les connexions actives, les réseaux et les profils.
Page {
    id: root

    property bool switching: false
    // Groupes repliés que l'utilisateur a ouverts.
    property var unfolded: []
    readonly property bool wifiOn: Bridge.wifi.enabled

    // Connexion en cours : elle passe en tête de liste, qui remonte pour la montrer.
    readonly property string rising: {
        for (const group of Bridge.groups) {
            const item = group.items.find(item => item.status === "busy");
            if (item) {
                return item.id;
            }
        }
        return "";
    }

    onWifiOnChanged: switching = false
    onRisingChanged: if (rising !== "") Qt.callLater(view.positionViewAtBeginning)

    signal computerOpened()
    signal added()

    function scan() {
        if (Bridge.available && Bridge.wifi.present && wifiOn) {
            Bridge.request("scan");
        }
    }

    function isOpen(group) {
        return !group.folded || unfolded.includes(group.title);
    }

    function fold(title) {
        unfolded = unfolded.includes(title) ? unfolded.filter(other => other !== title) : [...unfolded, title];
    }

    // Titres précédés d'un dièse, puis identifiants des lignes.
    function rows() {
        return Bridge.groups.reduce((rows, group) =>
            [...rows, "#" + group.title, ...(isOpen(group) ? group.items.map(item => item.id) : [])], []);
    }

    // Une demande refusée ne change rien : l'attente a une fin.
    Timer {
        running: root.switching
        interval: 5000
        onTriggered: root.switching = false
    }

    // Une flèche suffit pour entrer dans la liste.
    Keys.onDownPressed: view.forceActiveFocus()

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        // --- En-tête -----------------------------------------------------------------------
        RowLayout {
            Layout.fillWidth: true
            Layout.margins: Theme.spacingXl
            Layout.bottomMargin: Theme.spacingLg
            spacing: Theme.spacingMd

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 2

                UiText {
                    text: qsTr("Réseau")
                    font.pixelSize: Theme.fontSizeTitle
                    font.weight: Font.DemiBold
                    Accessible.role: Accessible.Heading
                }
                UiText {
                    Layout.fillWidth: true
                    secondary: true
                    text: Bridge.available ? Bridge.state.summary : qsTr("Indisponible")
                }
            }

            GlassSwitch {
                visible: Bridge.wifi.present
                enabled: Bridge.wifi.hardware
                checked: root.wifiOn
                busy: root.switching
                Accessible.name: qsTr("Wi-Fi")
                onToggled: {
                    root.switching = true;
                    Bridge.request("toggle-wifi");
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.leftMargin: Theme.spacingXl
            Layout.rightMargin: Theme.spacingXl
            Layout.bottomMargin: Theme.spacingSm
            visible: Bridge.available
            spacing: Theme.spacingSm

            PillButton {
                visible: Bridge.wifi.present && root.wifiOn
                glyph: Glyphs.search
                busy: Bridge.state.scanning
                checked: Bridge.state.scanning
                text: Bridge.state.scanning ? qsTr("Recherche…") : qsTr("Rechercher")
                onClicked: root.scan()
            }
            PillButton {
                glyph: Glyphs.add
                text: qsTr("Ajouter")
                onClicked: root.added()
            }
            Item { Layout.fillWidth: true }
            IconButton {
                glyph: Glyphs.computer
                text: qsTr("Cet ordinateur")
                onClicked: root.computerOpened()
            }
        }

        UiText {
            Layout.fillWidth: true
            Layout.leftMargin: Theme.spacingXl
            Layout.rightMargin: Theme.spacingXl
            Layout.topMargin: Theme.spacingSm
            visible: Bridge.available && Bridge.wifi.present && !root.wifiOn
            secondary: true
            wrapMode: Text.Wrap
            lineHeight: 1.25
            text: Bridge.wifi.hardware
                ? qsTr("Wi-Fi éteint. Les réseaux connus se reconnecteront dès que vous l'allumerez.")
                : qsTr("Wi-Fi coupé par un interrupteur matériel ou le mode avion.")
        }

        // --- Réseaux et profils --------------------------------------------------------------
        ListView {
            id: view
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.leftMargin: Theme.spacingMd
            Layout.rightMargin: Theme.spacingMd
            visible: Bridge.available && count > 0
            clip: true
            spacing: 2
            bottomMargin: Theme.spacingMd
            boundsBehavior: Flickable.StopAtBounds
            activeFocusOnTab: true
            keyNavigationEnabled: true
            currentIndex: -1
            onActiveFocusChanged: if (activeFocus && currentIndex < 0) currentIndex = Math.min(1, count - 1)

            // Un titre ne se sélectionne que s'il se replie.
            Keys.onUpPressed: step(-1)
            Keys.onDownPressed: step(1)
            Keys.onPressed: event => {
                if (event.key === Qt.Key_Home || event.key === Qt.Key_End) {
                    currentIndex = event.key === Qt.Key_Home ? 0 : count;
                    step(event.key === Qt.Key_Home ? 1 : -1);
                    event.accepted = true;
                }
            }
            Keys.onReturnPressed: if (currentItem) currentItem.open()
            Keys.onEnterPressed: if (currentItem) currentItem.open()
            Keys.onSpacePressed: {
                const item = Bridge.items[currentItem?.modelData ?? ""];
                if (item?.action) {
                    Bridge.request("activate", { id: item.id });
                } else if (currentItem?.group) {
                    currentItem.open();
                }
            }

            function step(delta) {
                const values = model.values;
                for (let index = currentIndex + delta; index >= 0 && index < values.length; index += delta) {
                    const title = values[index].startsWith("#");
                    if (!title || Bridge.groups.find(g => "#" + g.title === values[index])?.folded) {
                        currentIndex = index;
                        return;
                    }
                }
                if (delta < 0) {
                    positionViewAtBeginning();
                }
            }

            model: ScriptModel { values: root.rows() }

            delegate: Item {
                id: cell

                required property string modelData
                required property int index
                readonly property var group: Bridge.groups.find(group => "#" + group.title === modelData) ?? null
                readonly property bool title: modelData.startsWith("#")
                readonly property bool folds: group?.folded ?? false
                readonly property bool selected: view.activeFocus && view.currentIndex === index

                width: ListView.view.width
                height: title ? 34 : 60

                function open() {
                    if (!title) {
                        Bridge.request("open", { id: modelData });
                    } else if (folds) {
                        root.fold(modelData.slice(1));
                    }
                }

                RowLayout {
                    visible: cell.title
                    anchors.left: parent.left
                    anchors.leftMargin: Theme.spacingMd
                    anchors.bottom: parent.bottom
                    anchors.bottomMargin: 6
                    spacing: 2

                    UiText {
                        text: cell.folds ? qsTr("%1 (%2)").arg(cell.group.title).arg(cell.group.items.length)
                            : cell.modelData.slice(1)
                        secondary: true
                        color: cell.selected || fold.hovered ? Theme.textPrimary : Theme.textSecondary
                        font.pixelSize: Theme.fontSizeTiny
                        font.weight: Font.Medium
                        Accessible.role: cell.folds ? Accessible.Button : Accessible.Heading
                    }
                    Glyph {
                        visible: cell.folds
                        size: 13
                        text: cell.group && root.isOpen(cell.group) ? Glyphs.expand : Glyphs.forward
                    }
                    HoverHandler {
                        id: fold
                        enabled: cell.folds
                        cursorShape: Qt.PointingHandCursor
                    }
                    TapHandler { onTapped: cell.open() }
                }

                Loader {
                    anchors.fill: parent
                    active: !cell.title
                    sourceComponent: NetworkRow {
                        itemId: cell.modelData
                        selected: cell.selected
                    }
                }
            }

            add: Transition { NumberAnimation { property: "opacity"; from: 0; to: 1; duration: Theme.animDurationSlow } }
            remove: Transition { NumberAnimation { property: "opacity"; to: 0; duration: Theme.animDurationFast } }
            displaced: Transition {
                NumberAnimation { properties: "y"; duration: Theme.animDurationSlow; easing.type: Theme.easingType }
                // Une apparition interrompue par un déplacement resterait transparente.
                NumberAnimation { property: "opacity"; to: 1; duration: Theme.animDurationFast }
            }
            move: Transition {
                NumberAnimation { properties: "y"; duration: Theme.animDurationSlow; easing.type: Theme.easingType }
            }
        }

        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true
            visible: !view.visible

            Notice {
                readonly property string kind: !Bridge.state.ready ? "waiting"
                    : Bridge.state.unavailable !== null ? "stopped"
                    : Bridge.state.scanning ? "searching" : "empty"

                anchors.centerIn: parent
                anchors.verticalCenterOffset: -Theme.spacingXl
                width: parent.width - 2 * Theme.spacingXl
                glyph: ({ stopped: Glyphs.offline, searching: Glyphs.search })[kind] ?? Glyphs.wifi
                title: ({
                    waiting: qsTr("Lecture du réseau…"),
                    stopped: qsTr("NetworkManager ne répond pas"),
                    searching: qsTr("Recherche en cours"),
                    empty: qsTr("Aucune connexion")
                })[kind]
                detail: ({
                    waiting: "",
                    stopped: qsTr("La fenêtre se remplira dès que le service répondra. Pour le démarrer :"),
                    searching: qsTr("Les réseaux à portée apparaîtront ici."),
                    empty: qsTr("Aucun réseau à portée et aucun profil enregistré.")
                })[kind]
                command: kind === "stopped" ? "sudo systemctl start NetworkManager" : ""
                action: kind === "empty" ? qsTr("Ajouter un profil") : ""
                onTriggered: root.added()
            }
        }
    }
}
