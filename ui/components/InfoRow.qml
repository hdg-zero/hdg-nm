import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import Quickshell
import "../services"
import "../theme"

// Information : un intitulé et sa valeur, copiée d'un clic.
AbstractButton {
    id: root

    property string label: ""
    property string value: ""

    Layout.fillWidth: true
    // Le survol déborde un peu du texte, qui reste aligné sur le titre du panneau.
    Layout.leftMargin: -6
    Layout.rightMargin: -6
    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    leftPadding: 6
    rightPadding: 6
    topPadding: 5
    bottomPadding: 5
    Accessible.name: label + " : " + value
    Accessible.description: qsTr("Copier")
    onClicked: {
        Quickshell.clipboardText = value;
        copied.restart();
    }

    Timer { id: copied; interval: 1500 }
    HoverHandler { cursorShape: Qt.PointingHandCursor }

    background: Rectangle {
        radius: 7
        color: root.hovered ? Theme.hover : "transparent"

        FocusRing {
            radius: 7
            visible: root.visualFocus
        }
    }
    contentItem: RowLayout {
        spacing: Theme.spacingSm

        UiText {
            Layout.alignment: Qt.AlignTop
            Layout.preferredWidth: 92
            text: root.label
            muted: true
        }
        UiText {
            Layout.fillWidth: true
            text: root.value
            wrapMode: Text.WrapAtWordBoundaryOrAnywhere
            font.features: ({ tnum: 1 })
        }
        Glyph {
            Layout.alignment: Qt.AlignTop
            implicitHeight: 15
            opacity: root.hovered || root.visualFocus || copied.running ? 1 : 0
            size: 12
            text: copied.running ? Glyphs.check : Glyphs.copy
            color: copied.running ? Theme.success : Theme.textMuted
        }
    }
}
