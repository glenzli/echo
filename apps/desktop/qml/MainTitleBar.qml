//! Library workspace navigation and editor actions inside EchoWindowChrome.

import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Window
import EchoDesktop

EchoWindowChrome {
    id: titleBar

    required property var editor
    required property var assembly
    required property int workspaceIndex
    required property bool editorAvailable
    required property bool importAvailable
    required property bool unfinishedImports
    required property bool jobsActive
    required property int activeJobCount
    property string waveNotice: ""

    signal importRequested()
    signal importStatusRequested()
    signal soundWallRequested()
    signal soundEditorRequested()
    signal settingsRequested()
    signal materialsRequested()

    Accessible.name: qsTr("Echo toolbar")

    Connections {
        target: waveLibrary
        function onStateChanged(): void { titleBar.waveNotice = waveLibrary.notice; }
    }
    Connections {
        target: waveCollection
        function onStateChanged(): void { titleBar.waveNotice = waveCollection.notice; }
    }
    Connections {
        target: waveListening
        function onStateChanged(): void { titleBar.waveNotice = waveListening.notice; }
    }

    contentItem: Item {
        Text {
            objectName: "brandLabel"
            anchors.left: parent.left
            anchors.verticalCenter: parent.verticalCenter
            text: "ECHO"
            color: Theme.textPrimary
            font.pixelSize: 14
            font.weight: Font.DemiBold
            font.letterSpacing: 2.5
        }

        Row {
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.horizontalCenterOffset: titleBar.windowCenterOffset
            anchors.verticalCenter: parent.verticalCenter
            spacing: 5
            EchoButton {
                text: qsTr("Memory library")
                implicitHeight: Theme.compactControlHeight
                ghost: true
                selected: titleBar.workspaceIndex === 0
                onClicked: titleBar.soundWallRequested()
            }
            EchoButton {
                text: qsTr("Materials")
                implicitHeight: Theme.compactControlHeight
                ghost: true
                selected: titleBar.workspaceIndex === 4
                onClicked: titleBar.materialsRequested()
            }
        }

        RowLayout {
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            spacing: 4

            Text {
                visible: titleBar.waveNotice.length > 0 && titleBar.workspaceIndex !== 1 && titleBar.workspaceIndex !== 3
                Layout.maximumWidth: 200
                elide: Text.ElideRight
                color: Theme.textSecondary
                text: titleBar.waveNotice.split("\n")[0]
                font.pixelSize: Theme.fontMeta
                ToolTip.visible: waveNoticeHover.hovered
                ToolTip.text: titleBar.waveNotice
                HoverHandler { id: waveNoticeHover }
            }
            BusyIndicator {
                visible: waveLibrary.busy || waveCollection.busy || waveListening.busy; running: visible
                Layout.preferredWidth: 18; Layout.preferredHeight: 18
            }
            Rectangle {
                visible: titleBar.jobsActive
                Layout.preferredWidth: jobLabel.implicitWidth + 18
                Layout.preferredHeight: 24
                radius: 12
                color: Theme.surfaceSubtle

                Text {
                    id: jobLabel
                    anchors.centerIn: parent
                    text: qsTr("Indexing %1").arg(titleBar.activeJobCount)
                    color: Theme.textSecondary
                    font.pixelSize: Theme.fontMeta
                }
            }

            Row {
                readonly property var activeEditor: titleBar.workspaceIndex === 3
                    ? titleBar.assembly : titleBar.editor
                visible: (titleBar.workspaceIndex === 1 || titleBar.workspaceIndex === 3)
                    && activeEditor !== null && activeEditor !== undefined
                spacing: 6
                Layout.rightMargin: 3

                Rectangle {
                    anchors.verticalCenter: parent.verticalCenter
                    width: 7
                    height: 7
                    radius: width / 2
                    color: parent.activeEditor.dirty
                        ? Theme.warningText : Theme.accentSelectionText
                }

                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: parent.activeEditor.dirty ? qsTr("Draft") : qsTr("Saved")
                    color: parent.activeEditor.dirty
                        ? Theme.warningText : Theme.accentSelectionText
                    font.pixelSize: 9
                    font.weight: Font.DemiBold
                    font.letterSpacing: 0.55
                }
            }

            EchoIconButton {
                readonly property var activeEditor: titleBar.workspaceIndex === 3
                    ? titleBar.assembly : titleBar.editor
                visible: titleBar.workspaceIndex === 1 || titleBar.workspaceIndex === 3
                source: "qrc:/EchoDesktop/icons/undo.svg"
                toolTipText: qsTr("Undo")
                enabled: activeEditor !== null && activeEditor !== undefined
                    && activeEditor.canUndo
                buttonSize: 28
                iconSize: 16
                onClicked: activeEditor.undo()
            }

            EchoIconButton {
                readonly property var activeEditor: titleBar.workspaceIndex === 3
                    ? titleBar.assembly : titleBar.editor
                visible: titleBar.workspaceIndex === 1 || titleBar.workspaceIndex === 3
                source: "qrc:/EchoDesktop/icons/redo.svg"
                toolTipText: qsTr("Redo")
                enabled: activeEditor !== null && activeEditor !== undefined
                    && activeEditor.canRedo
                buttonSize: 28
                iconSize: 16
                onClicked: activeEditor.redo()
            }

            EchoButton {
                readonly property var activeEditor: titleBar.workspaceIndex === 3
                    ? titleBar.assembly : titleBar.editor
                visible: titleBar.workspaceIndex === 1 || titleBar.workspaceIndex === 3
                text: qsTr("Save version")
                enabled: activeEditor !== null && activeEditor !== undefined
                    && activeEditor.dirty
                implicitWidth: 82
                implicitHeight: 27
                onClicked: activeEditor.save()
            }

            EchoIconButton {
                visible: titleBar.unfinishedImports
                source: "qrc:/EchoDesktop/icons/history.svg"
                toolTipText: qsTr("Import status")
                onClicked: titleBar.importStatusRequested()
            }
            EchoButton {
                objectName: "editSelectedInWaveButton"
                visible: titleBar.workspaceIndex === 0 || titleBar.workspaceIndex === 4
                text: qsTr("Edit")
                ghost: true
                implicitHeight: Theme.compactControlHeight
                enabled: titleBar.editorAvailable && !waveLibrary.busy
                ToolTip.text: qsTr("Edit selected sound in Wave")
                ToolTip.visible: hovered
                ToolTip.delay: 500
                onClicked: titleBar.soundEditorRequested()
            }
            EchoButton {
                objectName: "importSoundsButton"
                text: qsTr("Import…")
                enabled: titleBar.importAvailable
                implicitHeight: Theme.compactControlHeight
                onClicked: titleBar.importRequested()
            }
            EchoIconButton {
                source: "qrc:/EchoDesktop/icons/tune.svg"
                toolTipText: qsTr("Settings")
                buttonSize: 28
                iconSize: 16
                onClicked: titleBar.settingsRequested()
            }
        }
    }
}
