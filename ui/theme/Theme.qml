pragma Singleton
import QtQuick
import Quickshell

// Fond noir pur, sans contour : l'espacement et la typographie portent la hiérarchie. Un aplat
// signale ce qui se touche, l'accent un état. Palette de hdg-disk ; aucune couleur n'est écrite ailleurs.
Singleton {
    // --- Fonds -------------------------------------------------------------------------
    readonly property color canvas: "#000000"
    // Ligne survolée, dialogue, message.
    readonly property color surface: "#0c1013"
    // Bouton, champ, interrupteur.
    readonly property color control: "#181d22"
    readonly property color controlHover: "#242b31"
    readonly property color scrim: Qt.rgba(0, 0, 0, 0.72)

    // --- Texte -------------------------------------------------------------------------
    readonly property color textPrimary: "#eef1f4"
    readonly property color textSecondary: "#9aa6b0"
    readonly property color textMuted: "#788691"
    // Tracé d'arrière-plan : ne porte aucune information.
    readonly property color dim: "#3c464f"

    // --- Accent et états ---------------------------------------------------------------
    readonly property color accent: "#9fb6c6"
    readonly property color accentHover: "#b8cbd8"
    readonly property color accentInk: "#0a0e11"
    readonly property color danger: "#e8928c"
    readonly property color warning: "#e2bd8f"
    readonly property color success: "#9fcbb0"

    // Couleur de l'état d'une ligne.
    function status(item) {
        return item?.limited ? warning
            : item?.status === "active" ? success
            : item?.status === "busy" ? accent : textSecondary;
    }

    // --- Typographie -------------------------------------------------------------------
    readonly property string fontFamily: "Inter"
    readonly property string monoFontFamily: "JetBrainsMono Nerd Font"
    readonly property int fontSizeSmall: 12
    readonly property int fontSizeBody: 13
    readonly property int fontSizeName: 14
    readonly property int fontSizeHeading: 16
    readonly property int fontSizeTitle: 22

    // --- Espacements -------------------------------------------------------------------
    readonly property int spacingXs: 4
    readonly property int spacingSm: 8
    readonly property int spacingMd: 14
    readonly property int spacingLg: 20
    readonly property int spacingXl: 32

    readonly property real radius: 9
    readonly property real radiusModal: 14

    readonly property int animDuration: 120
}
