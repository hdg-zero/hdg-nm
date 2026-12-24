import QtQuick
import "../theme"

// Valeurs clés sur une ligne : intitulé discret, valeur lisible. Passe à la ligne si la place manque.
Flow {
    id: root

    // Paires [intitulé, valeur].
    property var values: []

    spacing: Theme.spacingXs
    bottomPadding: 2

    Repeater {
        model: root.values

        Row {
            id: metric
            required property var modelData

            spacing: 5
            rightPadding: 12

            UiText {
                text: metric.modelData[0]
                muted: true
                font.pixelSize: Theme.fontSizeSmall
            }
            UiText {
                text: metric.modelData[1]
                secondary: true
                font.pixelSize: Theme.fontSizeSmall
                font.weight: Font.Medium
                font.features: ({ tnum: 1 })
            }
        }
    }
}
