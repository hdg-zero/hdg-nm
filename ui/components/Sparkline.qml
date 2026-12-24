import QtQuick
import QtQuick.Shapes
import "../theme"

// Courbe d'une minute de mesures, calée à droite, avec un dégradé sous le trait.
Item {
    id: root

    property var values: []
    property color color: Theme.accent
    property int span: 60
    // Un trafic négligeable ne doit pas remplir le graphe.
    property real floor: 10240

    readonly property var points: {
        const top = Math.max(floor, ...values);
        const step = width / (span - 1);
        const first = width - (values.length - 1) * step;
        return values.map((value, index) => Qt.point(first + index * step, 1 + (height - 2) * (1 - value / top)));
    }

    implicitHeight: 36
    Accessible.ignored: true

    Shape {
        anchors.fill: parent
        visible: root.values.length > 1
        preferredRendererType: Shape.CurveRenderer

        ShapePath {
            strokeWidth: -1
            fillGradient: LinearGradient {
                y1: 0
                y2: root.height
                GradientStop { position: 0; color: Theme.withAlpha(root.color, 0.28) }
                GradientStop { position: 1; color: Theme.withAlpha(root.color, 0) }
            }
            PathPolyline {
                path: root.points.length === 0 ? []
                    : [Qt.point(root.points[0].x, root.height), ...root.points, Qt.point(root.width, root.height)]
            }
        }
        ShapePath {
            strokeWidth: 1.5
            strokeColor: root.color
            fillColor: "transparent"
            joinStyle: ShapePath.RoundJoin
            capStyle: ShapePath.RoundCap
            PathPolyline { path: root.points }
        }
    }
}
