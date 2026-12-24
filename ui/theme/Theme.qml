pragma Singleton
import QtQuick
import Quickshell

// Verre noir opaque : mêmes valeurs que hdg-disk. Le fond reste noir pur, la hiérarchie vient des
// bords et non d'aplats gris, et l'accent ne marque qu'un état. Aucune couleur n'est écrite ailleurs.
Singleton {
    // --- Fonds -------------------------------------------------------------------------
    readonly property color canvas: "#000000"
    readonly property color card: "#080a0c"
    readonly property color elevated: "#0c1013"
    readonly property color hover: "#11171c"
    readonly property color pressed: "#1b2126"
    readonly property color scrim: Qt.rgba(0, 0, 0, 0.72)

    // --- Bords -------------------------------------------------------------------------
    readonly property color line: "#1b2126"
    readonly property color lineStrong: "#2b333a"
    readonly property color lineModal: "#3c464f"

    // --- Texte -------------------------------------------------------------------------
    readonly property color textPrimary: "#eef1f4"
    readonly property color textSecondary: "#9aa6b0"
    readonly property color textMuted: "#788691"

    // --- Accent et états ---------------------------------------------------------------
    readonly property color accent: "#9fb6c6"
    readonly property color accentHover: "#b8cbd8"
    readonly property color accentInk: "#0a0e11"
    readonly property color danger: "#e8928c"
    readonly property color warning: "#e2bd8f"
    readonly property color success: "#9fcbb0"

    function withAlpha(c, a) {
        return Qt.rgba(c.r, c.g, c.b, a);
    }

    // --- Typographie -------------------------------------------------------------------
    readonly property string fontFamily: "Inter"
    readonly property string monoFontFamily: "JetBrainsMono Nerd Font"
    readonly property int fontSizeMono: 11
    readonly property int fontSizeSmall: 12
    readonly property int fontSizeBody: 13
    readonly property int fontSizeName: 14
    readonly property int fontSizeHeading: 15
    readonly property int fontSizeBrand: 18
    readonly property int fontSizeTitle: 20

    // --- Espacements -------------------------------------------------------------------
    readonly property int spacingXs: 4
    readonly property int spacingSm: 8
    readonly property int spacingMd: 14
    readonly property int spacingLg: 18

    // --- Rayons ------------------------------------------------------------------------
    readonly property real radiusControl: 9
    readonly property real radiusCard: 10
    readonly property real radiusModal: 14

    readonly property int animDuration: 120
}
