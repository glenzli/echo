//! Application preferences and local service discovery.
import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs
import QtQuick.Layouts
import EchoDesktop

EchoDialog {
    id: dialog
    objectName: "echoSettings"
    property UiPreferences uiPrefs: null
    property InferencePreferences inferencePrefs: null
    property int selectedIndex: 0
    signal libraryRequested()

    readonly property var sections: [
        { title: qsTr("General"), icon: "tune", key: "general" },
        { title: qsTr("Listening"), icon: "play", key: "listening" },
        { title: qsTr("Library"), icon: "folder", key: "library" },
        { title: qsTr("Wave"), icon: "edit", key: "wave" },
        { title: qsTr("Analysis"), icon: "sparkles", key: "analysis" }
    ]

    title: qsTr("Echo Settings")
    titleIcon: "qrc:/EchoDesktop/icons/tune.svg"
    preferredWidth: 800
    height: Math.min(535, parent ? parent.height - 48 : 535)
    padding: 0

    function showSection(index: int): void {
        selectedIndex = Math.max(0, Math.min(index, sections.length - 1));
        if (selectedIndex === 3)
            waveApp.refresh();
    }

    onOpened: if (selectedIndex === 3) waveApp.refresh()

    footer: EchoDialogFooter {
        EchoButton { text: qsTr("Done"); onClicked: dialog.close() }
    }

    contentItem: RowLayout {
        spacing: 0

        Rectangle {
            Layout.fillHeight: true
            Layout.preferredWidth: 192
            color: Theme.panel
            Rectangle {
                anchors { top: parent.top; bottom: parent.bottom; right: parent.right }
                width: 1
                color: Theme.border
            }
            ColumnLayout {
                anchors { fill: parent; margins: 12 }
                spacing: 4
                Repeater {
                    model: dialog.sections
                    delegate: ItemDelegate {
                        id: tab
                        required property var modelData
                        required property int index
                        objectName: "settings-" + modelData.key
                        Layout.fillWidth: true
                        implicitHeight: 40
                        highlighted: dialog.selectedIndex === index
                        text: modelData.title
                        onClicked: dialog.showSection(index)
                        background: Rectangle {
                            radius: Theme.controlRadius
                            color: tab.highlighted ? Theme.accentSurface : tab.hovered ? Theme.surfaceSubtle : Theme.transparent
                            border.color: tab.visualFocus ? Theme.focusRing : Theme.transparent
                        }
                        contentItem: RowLayout {
                            spacing: 10
                            EchoIcon {
                                source: "qrc:/EchoDesktop/icons/" + tab.modelData.icon + ".svg"
                                size: 16
                                color: tab.highlighted ? Theme.accentSelectionText : Theme.textMuted
                            }
                            Text {
                                Layout.fillWidth: true
                                text: tab.text
                                color: tab.highlighted ? Theme.accentSelectionText : Theme.textPrimary
                                font.pixelSize: 13
                                font.weight: tab.highlighted ? Font.DemiBold : Font.Medium
                            }
                        }
                    }
                }
                Item { Layout.fillHeight: true }
            }
        }

        ScrollView {
            id: settingsPage
            Layout.fillHeight: true
            Layout.fillWidth: true
            clip: true
            contentWidth: availableWidth
            ScrollBar.horizontal.policy: ScrollBar.AlwaysOff
            contentHeight: page.implicitHeight
            ColumnLayout {
                id: page
                width: settingsPage.availableWidth
                spacing: 0
                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.margins: 22
                    spacing: 17
                    Text {
                        text: dialog.sections[dialog.selectedIndex].title
                        color: Theme.textPrimary
                        font.pixelSize: 21
                        font.weight: Font.DemiBold
                    }
                    Loader {
                        Layout.fillWidth: true
                        sourceComponent: [generalPage, listeningPage, libraryPage, wavePage, analysisPage][dialog.selectedIndex]
                        onLoaded: settingsPage.contentItem.contentY = 0
                    }
                }
            }
        }
    }

    Component {
        id: generalPage
        ColumnLayout {
            spacing: 18
            EchoSettingsRow {
                Layout.fillWidth: true
                title: qsTr("Appearance")
                detail: qsTr("Choose how Echo looks on this device.")
                EchoComboBox {
                    Layout.preferredWidth: 174
                    Accessible.name: qsTr("Appearance")
                    model: [qsTr("System"), qsTr("Light"), qsTr("Dark")]
                    selectionIndex: dialog.uiPrefs ? dialog.uiPrefs.mode : 0
                    onActivated: index => dialog.uiPrefs.mode = index
                }
            }
            EchoSettingsRow {
                Layout.fillWidth: true
                title: qsTr("Language")
                detail: qsTr("The default follows your system language.")
                EchoComboBox {
                    Layout.preferredWidth: 174
                    Accessible.name: qsTr("Language")
                    model: [qsTr("System"), "中文", "English"]
                    selectionIndex: dialog.uiPrefs ? ["system", "zh_CN", "en"].indexOf(dialog.uiPrefs.languageMode) : 0
                    onActivated: index => dialog.uiPrefs.languageMode = ["system", "zh_CN", "en"][index]
                }
            }
        }
    }

    Component {
        id: listeningPage
        ColumnLayout {
            spacing: 18
            EchoSettingsRow {
                Layout.fillWidth: true
                title: qsTr("Default play order")
                detail: qsTr("Used when you open Listening mode.")
                EchoComboBox {
                    objectName: "listeningOrderSetting"
                    Layout.preferredWidth: 174
                    Accessible.name: qsTr("Default play order")
                    model: [qsTr("Newest first"), qsTr("Oldest first"), qsTr("Current order")]
                    selectionIndex: dialog.uiPrefs ? ["newest", "oldest", "current"].indexOf(dialog.uiPrefs.listeningOrder) : 0
                    onActivated: index => dialog.uiPrefs.listeningOrder = ["newest", "oldest", "current"][index]
                }
            }
            EchoSettingsRow {
                Layout.fillWidth: true
                title: qsTr("Pause between sounds")
                EchoComboBox {
                    objectName: "listeningGapSetting"
                    Layout.preferredWidth: 174
                    Accessible.name: qsTr("Pause between sounds")
                    model: [qsTr("Continuous"), qsTr("2 seconds"), qsTr("5 seconds")]
                    selectionIndex: dialog.uiPrefs ? [0, 2000, 5000].indexOf(dialog.uiPrefs.listeningGap) : 1
                    onActivated: index => dialog.uiPrefs.listeningGap = [0, 2000, 5000][index]
                }
            }
            EchoSettingsRow {
                Layout.fillWidth: true
                title: qsTr("Playback volume")
                detail: qsTr("Applies to playback and material audition in Echo.")
                EchoParameterSlider {
                    id: volumeSlider
                    objectName: "playbackVolumeSetting"
                    Layout.preferredWidth: 130
                    from: 0; to: 100; stepSize: 1
                    accessibleName: qsTr("Playback volume")
                    value: dialog.uiPrefs ? dialog.uiPrefs.playbackVolume : 80
                    valueWidth: 0
                    onEdited: level => dialog.uiPrefs.playbackVolume = Math.round(level)
                }
                Text { text: qsTr("%1%").arg(Math.round(volumeSlider.value)); color: Theme.textSecondary; font.pixelSize: 12 }
            }
        }
    }

    Component {
        id: libraryPage
        ColumnLayout {
            spacing: 18
            EchoCheckBox {
                objectName: "scanOnLaunchSetting"
                Layout.fillWidth: true
                text: qsTr("Scan watched folders on launch")
                checked: dialog.uiPrefs && dialog.uiPrefs.scanOnLaunch
                onToggled: dialog.uiPrefs.scanOnLaunch = checked
            }
            EchoSettingsRow {
                Layout.fillWidth: true
                title: qsTr("Watched folders")
                detail: qsTr("Add folders, scan for new sounds, or reconnect missing files.")
                EchoButton {
                    ghost: true
                    text: qsTr("Manage folders")
                    onClicked: { dialog.close(); dialog.libraryRequested(); }
                }
            }
            EchoSectionLabel { Layout.fillWidth: true; text: qsTr("Library catalog") }
            EchoTextField { Layout.fillWidth: true; text: backend.catalogPath; readOnly: true; Accessible.name: qsTr("Library catalog") }
            EchoSectionLabel { Layout.fillWidth: true; text: qsTr("Waveform cache") }
            EchoTextField { Layout.fillWidth: true; text: backend.cacheRoot; readOnly: true; Accessible.name: qsTr("Waveform cache") }
        }
    }

    Component {
        id: wavePage
        ColumnLayout {
            spacing: 13
            EchoSectionLabel {
                Layout.fillWidth: true
                text: qsTr("Wave application path")
                hint: qsTr("Echo discovers Wave automatically. Set a path to use a specific installation.")
            }
            RowLayout {
                Layout.fillWidth: true
                EchoTextField {
                    id: pathInput
                    objectName: "wavePathSetting"
                    Layout.fillWidth: true
                    text: waveApp.environmentPath || waveApp.configuredPath
                    placeholderText: qsTr("Automatic discovery")
                    Accessible.name: qsTr("Wave application path")
                    enabled: !waveApp.checking && !waveApp.environmentPath
                    onAccepted: waveApp.setPath(text)
                    Connections {
                        target: waveApp
                        function onChanged(): void {
                            if (!waveApp.checking && !waveApp.errorText)
                                pathInput.text = waveApp.environmentPath || waveApp.configuredPath;
                        }
                    }
                }
                EchoButton {
                    ghost: true
                    text: qsTr("Browse…")
                    enabled: pathInput.enabled
                    onClicked: wavePicker.open()
                }
                EchoButton {
                    text: qsTr("Apply")
                    enabled: pathInput.enabled && pathInput.text.trim() !== waveApp.configuredPath
                    onClicked: waveApp.setPath(pathInput.text)
                }
            }
            FileDialog {
                id: wavePicker
                title: qsTr("Choose Wave")
                fileMode: FileDialog.OpenFile
                onAccepted: waveApp.chooseFile(selectedFile)
            }
            Text {
                Layout.fillWidth: true
                visible: !!waveApp.environmentPath || !!waveApp.errorText
                text: waveApp.errorText || qsTr("The launch environment specifies the Wave path.")
                color: waveApp.errorText ? Theme.warningText : Theme.textSecondary
                wrapMode: Text.WordWrap
                font.pixelSize: 12
            }
            EchoSettingsRow {
                Layout.fillWidth: true
                title: qsTr("Editor")
                detail: waveApp.checking ? qsTr("Checking local installations…") : waveApp.editorPath || qsTr("Wave was not found.")
            }
            EchoSettingsRow {
                Layout.fillWidth: true
                title: qsTr("Background rendering")
                detail: waveApp.rendererPath ? (waveApp.rendererPath === waveApp.editorPath ? qsTr("Available in this installation") : waveApp.rendererPath)
                    : waveApp.checking ? "" : qsTr("Requires a Wave version that supports listening renders.")
            }
            RowLayout {
                EchoButton {
                    text: qsTr("Use automatic discovery")
                    ghost: true
                    enabled: !!waveApp.configuredPath && !waveApp.checking && !waveApp.environmentPath
                    onClicked: waveApp.setPath("")
                }
                EchoButton {
                    text: qsTr("Check again")
                    ghost: true
                    enabled: !waveApp.checking
                    onClicked: waveApp.refresh()
                }
            }
        }
    }

    Component {
        id: analysisPage
        ColumnLayout {
            spacing: 15
            EchoSectionLabel {
                Layout.fillWidth: true
                text: qsTr("Infer Runtime")
                hint: qsTr("Used for transcription and sound recognition.")
            }
            EchoTextField {
                id: endpoint
                Layout.fillWidth: true
                text: dialog.inferencePrefs ? dialog.inferencePrefs.runtimeEndpoint : ""
                placeholderText: qsTr("Automatic (Infra Discovery)")
                Accessible.name: qsTr("Runtime endpoint")
                onEditingFinished: if (dialog.inferencePrefs) dialog.inferencePrefs.runtimeEndpoint = text
            }
            EchoSettingsRow {
                Layout.fillWidth: true
                title: qsTr("Consumer credential")
                detail: qsTr("Endpoint changes take effect after restarting Echo.")
                Text {
                    text: dialog.inferencePrefs && dialog.inferencePrefs.credentialAvailable ? qsTr("Available") : qsTr("Missing")
                    color: Theme.textSecondary
                    font.pixelSize: 12
                }
            }
        }
    }
}
