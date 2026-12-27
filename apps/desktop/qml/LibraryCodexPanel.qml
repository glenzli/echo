//! Codex conversation, local evidence, and explicit review of library proposals.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import EchoDesktop

Item {
    id: panel
    objectName: "libraryCodexPanel"

    required property var controller
    required property var transport
    required property var recordingName
    property bool showSettings: false
    property string revealedProposalId: ""

    signal approveRequested(string proposalId)
    signal dismissRequested(string proposalId)
    signal revealRequested(string assetId)
    signal bookmarkRequested(string assetId, var passage)

    onVisibleChanged: {
        if (visible && controller.allowed && controller.models.length === 0 && !controller.busy)
            controller.discover();
        revealProposal();
    }

    function replyMarkup(text: string): string {
        return text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
            .replace(/\*\*([^*\n]+)\*\*/g, "<b>$1</b>").replace(/\r?\n/g, "<br>");
    }

    function errorText(code: string): string {
        switch (code) {
        case "codex_unavailable": return qsTr("Codex was not found. Check the executable in Codex settings.");
        case "codex_login_required": return qsTr("Sign in to Codex on this Mac, then reconnect.");
        case "codex_isolation_unavailable": return qsTr("This Codex version could not open the required isolated session.");
        case "codex_timeout": return qsTr("Codex took too long to respond. Try again.");
        case "codex_input_too_long": return qsTr("Use up to 600 characters in a Codex message.");
        default: return qsTr("Codex could not complete this request.");
        }
    }

    function toolTitle(tool: string): string {
        switch (tool) {
        case "echo_library_context": return qsTr("Check the current library scope");
        case "echo_search_library": return qsTr("Search the local library");
        case "echo_prepare_listening": return qsTr("Prepare a listening sequence");
        case "echo_prepare_collection": return qsTr("Prepare a new collection");
        default: return qsTr("Check the review status");
        }
    }

    readonly property var pendingProposal: controller.library.proposal ?? null
    onPendingProposalChanged: revealProposal()

    function revealProposal(): void {
        const id = pendingProposal?.id ?? "";
        if (!visible || !id || id === revealedProposalId)
            return;
        revealedProposalId = id;
        Qt.callLater(() => {
            if (visible && pendingProposal?.id === id)
                feed.contentItem.contentY = Math.max(0, proposalCard.y + proposalCard.height - feed.availableHeight);
        });
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        ColumnLayout {
            visible: panel.showSettings
            Layout.fillWidth: true
            Layout.leftMargin: 12
            Layout.rightMargin: 12
            Layout.bottomMargin: 10
            spacing: 6
            Text {
                text: qsTr("Codex executable")
                color: Theme.textPrimary
                font.pixelSize: Theme.fontBody
            }
            EchoTextField {
                Layout.fillWidth: true
                text: panel.controller.executable
                placeholderText: qsTr("Discover automatically")
                enabled: !panel.controller.busy
                onEditingFinished: panel.controller.executable = text
            }
            EchoButton {
                visible: panel.controller.allowed
                text: qsTr("Turn off Codex chat")
                ghost: true
                onClicked: panel.controller.setAllowed(false)
            }
        }

        ScrollView {
            id: feed
            Layout.fillWidth: true
            Layout.fillHeight: true
            leftPadding: 14
            rightPadding: 14
            topPadding: 7
            bottomPadding: 12
            contentWidth: availableWidth
            clip: true
            ScrollBar.horizontal.policy: ScrollBar.AlwaysOff

            ColumnLayout {
                width: feed.availableWidth
                spacing: 11

                Text {
                    Layout.fillWidth: true
                    visible: !panel.controller.allowed && (!panel.controller.externalConnected || panel.showSettings)
                    text: qsTr("Use the Codex account signed in on this device. Codex receives the instructions you send and anonymous tool receipts. Recordings, transcripts, names, and file paths stay in Echo.")
                    wrapMode: Text.WordWrap
                    color: Theme.textSecondary
                    font.pixelSize: Theme.fontBody
                }
                EchoButton {
                    objectName: "enableLibraryCodex"
                    visible: !panel.controller.allowed && (!panel.controller.externalConnected || panel.showSettings)
                    text: qsTr("Enable Codex chat")
                    onClicked: panel.controller.setAllowed(true)
                }
                Text {
                    Layout.fillWidth: true
                    visible: panel.controller.allowed && panel.controller.messages.length === 0
                    text: qsTr("Ask Codex to find recordings, put them in a listening order, or prepare a collection.")
                    wrapMode: Text.WordWrap
                    color: Theme.textSecondary
                    font.pixelSize: Theme.fontBody
                }

                Repeater {
                    model: panel.controller.messages
                    delegate: Rectangle {
                        required property var modelData
                        readonly property bool userMessage: modelData.role === "user"
                        Layout.fillWidth: true
                        Layout.leftMargin: userMessage ? 20 : 0
                        radius: 10
                        color: userMessage ? Theme.surfaceSubtle : "transparent"
                        implicitHeight: message.implicitHeight + 16
                        Text {
                            id: message
                            anchors.fill: parent
                            anchors.margins: 8
                            text: userMessage ? modelData.text : panel.replyMarkup(modelData.text)
                            textFormat: userMessage ? Text.PlainText : Text.StyledText
                            wrapMode: Text.Wrap
                            color: Theme.textPrimary
                            font.pixelSize: Theme.fontBody
                        }
                    }
                }

                Repeater {
                    model: panel.controller.activity.filter(item => item.status !== "running")
                    delegate: LibraryAssistantStep {
                        required property var modelData
                        Layout.fillWidth: true
                        label: panel.toolTitle(modelData.tool)
                    }
                }

                LibraryAssistantStep {
                    Layout.fillWidth: true
                    visible: panel.controller.busy || panel.controller.library.searching === true
                    busy: visible
                    label: panel.controller.status === "connecting" ? qsTr("Connecting to Codex…")
                           : panel.controller.library.searching ? qsTr("Checking the library on this device…")
                                                                : qsTr("Codex is working…")
                }
                Text {
                    Layout.fillWidth: true
                    visible: panel.controller.errorCode.length > 0
                    text: panel.errorText(panel.controller.errorCode)
                    color: Theme.textPrimary
                    wrapMode: Text.WordWrap
                    font.pixelSize: Theme.fontBody
                }
                EchoButton {
                    visible: panel.controller.errorCode.length > 0 && panel.controller.models.length === 0
                    enabled: !panel.controller.busy
                    text: qsTr("Reconnect Codex")
                    ghost: true
                    onClicked: panel.controller.discover()
                }

                Text {
                    Layout.fillWidth: true
                    visible: panel.controller.library.status === "no_evidence" || panel.controller.library.status === "unavailable"
                    text: panel.controller.library.status === "no_evidence"
                          ? qsTr("Echo could not verify a matching passage.")
                          : qsTr("Echo could not finish checking the passages.")
                    wrapMode: Text.WordWrap
                    color: Theme.textSecondary
                    font.pixelSize: Theme.fontBody
                }
                Rectangle {
                    id: proposalCard
                    readonly property var proposal: panel.pendingProposal
                    Layout.fillWidth: true
                    visible: proposal !== null
                    radius: 10
                    color: Theme.surfaceSubtle
                    border.color: Theme.border
                    implicitHeight: review.implicitHeight + 20

                    ColumnLayout {
                        id: review
                        anchors.fill: parent
                        anchors.margins: 10
                        spacing: 7

                        Text {
                            Layout.fillWidth: true
                            text: proposalCard.proposal?.kind === "listening"
                                  ? qsTr("Listening sequence")
                                  : qsTr("New collection")
                            color: Theme.textPrimary
                            font.pixelSize: Theme.fontBody
                            font.weight: Font.DemiBold
                        }
                        Text {
                            Layout.fillWidth: true
                            visible: text.length > 0
                            text: proposalCard.proposal?.name ?? ""
                            textFormat: Text.PlainText
                            wrapMode: Text.Wrap
                            color: Theme.textPrimary
                            font.pixelSize: Theme.fontBody
                        }
                        Repeater {
                            model: proposalCard.proposal?.matches ?? []
                            delegate: Text {
                                required property var modelData
                                Layout.fillWidth: true
                                text: panel.recordingName(modelData.assetId)
                                textFormat: Text.PlainText
                                elide: Text.ElideRight
                                color: Theme.textSecondary
                                font.pixelSize: Theme.fontBody
                            }
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            Item { Layout.fillWidth: true }
                            EchoButton {
                                text: qsTr("Dismiss proposal")
                                ghost: true
                                onClicked: panel.dismissRequested(proposalCard.proposal.id)
                            }
                            EchoButton {
                                objectName: "approveCodexLibraryProposal"
                                text: proposalCard.proposal?.kind === "listening"
                                      ? qsTr("Open Listening Mode") : qsTr("Create collection")
                                onClicked: panel.approveRequested(proposalCard.proposal.id)
                            }
                        }
                    }
                }
                Text {
                    Layout.fillWidth: true
                    visible: text.length > 0
                    text: {
                        switch (panel.controller.library.reviewStatus) {
                        case "scope_changed": return qsTr("The library scope changed. Ask Codex to prepare the action again.")
                        case "failed": return qsTr("Echo could not apply this proposal.")
                        case "applied": return qsTr("Proposal applied in Echo.")
                        case "dismissed": return qsTr("Proposal dismissed.")
                        default: return ""
                        }
                    }
                    wrapMode: Text.WordWrap
                    color: Theme.textSecondary
                    font.pixelSize: Theme.fontBody
                }
                Text {
                    Layout.fillWidth: true
                    visible: (panel.controller.library.matches?.length ?? 0) > 0
                    text: qsTr("Recent library evidence")
                    color: Theme.textPrimary
                    font.pixelSize: Theme.fontBody
                    font.weight: Font.DemiBold
                }
                Repeater {
                    model: panel.controller.library.matches ?? []
                    delegate: LibraryAssistantEvidence {
                        required property var modelData
                        Layout.fillWidth: true
                        recordingTitle: panel.recordingName(modelData.assetId)
                        passage: modelData
                        transport: panel.transport
                        onRecordingRequested: panel.revealRequested(modelData.assetId)
                        onBookmarkRequested: passage => panel.bookmarkRequested(modelData.assetId, passage)
                    }
                }

            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            Layout.margins: 12
            spacing: 7

            RowLayout {
                Layout.fillWidth: true
                visible: panel.controller.allowed && panel.controller.models.length > 0
                EchoComboBox {
                    Layout.fillWidth: true
                    Accessible.name: qsTr("Codex model")
                    enabled: !panel.controller.busy
                    model: panel.controller.models.map(entry => entry.name || entry.id)
                    selectionIndex: panel.controller.models.findIndex(entry => entry.id === panel.controller.model)
                    onActivated: panel.controller.model = panel.controller.models[currentIndex].id
                }
                EchoComboBox {
                    Layout.preferredWidth: 105
                    Accessible.name: qsTr("Reasoning effort")
                    enabled: !panel.controller.busy
                    model: panel.controller.models.find(entry => entry.id === panel.controller.model)?.efforts ?? []
                    selectionIndex: model.indexOf(panel.controller.effort)
                    onActivated: panel.controller.effort = model[currentIndex]
                }
            }

            LibraryAssistantComposer {
                Layout.fillWidth: true
                visible: panel.controller.allowed
                placeholder: qsTr("Ask Codex to search or organize this library…")
                submitLabel: qsTr("Send to Codex")
                privacyLabel: qsTr("Sent to Codex")
                stopLabel: qsTr("Stop Codex")
                inputName: "libraryCodexPrompt"
                submitName: "sendLibraryCodexPrompt"
                canSubmit: !panel.controller.busy && panel.controller.models.length > 0
                busy: panel.controller.busy
                submitText: input => panel.controller.send(input)
                onStopRequested: panel.controller.stop()
            }

            Text {
                Layout.fillWidth: true
                visible: panel.controller.externalConnected
                text: qsTr("Connected to this Echo window. Open a new Codex session to use the Echo Library tools.")
                wrapMode: Text.WordWrap
                color: Theme.textSecondary
                font.pixelSize: Theme.fontMeta
            }
            Text {
                Layout.fillWidth: true
                visible: panel.controller.externalError.length > 0
                text: panel.controller.externalError === "port_unavailable"
                      ? qsTr("Another connected Echo window is using the local port.")
                      : qsTr("Echo could not register with the local Codex configuration.")
                wrapMode: Text.WordWrap
                color: Theme.textSecondary
                font.pixelSize: Theme.fontBody
            }
            EchoButton {
                objectName: "connectExternalLibraryCodex"
                Layout.fillWidth: true
                text: panel.controller.externalConnected ? qsTr("Disconnect external Codex") : qsTr("Connect external Codex")
                ghost: true
                onClicked: panel.controller.setExternalConnected(!panel.controller.externalConnected)
            }
        }
    }
}
