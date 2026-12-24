import QtQuick
import "../components"
import "../theme"

// État d'une connexion : connectée, limitée, en cours ou au repos.
Badge {
    required property var item

    visible: text !== ""
    text: item?.state ?? ""
    tint: item?.limited ? Theme.warning
        : item?.status === "active" ? Theme.success
        : item?.status === "busy" ? Theme.accent : Theme.textSecondary
}
