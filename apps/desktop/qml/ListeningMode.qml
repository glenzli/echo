import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import EchoDesktop
import "Timecode.js" as Timecode

Popup {
    id: mode
    objectName: "listeningMode"

    required property var transport
    required property var catalogBackend
    property var passageStore: null
    property string collectionName: ""
    property int unavailablePassages: 0
    property real savedQueueId: 0
    property var openingPosition: null
    property var lastSavedPosition: null
    property bool saveFailed: false
    readonly property alias session: listening

    function present(sounds: var, collection: string, scope: string, includeGenerated: bool): void {
        listening.reset();
        listening.originalPassages = false;
        unavailablePassages = 0;
        savedQueueId = 0;
        listening.candidates = Array.from(sounds);
        listening.scope = scope;
        listening.includeGenerated = scope !== "originals" && includeGenerated;
        collectionName = collection;
        open();
    }

    function presentPassages(sounds: var, name: string, excluded: int, gapMillis: int, queueId: real, resume: var): void {
        listening.reset();
        listening.originalPassages = true;
        listening.order = "current";
        listening.gapMillis = gapMillis;
        listening.candidates = sounds;
        listening.scope = "originals";
        listening.includeGenerated = false;
        unavailablePassages = excluded;
        savedQueueId = queueId;
        openingPosition = resume;
        lastSavedPosition = null;
        saveFailed = false;
        collectionName = name;
        open();
    }

    function savePosition(): void {
        if (!savedQueueId || !passageStore || !listening.startedClip)
            return;
        const point = listening.passageCheckpoint();
        if (!point || (point.bookmarkId === lastSavedPosition?.bookmarkId
                && point.sourceMillis === lastSavedPosition?.sourceMillis))
            return;
        saveFailed = !passageStore.checkpoint(savedQueueId, point.bookmarkId, point.sourceMillis);
        if (!saveFailed)
            lastSavedPosition = point;
    }

    parent: Overlay.overlay
    width: parent ? parent.width : 0
    height: parent ? parent.height : 0
    padding: 0
    modal: true
    focus: true
    closePolicy: Popup.CloseOnEscape
    onOpened: {
        body.forceActiveFocus();
        if (listening.originalPassages) {
            listening.startFrom(openingPosition?.bookmarkId ?? 0, openingPosition?.sourceMillis ?? 0);
            if (listening.phase === "clip")
                savePosition();
        }
    }
    onClosed: {
        savePosition();
        savedQueueId = 0;
        listening.reset();
        listening.candidates = [];
    }

    background: Rectangle { color: Theme.window }

    Timer {
        interval: 5000
        repeat: true
        running: mode.opened && mode.savedQueueId > 0 && listening.phase !== "ended"
        onTriggered: mode.savePosition()
    }
    Connections {
        target: listening
        function onPhaseChanged(): void {
            if (["ended", "gap-paused", "unavailable", "interrupted"].includes(listening.phase))
                mode.savePosition();
        }
    }
    Connections {
        target: mode.transport
        function onStateChanged(): void {
            if (listening.phase === "clip" && mode.transport.active && !mode.transport.playing)
                mode.savePosition();
        }
    }
    Connections {
        target: Qt.application
        function onAboutToQuit(): void { mode.savePosition(); }
    }

    contentItem: Item {
        id: body

        ListeningSession {
            id: listening
            objectName: "libraryListeningSession"
            transport: mode.transport
            catalogBackend: mode.catalogBackend
        }

        RowLayout {
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: parent.top
            anchors.margins: 26
            Text {
                text: qsTr("Listening mode")
                color: Theme.textPrimary
                font.pixelSize: 18
                font.bold: true
            }
            Item { Layout.fillWidth: true }
            EchoButton {
                ghost: true
                text: qsTr("Close")
                onClicked: mode.close()
            }
        }

        ColumnLayout {
            anchors.centerIn: parent
            width: Math.min(parent.width - 64, 540)
            spacing: 18

            Text {
                Layout.fillWidth: true
                text: mode.collectionName
                color: Theme.textSecondary
                horizontalAlignment: Text.AlignHCenter
                elide: Text.ElideRight
                font.pixelSize: Theme.fontBody
            }

            Text {
                Layout.fillWidth: true
                Accessible.role: Accessible.StaticText
                Accessible.name: text
                text: {
                    const sound = listening.current;
                    if (listening.phase === "ended")
                        return listening.skipped.length === listening.queue.length ? qsTr("No sounds could be played") : qsTr("End of sequence");
                    if (!sound)
                        return qsTr("%1 sounds ready to play").arg(listening.eligible.length);
                    return sound.soundCaption || sound.sourceTitle || (sound.displayPath || sound.path).split(/[\\/]/).pop();
                }
                color: Theme.textPrimary
                horizontalAlignment: Text.AlignHCenter
                elide: Text.ElideRight
                font.pixelSize: 32
                font.weight: Font.DemiBold
            }

            GridLayout {
                visible: listening.phase === "ready"
                Layout.alignment: Qt.AlignHCenter
                columns: 2
                columnSpacing: 18
                rowSpacing: 10

                Label { text: qsTr("Play order"); color: Theme.textPrimary }
                EchoComboBox {
                    Layout.preferredWidth: 172
                    Accessible.name: qsTr("Play order")
                    model: [qsTr("Newest first"), qsTr("Oldest first"), qsTr("Current order")]
                    selectionIndex: ["newest", "oldest", "current"].indexOf(listening.order)
                    onActivated: listening.order = ["newest", "oldest", "current"][currentIndex]
                }
                Label { text: qsTr("Between sounds"); color: Theme.textPrimary }
                EchoComboBox {
                    Layout.preferredWidth: 172
                    Accessible.name: qsTr("Between sounds")
                    model: [qsTr("Continuous"), qsTr("2 seconds"), qsTr("5 seconds")]
                    selectionIndex: [0, 2000, 5000].indexOf(listening.gapMillis)
                    onActivated: listening.gapMillis = [0, 2000, 5000][currentIndex]
                }

                EchoCheckBox {
                    Layout.columnSpan: 2
                    visible: listening.scope !== "originals"
                    text: qsTr("Include sounds with generated sources")
                    checked: listening.includeGenerated
                    onToggled: listening.includeGenerated = checked
                }
            }

            Text {
                Layout.fillWidth: true
                visible: text.length > 0
                color: Theme.textSecondary
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
                text: {
                    switch (listening.phase) {
                    case "ready": {
                        const excluded = listening.candidates.length - listening.eligible.length;
                        return excluded > 0 ? qsTr("%1 unavailable or excluded").arg(excluded) : "";
                    }
                    case "gap": return qsTr("Between sounds");
                    case "gap-paused": return qsTr("Paused between sounds");
                    case "clip": return listening.originalPassages && !listening.playing ? qsTr("Paused") : "";
                    case "unavailable": return listening.transport.errorText || qsTr("This sound could not be played.");
                    case "interrupted": return qsTr("Playback interrupted");
                    default: return "";
                    }
                }
            }

            ProgressBar {
                Layout.fillWidth: true
                visible: !!listening.current && listening.phase !== "ended"
                from: listening.current ? Number(listening.current.trimStartMillis || 0) : 0
                to: listening.current ? Number(listening.current.trimEndMillis || listening.current.durationMillis) : 1
                value: listening.phase === "gap" || listening.phase === "gap-paused"
                    || (["unavailable", "interrupted"].includes(listening.phase) && listening.retryIndex !== listening.index)
                    ? to : listening.position
                Accessible.name: listening.originalPassages ? qsTr("Current passage progress") : qsTr("Current sound progress")
            }

            Text {
                Layout.alignment: Qt.AlignHCenter
                visible: listening.originalPassages && !!listening.current && listening.phase !== "ended"
                text: visible ? qsTr("Original · %1 to %2").arg(Timecode.format(listening.current.trimStartMillis))
                    .arg(Timecode.format(listening.current.trimEndMillis)) : ""
                color: Theme.textSecondary
                font.pixelSize: Theme.fontMeta
            }

            Text {
                Layout.alignment: Qt.AlignHCenter
                visible: listening.originalPassages && ["clip", "unavailable", "interrupted"].includes(listening.phase)
                text: {
                    if (!visible)
                        return "";
                    if (listening.phase === "clip")
                        return qsTr("Position · %1").arg(Timecode.format(listening.position));
                    const retry = listening.queue[listening.retryIndex];
                    const point = listening.passageCheckpoint();
                    return retry && point ? qsTr("Resume %1 at %2").arg(retry.soundCaption)
                        .arg(Timecode.format(point.sourceMillis)) : "";
                }
                textFormat: Text.PlainText
                color: Theme.textPrimary
                font.pixelSize: Theme.fontMeta
            }

            Text {
                Layout.fillWidth: true
                visible: listening.originalPassages && (mode.saveFailed || !!mode.openingPosition?.skippedSavedPassage)
                text: mode.saveFailed ? qsTr("Echo couldn’t save this queue position.")
                    : qsTr("The saved passage is unavailable. Continuing with the next available passage.")
                color: Theme.warningText
                wrapMode: Text.WordWrap
                horizontalAlignment: Text.AlignHCenter
            }

            Text {
                Layout.alignment: Qt.AlignHCenter
                visible: listening.skipped.length + mode.unavailablePassages > 0
                text: listening.originalPassages
                    ? listening.lastSkippedPassage
                        ? qsTr("%1 passages skipped · Last skip: %2").arg(listening.skipped.length + mode.unavailablePassages)
                            .arg(listening.lastSkippedPassage)
                        : qsTr("%1 passages skipped").arg(listening.skipped.length + mode.unavailablePassages)
                    : qsTr("%1 sounds skipped").arg(listening.skipped.length)
                textFormat: Text.PlainText
                color: Theme.textSecondary
                Accessible.role: Accessible.StaticText
                Accessible.name: text
            }

            Text {
                Layout.alignment: Qt.AlignHCenter
                visible: listening.index >= 0
                Accessible.role: Accessible.StaticText
                Accessible.name: text
                text: {
                    const place = qsTr("%1 of %2").arg(listening.index + 1).arg(listening.queue.length);
                    const sound = listening.current;
                    if (listening.originalPassages || !sound || listening.phase === "ended")
                        return place;
                    const recorded = sound.recordedAtMillis > 0;
                    const millis = recorded ? sound.recordedAtMillis : sound.importedAtMillis;
                    const date = new Date(millis).toLocaleDateString(Qt.locale(), Locale.ShortFormat);
                    return place + "  ·  " + (recorded ? qsTr("Recorded %1").arg(date) : qsTr("Added %1").arg(date));
                }
                color: Theme.textSecondary
                font.pixelSize: Theme.fontBody
            }

            RowLayout {
                Layout.alignment: Qt.AlignHCenter
                spacing: 12

                EchoButton {
                    visible: listening.index >= 0
                    enabled: listening.previousIndex >= 0
                    ghost: true
                    text: listening.originalPassages ? qsTr("Previous passage") : qsTr("Previous sound")
                    onClicked: listening.previous()
                }
                EchoButton {
                    objectName: "listeningPlayPause"
                    enabled: listening.phase !== "ready" || listening.eligible.length > 0
                    text: listening.phase === "ready" ? qsTr("Start listening")
                        : listening.playing ? qsTr("Pause")
                        : listening.phase === "ended" ? qsTr("Play again")
                        : listening.originalPassages ? qsTr("Resume") : qsTr("Play")
                    onClicked: listening.toggle()
                }
                EchoButton {
                    visible: listening.index >= 0
                    enabled: listening.index + 1 < listening.queue.length
                    ghost: true
                    text: listening.originalPassages ? qsTr("Next passage") : qsTr("Next sound")
                    onClicked: listening.next()
                }
            }
        }

        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            anchors.bottomMargin: 26
            color: Theme.textSecondary
            font.pixelSize: Theme.fontMeta
            text: qsTr("Space  Play or pause    ·    ← / →  Previous or next    ·    Esc  Close")
        }

        Shortcut {
            enabled: mode.opened && (listening.index >= 0 || body.activeFocus && listening.eligible.length > 0)
            sequence: "Space"
            onActivated: listening.toggle()
        }
        Shortcut { enabled: mode.opened && listening.previousIndex >= 0; sequence: "Left"; onActivated: listening.previous() }
        Shortcut { enabled: mode.opened && listening.index >= 0 && listening.index + 1 < listening.queue.length; sequence: "Right"; onActivated: listening.next() }
    }
}
