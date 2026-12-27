//! Search conversation, bounded local lookup activity, and original-audio evidence.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import EchoDesktop

Item {
    id: panel
    objectName: "librarySearchAssistantPanel"

    required property bool assistantEnabled
    required property string query
    required property string status
    required property var activity
    required property var hits
    required property var transport
    required property var recordingName
    property bool showSettings: false
    property bool cloudAvailable: false
    property bool cloudEnabled: false
    readonly property bool busy: status === "pending" || status === "running"

    signal enableRequested
    signal disableRequested
    signal retryRequested
    signal stopRequested
    signal hintRequested(string hint)
    signal recordingRequested(string id)
    signal bookmarkRequested(string id, var passage)
    signal cloudRequested

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        EchoButton {
            Layout.margins: 12
            visible: panel.showSettings && panel.assistantEnabled
            text: qsTr("Turn off search assistance")
            ghost: true
            onClicked: panel.disableRequested()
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
                    delegate: LibraryAssistantStep {
                        required property var modelData
                        Layout.fillWidth: true
                        label: modelData.terms.length > 0
                               ? qsTr("Searched %1 · Checked %2 passages").arg(modelData.terms.join(" · ")).arg(modelData.checked)
                               : modelData.checked > 0 ? qsTr("Checked %1 passages").arg(modelData.checked)
                                                       : qsTr("Planned the search from your query")
                    }
                }

                LibraryAssistantStep {
                    Layout.fillWidth: true
                    visible: panel.busy
                    busy: panel.busy
                    label: qsTr("Checking search evidence on this device…")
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
                    delegate: LibraryAssistantEvidence {
                        required property var modelData
                        Layout.fillWidth: true
                        recordingTitle: panel.recordingName(modelData.id)
                        passage: modelData
                        transport: panel.transport
                        onRecordingRequested: panel.recordingRequested(modelData.id)
                        onBookmarkRequested: passage => panel.bookmarkRequested(modelData.id, passage)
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
            visible: panel.assistantEnabled || panel.cloudAvailable
            spacing: 8

            LibraryAssistantComposer {
                Layout.fillWidth: true
                visible: panel.assistantEnabled
                placeholder: qsTr("Add a clue to the search…")
                submitLabel: qsTr("Search")
                privacyLabel: qsTr("On this device")
                stopLabel: qsTr("Stop search review")
                inputName: "assistantSearchHint"
                submitName: "assistantSendHint"
                canSubmit: panel.assistantEnabled
                busy: panel.busy
                submitText: hint => { panel.hintRequested(hint); return true; }
                onStopRequested: panel.stopRequested()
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
