import QtQuick
import QtQuick.Controls as Controls
import Quickshell
import qs.Common
import qs.DCommon.Widgets
import qs.Widgets
import qs.Modules.Plugins

PluginComponent {
    id: root

    horizontalBarPill: switchButton
    verticalBarPill: switchButton
    pillRightClickAction: () => root.triggerPopout()
    popoutWidth: 230

    function selectInput(input) {
        root.closePopout()
        Quickshell.execDetached([Quickshell.env("HOME") + "/.local/bin/portflip", input])
    }

    Component {
        id: switchButton

        Item {
            implicitWidth: root.widgetThickness
            implicitHeight: root.widgetThickness
            Accessible.role: Accessible.Button
            Accessible.name: "Switch to MacBook Pro"
            Accessible.onPressAction: root.selectInput("mac")

            DankIcon {
                anchors.centerIn: parent
                name: "swap_horiz"
                size: root.iconSize
                color: button.containsMouse ? Theme.primary : Theme.widgetIconColor
            }

            MouseArea {
                id: button
                anchors.fill: parent
                hoverEnabled: true
                acceptedButtons: Qt.LeftButton | Qt.RightButton
                cursorShape: Qt.PointingHandCursor
                onClicked: mouse => {
                    if (mouse.button === Qt.RightButton)
                        root.triggerPopout()
                    else
                        root.selectInput("mac")
                }

                Controls.ToolTip {
                    visible: button.containsMouse && !root.interactionActive
                    delay: 500
                    popupType: Controls.Popup.Window
                    text: "Switch to MacBook Pro"
                }
            }
        }
    }

    popoutContent: Component {
        Column {
            spacing: 6

            DButton {
                width: parent.width
                text: "MacBook Pro · USB-C"
                onClicked: root.selectInput("mac")
            }

            DButton {
                width: parent.width
                text: "Linux · DisplayPort"
                onClicked: root.selectInput("linux")
            }

            DButton {
                width: parent.width
                text: "Nintendo Switch 2 · HDMI 2"
                onClicked: root.selectInput("switch")
            }

            DButton {
                width: parent.width
                text: "TV box · HDMI 1"
                onClicked: root.selectInput("hdmi1")
            }
        }
    }
}
