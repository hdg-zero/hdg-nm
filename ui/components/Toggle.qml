import QtQuick
import QtQuick.Controls.Basic
import "../theme"

// Interrupteur. `checked` suit l'état du démon et ne change pas au clic : seul le démon dit ce qui
// est vrai. `busy` indique que la demande est partie.
AbstractButton {
    id: root

    property bool busy: false

    checkable: false
    onClicked: toggled()
    focusPolicy: Qt.StrongFocus
    implicitWidth: 36
    implicitHeight: 20
    opacity: enabled ? 1 : 0.4
    Accessible.role: Accessible.CheckBox
    Accessible.checked: checked

    HoverHandler { cursorShape: Qt.PointingHandCursor }

    background: Rectangle {
        radius: height / 2
        color: root.checked ? Theme.accent : Theme.elevated
        border.width: 1
        border.color: root.checked ? Theme.accent : Theme.lineModal

        Behavior on color { ColorAnimation { duration: Theme.animDuration } }

        FocusRing {
            anchors.margins: -3
            radius: height / 2
            visible: root.visualFocus
        }
    }
    contentItem: Item {
        Rectangle {
            width: 12
            height: 12
            y: 4
            x: root.checked ? 20 : 4
            radius: 6
            color: root.checked ? Theme.accentInk : Theme.textSecondary

            Behavior on x { NumberAnimation { duration: Theme.animDuration; easing.type: Easing.OutCubic } }

            SequentialAnimation on opacity {
                running: root.busy
                loops: Animation.Infinite
                alwaysRunToEnd: true
                NumberAnimation { to: 0.35; duration: 450 }
                NumberAnimation { to: 1; duration: 450 }
            }
        }
    }
}
