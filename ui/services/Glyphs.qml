pragma Singleton
import QtQuick

// Pictogrammes Material Design de la Nerd Font, par nom.
QtObject {
    readonly property string wifi: "\u{F05A9}"
    readonly property string wifiOff: "\u{F05AA}"
    readonly property string search: "\u{F0349}"
    readonly property string add: "\u{F0415}"
    readonly property string back: "\u{F0141}"
    readonly property string expand: "\u{F0140}"
    readonly property string collapse: "\u{F0143}"
    readonly property string edit: "\u{F0CB6}"
    readonly property string check: "\u{F012C}"
    readonly property string remove: "\u{F0A7A}"
    readonly property string warning: "\u{F002A}"
    readonly property string info: "\u{F02FD}"
    readonly property string lock: "\u{F0341}"
    readonly property string offline: "\u{F0425}"
    readonly property string share: "\u{F0432}"
    readonly property string show: "\u{F06D0}"
    readonly property string hide: "\u{F06D1}"
    readonly property string copy: "\u{F018F}"
    readonly property string receive: "\u{F0045}"
    readonly property string send: "\u{F005D}"

    // Vues de la barre latérale.
    readonly property var views: ({
        wifi: "\u{F05A9}",
        wired: "\u{F0200}",
        vpn: "\u{F0499}",
        machine: "\u{F0322}"
    })

    readonly property var kinds: ({
        wifi: "\u{F05A9}",
        ethernet: "\u{F0200}",
        vpn: "\u{F0499}",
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
