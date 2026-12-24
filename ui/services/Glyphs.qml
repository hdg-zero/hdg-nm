pragma Singleton
import QtQuick

// Pictogrammes Material Design de la Nerd Font, par nom.
QtObject {
    readonly property string wifi: "\u{F05A9}"
    readonly property string wifiOff: "\u{F05AA}"
    readonly property string search: "\u{F0349}"
    readonly property string add: "\u{F0415}"
    readonly property string back: "\u{F0141}"
    readonly property string forward: "\u{F0142}"
    readonly property string expand: "\u{F0140}"
    readonly property string edit: "\u{F03EB}"
    readonly property string check: "\u{F012C}"
    readonly property string remove: "\u{F01B4}"
    readonly property string warning: "\u{F0026}"
    readonly property string info: "\u{F02FD}"
    readonly property string lock: "\u{F033E}"
    readonly property string offline: "\u{F0425}"
    readonly property string computer: "\u{F0322}"
    readonly property string share: "\u{F0432}"
    readonly property string show: "\u{F0208}"
    readonly property string hide: "\u{F0209}"
    readonly property string copy: "\u{F018F}"
    readonly property string receive: "\u{F0045}"
    readonly property string send: "\u{F005D}"
    readonly property string file: "\u{F0220}"

    readonly property var kinds: ({
        wifi: "\u{F05A9}",
        ethernet: "\u{F0200}",
        vpn: "\u{F099D}",
        vlan: "\u{F0317}",
        bridge: "\u{F0318}",
        modem: "\u{F011C}",
        bluetooth: "\u{F00AF}",
        other: "\u{F0317}"
    })

    // Force du signal, de 0 à 4.
    function signal(bars) {
        return ["\u{F092F}", "\u{F091F}", "\u{F0922}", "\u{F0925}", "\u{F0928}"][bars];
    }

    function item(item) {
        return item.bars !== null ? signal(item.bars) : kinds[item.kind];
    }
}
