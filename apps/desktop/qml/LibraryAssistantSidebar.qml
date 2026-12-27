//! One sidebar owns the mode switch, privacy controls, and visible library scope.
import QtQuick
import QtQuick.Layouts
import EchoDesktop

Rectangle {
    id: sidebar
    objectName: "libraryAssistantSidebar"

    required property string collection
    required property var codex
    property alias pages: providerPages.children
    property int mode: 0
    property bool settingsOpen: false
    signal closeRequested

    color: Theme.panelRaised
    Accessible.role: Accessible.Pane
    Accessible.name: qsTr("Search assistant")
    onModeChanged: settingsOpen = false

    Rectangle {
        anchors { left: parent.left; top: parent.top; bottom: parent.bottom }
        width: 1
        color: Theme.border
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        ColumnLayout {
            Layout.fillWidth: true
            Layout.margins: 12
            spacing: 8

            RowLayout {
                Layout.fillWidth: true
                spacing: 6
                EchoIcon {
                    source: "qrc:/EchoDesktop/icons/sparkles.svg"
                    size: 15
                    color: Theme.textSecondary
                }
                Text {
                    Layout.fillWidth: true
                    text: sidebar.Accessible.name
                    color: Theme.textPrimary
                    font.pixelSize: Theme.fontBody
                    font.weight: Font.DemiBold
                }
                EchoIconButton {
                    visible: sidebar.mode === 1
                    source: "qrc:/EchoDesktop/icons/plus.svg"
                    toolTipText: qsTr("New Codex conversation")
                    accessibleName: toolTipText
                    buttonSize: 27
                    enabled: sidebar.codex.allowed && !sidebar.codex.busy
                    onClicked: sidebar.codex.newConversation()
                }
                EchoIconButton {
                    source: "qrc:/EchoDesktop/icons/tune.svg"
                    toolTipText: qsTr("Assistant settings")
                    accessibleName: toolTipText
                    buttonSize: 27
                    onClicked: sidebar.settingsOpen = !sidebar.settingsOpen
                }
                EchoIconButton {
                    source: "qrc:/EchoDesktop/icons/circle-x.svg"
                    toolTipText: qsTr("Close assistant")
                    accessibleName: toolTipText
                    buttonSize: 27
                    onClicked: sidebar.closeRequested()
                }
            }

            EchoSegmentedControl {
                objectName: "libraryAssistantMode"
                Layout.fillWidth: true
                model: [qsTr("Local search"), sidebar.codex.library?.proposal ? qsTr("Codex · Review") : "Codex"]
                currentIndex: sidebar.mode
                keyboardFocusable: true
                onActivated: index => sidebar.mode = index
            }

            Text {
                Layout.fillWidth: true
                text: qsTr("Scope · %1").arg(sidebar.collection)
                textFormat: Text.PlainText
                elide: Text.ElideRight
                color: Theme.textSecondary
                font.pixelSize: Theme.fontMeta
            }
        }

        Rectangle {
            Layout.fillWidth: true
            height: 1
            color: Theme.border
        }

        StackLayout {
            id: providerPages
            Layout.fillWidth: true
            Layout.fillHeight: true
            currentIndex: sidebar.mode
        }
    }
}
