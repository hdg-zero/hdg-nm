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
    // Le survol déborde un peu du texte, qui reste aligné sur le titre.
    Layout.leftMargin: -Theme.spacingSm
    Layout.rightMargin: -Theme.spacingSm
    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    leftPadding: Theme.spacingSm
    rightPadding: Theme.spacingSm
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
        radius: Theme.radius
        color: root.hovered ? Theme.surface : "transparent"

        FocusRing { visible: root.visualFocus }
    }
    contentItem: RowLayout {
        spacing: Theme.spacingSm

        UiText {
            Layout.alignment: Qt.AlignTop
            Layout.preferredWidth: 100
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
