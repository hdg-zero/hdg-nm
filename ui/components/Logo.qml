pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Shapes
import "../theme"

// Même dessin que data/hdg-nm.svg, dans un repère de 512.
Rectangle {
    id: root

    component Wave: ShapePath {
        id: wave
        property real radius: 0
        property real start: 0
        property real sweep: 0
        readonly property real unit: root.width / 512

        fillColor: "transparent"
        strokeWidth: 50 * unit
        capStyle: ShapePath.FlatCap

        PathAngleArc {
            centerX: 256 * wave.unit
            centerY: 368 * wave.unit
            radiusX: wave.radius * wave.unit
            radiusY: radiusX
            startAngle: wave.start
            sweepAngle: wave.sweep
        }
    }

    implicitWidth: 32
    implicitHeight: 32
    radius: Theme.radiusControl
    color: Theme.canvas
    border.width: 1
    border.color: Theme.lineStrong
    Accessible.ignored: true

    Shape {
        anchors.fill: parent
        preferredRendererType: Shape.CurveRenderer

        Wave {
            strokeColor: Theme.lineModal
            radius: 220
            start: -135
            sweep: 90
        }
        Wave {
            strokeColor: Theme.accent
            radius: 126
            start: -135
            sweep: 90
        }
    }
    Rectangle {
        readonly property real unit: root.width / 512
        x: 256 * unit - width / 2
        y: 368 * unit - height / 2
        width: 64 * unit
        height: width
        radius: width / 2
        color: Theme.textPrimary
    }
}
