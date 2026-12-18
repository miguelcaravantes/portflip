import QtQuick
import Quickshell
import qs.Common
import qs.Widgets
import qs.Modules.Plugins

PluginComponent {
    id: root

    horizontalBarPill: switchButton
    verticalBarPill: switchButton

    Component {
        id: switchButton

        Item {
            implicitWidth: root.widgetThickness
            implicitHeight: root.widgetThickness
            Accessible.role: Accessible.Button
            Accessible.name: "Switch LG input"
            function toggle() {
                Quickshell.execDetached([Quickshell.env("HOME") + "/.local/bin/portflip", "toggle"])
            }
            Accessible.onPressAction: toggle()

            DankIcon {
                anchors.centerIn: parent
                name: "desktop_windows"
                size: root.iconSize
                color: button.containsMouse ? Theme.primary : Theme.widgetIconColor
            }

            MouseArea {
                id: button
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: parent.toggle()
            }
        }
    }
}
