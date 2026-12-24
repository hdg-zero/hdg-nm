import QtQuick
import "../theme"

// Texte de l'interface.
Text {
    property bool secondary: false
    property bool muted: false

    color: muted ? Theme.textMuted : secondary ? Theme.textSecondary : Theme.textPrimary
    font.family: Theme.fontFamily
    font.pixelSize: Theme.fontSizeBody
    elide: Text.ElideRight
    // Les noms viennent des réseaux : jamais de balisage.
    textFormat: Text.PlainText
}
