//! Search conversation, bounded local lookup activity, and original-audio evidence.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import EchoDesktop

Rectangle {
    id: panel
    objectName: "librarySearchAssistantPanel"

    required property bool assistantEnabled
    required property string query
    required property string status
    required property string collection
    required property var activity
    required property var hits
    required property var transport
    required property var recordingName
    property bool cloudAvailable: false
    property bool cloudEnabled: false
    readonly property bool busy: status === "pending" || status === "running"

    signal enableRequested
    signal disableRequested
    signal closeRequested
    signal retryRequested
    signal stopRequested
    signal hintRequested(string hint)
    signal recordingRequested(string id)
    signal cloudRequested
    signal codexRequested

    color: Theme.panelRaised

    function formatPosition(millis: double): string {
        const seconds = Math.floor(millis / 1000);
        const minutes = Math.floor(seconds / 60);
        const clock = (minutes % 60) + ":" + String(seconds % 60).padStart(2, "0");
        return minutes < 60 ? clock : Math.floor(minutes / 60) + ":" + clock.padStart(5, "0");
    }

    function send(): void {
        const hint = composer.text.trim();
        if (assistantEnabled && hint.length > 0) {
            hintRequested(hint);
            composer.clear();
        }
    }

    Rectangle {
        anchors { left: parent.left; top: parent.top; bottom: parent.bottom }
        width: 1
        color: Theme.border
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        RowLayout {
            Layout.fillWidth: true
            Layout.margins: 12
            spacing: 8
            EchoIcon {
                source: "qrc:/EchoDesktop/icons/sparkles.svg"
                size: 15
                color: Theme.textSecondary
            }
            Text {
                Layout.fillWidth: true
                text: qsTr("Search assistant")
                color: Theme.textPrimary
                font.pixelSize: Theme.fontBody
                font.weight: Font.DemiBold
            }
            EchoButton {
                text: "Codex"
                ghost: true
                implicitHeight: Theme.compactControlHeight
                onClicked: panel.codexRequested()
            }
            EchoIconButton {
                visible: panel.assistantEnabled
                source: "qrc:/EchoDesktop/icons/clear-selection.svg"
                toolTipText: qsTr("Turn off search assistance")
                accessibleName: toolTipText
                buttonSize: 27
                onClicked: panel.disableRequested()
            }
            EchoIconButton {
                source: "qrc:/EchoDesktop/icons/circle-x.svg"
                toolTipText: qsTr("Close assistant")
                accessibleName: toolTipText
                buttonSize: 27
                onClicked: panel.closeRequested()
            }
        }

        ScrollView {
            id: feed
            Layout.fillWidth: true
            Layout.fillHeight: true
            leftPadding: 14
            rightPadding: 14
            topPadding: 6
            bottomPadding: 12
            contentWidth: availableWidth
            clip: true
            ScrollBar.horizontal.policy: ScrollBar.AlwaysOff

            ColumnLayout {
                width: feed.availableWidth
                spacing: 12

                ColumnLayout {
                    Layout.fillWidth: true
                    visible: !panel.assistantEnabled
                    spacing: 10
                    Text {
                        Layout.fillWidth: true
                        text: qsTr("Search for the words you remember.")
                        color: Theme.textPrimary
                        font.pixelSize: 16
                        font.weight: Font.DemiBold
                        wrapMode: Text.WordWrap
                    }
                    Text {
                        Layout.fillWidth: true
                        text: qsTr("When a search has weak evidence, Echo uses the local model to try other words and check transcript passages. Recordings and transcripts stay on this device.")
                        color: Theme.textSecondary
                        font.pixelSize: Theme.fontBody
                        wrapMode: Text.WordWrap
                    }
                    Text {
                        Layout.fillWidth: true
                        text: qsTr("Cloud expansion is optional and sends only the search text you confirm.")
                        color: Theme.textSecondary
                        font.pixelSize: Theme.fontBody
                        wrapMode: Text.WordWrap
                    }
                    EchoButton {
                        objectName: "enableLocalSearchAssistant"
                        text: qsTr("Enable local search assistance")
                        onClicked: panel.enableRequested()
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.leftMargin: 20
                    visible: panel.assistantEnabled && panel.query.length > 0
                    radius: 10
                    color: Theme.surfaceSubtle
                    implicitHeight: userQuery.implicitHeight + 18
                    Text {
                        id: userQuery
                        anchors.fill: parent
                        anchors.margins: 9
                        text: panel.query
                        textFormat: Text.PlainText
                        wrapMode: Text.Wrap
                        color: Theme.textPrimary
                        font.pixelSize: Theme.fontBody
                    }
                }

                Text {
                    visible: panel.assistantEnabled && panel.query.length === 0
                    Layout.fillWidth: true
                    text: qsTr("Ask for a meeting, a topic, or something you heard.")
                    color: Theme.textSecondary
                    font.pixelSize: Theme.fontBody
                    wrapMode: Text.WordWrap
                }

                Repeater {
                    model: panel.assistantEnabled ? panel.activity : []
                    delegate: RowLayout {
                        required property var modelData
                        Layout.fillWidth: true
                        spacing: 6
                        EchoIcon {
                            Layout.alignment: Qt.AlignTop
                            source: "qrc:/EchoDesktop/icons/history.svg"
                            size: 12
                            color: Theme.textMuted
                        }
                        Text {
                            Layout.fillWidth: true
                            text: modelData.terms.length > 0
                                  ? qsTr("Searched %1 · Checked %2 passages").arg(modelData.terms.join(" · ")).arg(modelData.checked)
                                  : modelData.checked > 0 ? qsTr("Checked %1 passages").arg(modelData.checked)
                                                        : qsTr("Planned the search from your query")
                            textFormat: Text.PlainText
                            wrapMode: Text.Wrap
                            color: Theme.textSecondary
                            font.pixelSize: Theme.fontMeta
                        }
                    }
                }

                RowLayout {
                    visible: panel.busy
                    Layout.fillWidth: true
                    BusyIndicator { Layout.preferredWidth: 18; Layout.preferredHeight: 18; running: parent.visible }
                    Text {
                        Layout.fillWidth: true
                        text: qsTr("Checking search evidence on this device…")
                        wrapMode: Text.WordWrap
                        color: Theme.textSecondary
                        font.pixelSize: Theme.fontBody
                    }
                }

                Text {
                    Layout.fillWidth: true
                    visible: panel.assistantEnabled && text.length > 0
                    text: {
                        switch (panel.status) {
                        case "found": return qsTr("I found these passages in the recordings.")
                        case "noEvidence": return qsTr("I couldn’t verify a matching passage. Try adding a date, project name, or phrase.")
                        case "unavailable": return qsTr("The local model could not complete the review. The initial search results are still available.")
                        case "direct": return qsTr("The local search found a direct transcript match.")
                        case "stopped": return qsTr("Search review stopped.")
                        case "tooLong": return qsTr("Use up to 240 characters for search assistance.")
                        default: return ""
                        }
                    }
                    wrapMode: Text.WordWrap
                    color: Theme.textPrimary
                    font.pixelSize: Theme.fontBody
                }

                Repeater {
                    model: panel.assistantEnabled ? panel.hits : []
                    delegate: ColumnLayout {
                        required property var modelData
                        Layout.fillWidth: true
                        spacing: 5
                        EchoButton {
                            Layout.fillWidth: true
                            text: panel.recordingName(modelData.id)
                            ghost: true
                            implicitHeight: Theme.compactControlHeight
                            onClicked: panel.recordingRequested(modelData.id)
                        }
                        SoundSearchPassages {
                            Layout.fillWidth: true
                            passages: [modelData]
                            transport: panel.transport
                            formatPosition: millis => panel.formatPosition(millis)
                        }
                    }
                }

                EchoButton {
                    visible: panel.status === "direct" || panel.status === "stopped" || panel.status === "unavailable"
                    text: qsTr("Look for more passages")
                    ghost: true
                    onClicked: panel.retryRequested()
                }
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            Layout.margins: 12
            spacing: 8

            Rectangle {
                visible: panel.assistantEnabled
                Layout.fillWidth: true
                implicitHeight: entry.implicitHeight + 14
                radius: 10
                color: Theme.window
                border.color: composer.activeFocus ? Theme.accent : Theme.border
                ColumnLayout {
                    id: entry
                    width: parent.width - 14
                    x: 7
                    y: 7
                    spacing: 5
                    Text {
                        Layout.fillWidth: true
                        text: panel.collection
                        elide: Text.ElideRight
                        textFormat: Text.PlainText
                        color: Theme.textMuted
                        font.pixelSize: Theme.fontMeta
                    }
                    TextArea {
                        id: composer
                        objectName: "assistantSearchHint"
                        Layout.fillWidth: true
                        Layout.preferredHeight: 54
                        padding: 3
                        wrapMode: TextEdit.Wrap
                        placeholderText: qsTr("Add a clue to the search…")
                        Accessible.name: placeholderText
                        textFormat: TextEdit.PlainText
                        color: Theme.textPrimary
                        placeholderTextColor: Theme.textMuted
                        font.pixelSize: Theme.fontBody
                        background: Item {}
                        Keys.onReturnPressed: event => {
                            if (!inputMethodComposing && !(event.modifiers & Qt.ShiftModifier)) {
                                event.accepted = true;
                                panel.send();
                            }
                        }
                    }
                    RowLayout {
                        Layout.fillWidth: true
                        Text {
                            Layout.fillWidth: true
                            text: qsTr("On this device")
                            color: Theme.textMuted
                            font.pixelSize: Theme.fontMeta
                        }
                        EchoIconButton {
                            visible: panel.busy
                            source: "qrc:/EchoDesktop/icons/stop.svg"
                            toolTipText: qsTr("Stop search review")
                            accessibleName: toolTipText
                            buttonSize: 28
                            onClicked: panel.stopRequested()
                        }
                        EchoButton {
                            objectName: "assistantSendHint"
                            text: qsTr("Search")
                            implicitHeight: Theme.compactControlHeight
                            enabled: composer.text.trim().length > 0
                            onClicked: panel.send()
                        }
                    }
                }
            }
            EchoButton {
                visible: panel.cloudAvailable
                Layout.fillWidth: true
                text: qsTr("Expand search with cloud AI")
                ghost: true
                enabled: panel.cloudEnabled
                onClicked: panel.cloudRequested()
            }
        }
    }
}
