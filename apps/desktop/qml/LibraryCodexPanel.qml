//! Codex conversation, local evidence, and explicit review of library proposals.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import EchoDesktop

Rectangle {
    id: panel
    objectName: "libraryCodexPanel"

    required property var controller
    required property var transport
    required property var recordingName
    property bool showSettings: false

    signal localSearchRequested
    signal closeRequested
    signal approveRequested(string proposalId)
    signal dismissRequested(string proposalId)
    signal revealRequested(string assetId)

    color: Theme.panelRaised

    onVisibleChanged: {
        if (visible && controller.allowed && controller.models.length === 0 && !controller.busy)
            controller.discover();
    }

    function position(millis: double): string {
        const seconds = Math.floor(millis / 1000);
        return Math.floor(seconds / 60) + ":" + String(seconds % 60).padStart(2, "0");
    }

    function send(): void {
        if (controller.send(prompt.text))
            prompt.clear();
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
            spacing: 6
            Text {
                Layout.fillWidth: true
                text: "Codex"
                color: Theme.textPrimary
                font.pixelSize: Theme.fontBody
                font.weight: Font.DemiBold
            }
            EchoButton {
                text: qsTr("Local search")
                ghost: true
                implicitHeight: Theme.compactControlHeight
                onClicked: panel.localSearchRequested()
            }
            EchoIconButton {
                source: "qrc:/EchoDesktop/icons/plus.svg"
                toolTipText: qsTr("New Codex conversation")
                accessibleName: toolTipText
                buttonSize: 27
                enabled: panel.controller.allowed && !panel.controller.busy
                onClicked: panel.controller.newConversation()
            }
            EchoIconButton {
                source: "qrc:/EchoDesktop/icons/tune.svg"
                toolTipText: qsTr("Codex settings")
                accessibleName: toolTipText
                buttonSize: 27
                onClicked: panel.showSettings = !panel.showSettings
            }
            EchoIconButton {
                source: "qrc:/EchoDesktop/icons/circle-x.svg"
                toolTipText: qsTr("Close assistant")
                accessibleName: toolTipText
                buttonSize: 27
                onClicked: panel.closeRequested()
            }
        }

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
                    visible: !panel.controller.allowed
                    text: qsTr("Use the Codex account signed in on this device. Codex receives the instructions you send and anonymous tool receipts. Recordings, transcripts, names, and file paths stay in Echo.")
                    wrapMode: Text.WordWrap
                    color: Theme.textSecondary
                    font.pixelSize: Theme.fontBody
                }
                EchoButton {
                    objectName: "enableLibraryCodex"
                    visible: !panel.controller.allowed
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
                    delegate: Text {
                        required property var modelData
                        Layout.fillWidth: true
                        text: panel.toolTitle(modelData.tool)
                        wrapMode: Text.WordWrap
                        color: Theme.textSecondary
                        font.pixelSize: Theme.fontMeta
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    visible: panel.controller.busy || panel.controller.library.searching === true
                    BusyIndicator {
                        Layout.preferredWidth: 17
                        Layout.preferredHeight: 17
                        running: parent.visible
                    }
                    Text {
                        Layout.fillWidth: true
                        text: panel.controller.status === "connecting" ? qsTr("Connecting to Codex…")
                              : panel.controller.library.searching ? qsTr("Checking the library on this device…")
                                                                   : qsTr("Codex is working…")
                        color: Theme.textSecondary
                        font.pixelSize: Theme.fontBody
                    }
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
                Repeater {
                    model: panel.controller.library.matches ?? []
                    delegate: ColumnLayout {
                        required property var modelData
                        Layout.fillWidth: true
                        spacing: 4
                        EchoButton {
                            Layout.fillWidth: true
                            implicitHeight: Theme.compactControlHeight
                            text: panel.recordingName(modelData.assetId)
                            ghost: true
                            onClicked: panel.revealRequested(modelData.assetId)
                        }
                        SoundSearchPassages {
                            Layout.fillWidth: true
                            visible: modelData.originalPath.length > 0
                            passages: visible ? [modelData] : []
                            transport: panel.transport
                            formatPosition: millis => panel.position(millis)
                        }
                        Text {
                            Layout.fillWidth: true
                            visible: !modelData.originalPath.length && modelData.text.length > 0
                            text: modelData.text
                            textFormat: Text.PlainText
                            wrapMode: Text.Wrap
                            color: Theme.textSecondary
                            font.pixelSize: Theme.fontBody
                        }
                    }
                }

                Rectangle {
                    id: proposalCard
                    readonly property var proposal: panel.controller.library.proposal ?? null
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
                    visible: panel.controller.library.reviewStatus === "failed" || panel.controller.library.reviewStatus === "scope_changed"
                    text: panel.controller.library.reviewStatus === "scope_changed"
                          ? qsTr("The library scope changed. Ask Codex to prepare the action again.")
                          : qsTr("Echo could not apply this proposal.")
                    wrapMode: Text.WordWrap
                    color: Theme.textSecondary
                    font.pixelSize: Theme.fontBody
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

            Rectangle {
                Layout.fillWidth: true
                visible: panel.controller.allowed
                radius: 10
                color: Theme.window
                border.color: prompt.activeFocus ? Theme.accent : Theme.border
                implicitHeight: input.implicitHeight + 14
                ColumnLayout {
                    id: input
                    width: parent.width - 14
                    x: 7
                    y: 7
                    spacing: 4

                    TextArea {
                        id: prompt
                        objectName: "libraryCodexPrompt"
                        Layout.fillWidth: true
                        Layout.preferredHeight: 53
                        padding: 4
                        wrapMode: TextEdit.Wrap
                        textFormat: TextEdit.PlainText
                        placeholderText: qsTr("Ask Codex to search or organize this library…")
                        Accessible.name: placeholderText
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
                        Item { Layout.fillWidth: true }
                        EchoButton {
                            visible: panel.controller.busy
                            text: qsTr("Stop Codex")
                            ghost: true
                            onClicked: panel.controller.stop()
                        }
                        EchoButton {
                            objectName: "sendLibraryCodexPrompt"
                            text: qsTr("Send to Codex")
                            enabled: !panel.controller.busy && panel.controller.models.length > 0 && prompt.text.trim().length > 0
                            onClicked: panel.send()
                        }
                    }
                }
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
