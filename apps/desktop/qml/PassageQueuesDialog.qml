//! Reusable queues and explicit recovery of their original recordings.
import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs
import QtQuick.Layouts
import EchoDesktop
import "Timecode.js" as Timecode

EchoDialog {
    id: passages
    objectName: "passageQueuesDialog"
    preferredWidth: 790
    title: qsTr("Passage bookmarks")
    titleIcon: "qrc:/EchoDesktop/icons/marker.svg"

    property int queueId: 0
    property var queues: []
    property var rows: []
    property var health: new Map()
    property string message: ""
    property string pendingTitle: ""
    property real pendingQueueId: 0
    property bool resumeRequested: false
    property var resume: null
    readonly property var queue: queues.find(item => item.id === queueId) ?? null
    readonly property var resumeRow: resume ? rows.find(row => row.id === resume.bookmarkId) ?? null : null
    readonly property var visibleRows: {
        const terms = bookmarkFilter.text.trim().toLocaleLowerCase().split(/\s+/).filter(Boolean);
        if (queueId || terms.length === 0)
            return rows;
        return rows.filter(row => {
            const text = (row.label + " " + row.originalName).toLocaleLowerCase();
            return terms.every(term => text.includes(term));
        });
    }
    readonly property var selected: list.currentIndex >= 0 ? visibleRows[list.currentIndex] ?? null : null
    readonly property bool editable: !passageLibrary.busy
    signal listenRequested(var sounds, string name, int excluded, real savedQueueId, var position)
    signal revealRequested(string sourceId)
    onQueueIdChanged: resume = null

    function present(): void {
        if (!editable)
            return;
        message = "";
        rows = [];
        resume = null;
        open();
        reload();
    }

    function reload(): void {
        passageLibrary.request("list", {queueId: queueId || null});
    }

    function update(action: string, fields: var): void {
        message = "";
        passageLibrary.request(action, fields);
    }

    function prepare(wholeQueue: bool, fromStart: bool): void {
        pendingTitle = wholeQueue ? queue.name : selected.label;
        pendingQueueId = wholeQueue ? queueId : 0;
        resumeRequested = wholeQueue && !fromStart && !!resumeRow;
        update("prepare", {selection: wholeQueue ? {kind: "queue", id: queueId} : {kind: "bookmark", id: selected.id}});
    }

    function statusText(row: var): string {
        const status = row.status === "range" || row.status === "removed" ? row.status
            : health.get(row.sourceId) || row.status;
        switch (status) {
        case "removed": return qsTr("Original removed from library");
        case "missing": return qsTr("Original file missing");
        case "changed": return qsTr("Original file contents changed");
        case "range": return qsTr("Range outside the original");
        default: return "";
        }
    }

    function errorText(code: string): string {
        switch (code) {
        case "changed": return qsTr("The selected file’s contents do not match the original recording.");
        case "missing": return qsTr("Echo could not read the selected file.");
        case "original_removed": return qsTr("Import the original recording again to restore this bookmark.");
        case "original_moved": return qsTr("The original’s location changed. Review its current location and try again.");
        case "entry_removed":
        case "queue_removed": return qsTr("This bookmark or queue was removed.");
        default: return qsTr("Echo could not complete this bookmark or queue action.");
        }
    }

    Connections {
        target: passageLibrary
        function onFinished(action, result): void {
            if (!passages.visible)
                return;
            if (result.error) {
                passages.message = passages.errorText(result.error);
                return;
            }
            if (action === "list") {
                const selectedId = passages.selected?.id;
                const previousIndex = list.currentIndex;
                if (passages.resume && !result.resume)
                    passages.message = qsTr("The saved position was cleared. The queue will play from the beginning.");
                passages.resume = result.resume;
                passages.queues = result.queues;
                if (passages.queueId && !passages.queue) {
                    passages.queueId = 0;
                    passages.reload();
                    return;
                }
                passages.rows = result.bookmarks;
                const kept = passages.visibleRows.findIndex(row => row.id === selectedId);
                list.currentIndex = kept >= 0 ? kept : Math.min(Math.max(0, previousIndex), passages.visibleRows.length - 1);
                return;
            }
            if (action === "prepare") {
                const health = new Map(passages.health);
                const sounds = [];
                for (const row of result.bookmarks) {
                    if (row.sourceId) {
                        if (row.status === "ready")
                            health.delete(row.sourceId);
                        else if (["missing", "changed"].includes(row.status))
                            health.set(row.sourceId, row.status);
                    }
                    if (row.playback) {
                        sounds.push({
                            id: row.sourceId, bookmarkId: row.id, soundCaption: row.label, path: row.playback.path,
                            pathStatus: "present", durationMillis: row.endMillis,
                            trimStartMillis: row.startMillis, trimEndMillis: row.endMillis,
                            fileStamp: row.playback.fileStamp
                        });
                    }
                }
                passages.health = health;
                if (sounds.length === 0) {
                    passages.message = qsTr("No passages are currently available to play.");
                    return;
                }
                let position = null;
                if (passages.resumeRequested) {
                    const saved = result.resume;
                    const index = result.bookmarks.findIndex(row => row.id === saved?.bookmarkId);
                    if (index < 0) {
                        passages.message = qsTr("The saved position was cleared. The queue will play from the beginning.");
                        passages.resume = null;
                        return;
                    }
                    const next = result.bookmarks.slice(index).find(row => !!row.playback);
                    if (!next) {
                        passages.message = qsTr("Locate the saved passage’s original or start the queue from the beginning.");
                        return;
                    }
                    position = next.id === saved.bookmarkId ? saved : {
                        bookmarkId: next.id, sourceMillis: next.startMillis, skippedSavedPassage: true
                    };
                }
                passages.close();
                passages.listenRequested(sounds, passages.pendingTitle, result.bookmarks.length - sounds.length,
                                         passages.pendingQueueId, position);
                return;
            }
            if (action === "source" || action === "saveBookmark")
                return;
            if (action === "saveQueue")
                passages.queueId = result.id;
            else if (action === "deleteQueue")
                passages.queueId = 0;
            else if (action === "relocate") {
                passages.health = new Map();
                passages.message = qsTr("Original recording relinked.");
            } else if (action === "addToQueue") {
                passages.message = qsTr("Bookmark added to the listening queue.");
            }
            passages.reload();
        }
    }

    FileDialog {
        id: originalPicker
        title: qsTr("Locate original recording")
        fileMode: FileDialog.OpenFile
        property int bookmarkId: 0
        onAccepted: {
            passages.message = "";
            passageLibrary.relocate(bookmarkId, selectedFile);
        }
    }

    EchoDialog {
        id: queueName
        objectName: "passageQueueNameDialog"
        preferredWidth: 430
        property bool renaming: false
        title: renaming ? qsTr("Rename listening queue") : qsTr("New listening queue")
        onOpened: {
            queueNameField.text = renaming ? passages.queue.name : "";
            queueNameField.forceActiveFocus();
            queueNameField.selectAll();
        }
        contentItem: EchoTextField {
            id: queueNameField
            objectName: "passageQueueNameField"
            maximumLength: 160
            placeholderText: qsTr("Queue name")
            Accessible.name: placeholderText
        }
        footer: EchoDialogFooter {
            EchoButton { text: qsTr("Cancel"); ghost: true; onClicked: queueName.reject() }
            EchoButton {
                objectName: "confirmPassageQueueName"
                text: queueName.renaming ? qsTr("Save name") : qsTr("Create queue")
                enabled: passages.editable && !!queueNameField.text.trim()
                onClicked: {
                    passages.update("saveQueue", {queueId: queueName.renaming ? passages.queueId : null, name: queueNameField.text});
                    queueName.accept();
                }
            }
        }
    }

    EchoDialog {
        id: confirm
        objectName: "confirmPassageChangeDialog"
        preferredWidth: 460
        property string action: ""
        property var fields: ({})
        title: {
            if (action === "deleteQueue") return qsTr("Delete listening queue?");
            if (action === "removeFromQueue") return qsTr("Remove from queue?");
            return qsTr("Delete passage bookmark?");
        }
        contentItem: Text {
            width: 410
            color: Theme.textPrimary
            wrapMode: Text.WordWrap
            text: {
                if (confirm.action === "deleteQueue") return qsTr("The saved bookmarks will remain in your library.");
                if (confirm.action === "removeFromQueue") return qsTr("You can add this bookmark to the queue again later.");
                return qsTr("This removes the bookmark from every queue that contains it. Your audio file stays in the library.");
            }
        }
        footer: EchoDialogFooter {
            EchoButton { text: qsTr("Cancel"); ghost: true; onClicked: confirm.reject() }
            EchoButton {
                objectName: "confirmPassageChange"
                text: confirm.action === "removeFromQueue" ? qsTr("Remove") : qsTr("Delete")
                enabled: passages.editable
                onClicked: {
                    passages.update(confirm.action, confirm.fields);
                    confirm.accept();
                }
            }
        }
    }

    contentItem: ColumnLayout {
        spacing: 12
        RowLayout {
            Layout.fillWidth: true
            spacing: 8
            EchoComboBox {
                id: collection
                objectName: "passageQueuePicker"
                Layout.fillWidth: true
                Accessible.name: qsTr("Listening queue")
                enabled: passages.editable
                model: [qsTr("All bookmarks")].concat(passages.queues.map(queue => queue.name))
                selectionIndex: passages.queues.findIndex(queue => queue.id === passages.queueId) + 1
                onActivated: {
                    passages.queueId = currentIndex ? passages.queues[currentIndex - 1].id : 0;
                    passages.message = "";
                    passages.rows = [];
                    passages.reload();
                }
            }
            EchoButton {
                objectName: "createPassageQueue"
                text: qsTr("New queue")
                enabled: passages.editable
                ghost: true
                onClicked: { queueName.renaming = false; queueName.open(); }
            }
            EchoButton {
                visible: !!passages.queue
                text: qsTr("Rename")
                enabled: passages.editable
                ghost: true
                onClicked: { queueName.renaming = true; queueName.open(); }
            }
            EchoButton {
                objectName: "deletePassageQueue"
                visible: !!passages.queue
                text: qsTr("Delete queue")
                enabled: passages.editable
                ghost: true
                onClicked: {
                    confirm.action = "deleteQueue";
                    confirm.fields = {queueId: passages.queueId};
                    confirm.open();
                }
            }
        }

        EchoTextField {
            id: bookmarkFilter
            objectName: "filterPassageBookmarks"
            Layout.fillWidth: true
            visible: !passages.queue
            placeholderText: qsTr("Find a bookmark by name or recording")
            Accessible.name: placeholderText
            onTextEdited: list.currentIndex = passages.visibleRows.length ? 0 : -1
        }

        Text {
            objectName: "passageQueueSavedPosition"
            Layout.fillWidth: true
            visible: !!passages.resumeRow
            text: visible ? qsTr("Continue from %1 · %2").arg(passages.resumeRow.label)
                .arg(Timecode.format(passages.resume.sourceMillis)) : ""
            textFormat: Text.PlainText
            elide: Text.ElideRight
            color: Theme.textSecondary
            font.pixelSize: Theme.fontMeta
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: Math.min(Math.max(176, passages.visibleRows.length * 54 + 12),
                Math.max(176, Math.min(338, passages.parent ? passages.parent.height - 340 : 338)))
            color: Theme.surfaceSubtle
            border.color: Theme.border
            radius: Theme.controlRadius

            ListView {
                id: list
                objectName: "passageBookmarkList"
                anchors.fill: parent
                anchors.margins: 5
                clip: true
                spacing: 2
                reuseItems: true
                keyNavigationEnabled: true
                model: passages.visibleRows
                ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }

                delegate: ItemDelegate {
                    id: row
                    required property var modelData
                    required property int index
                    readonly property string status: passages.statusText(modelData)
                    width: list.width - 8
                    height: 52
                    hoverEnabled: true
                    highlighted: ListView.isCurrentItem
                    Accessible.name: modelData.label + "  " + rangeLabel.text + "  " + status
                    onClicked: list.currentIndex = index
                    background: Rectangle {
                        radius: Theme.compactControlRadius
                        color: row.highlighted ? Theme.accentSurfaceQuiet
                            : row.hovered ? Theme.buttonHoverSurface : Theme.transparent
                        border.color: row.highlighted ? Theme.accentBorder : Theme.transparent
                    }
                    contentItem: RowLayout {
                        spacing: 10
                        EchoIcon {
                            source: "qrc:/EchoDesktop/icons/marker.svg"
                            color: row.highlighted ? Theme.accentSelectionText : Theme.textSecondary
                            size: 15
                        }
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 2
                            Text {
                                Layout.fillWidth: true
                                text: row.modelData.label
                                textFormat: Text.PlainText
                                elide: Text.ElideRight
                                color: Theme.textPrimary
                                font.weight: Font.DemiBold
                            }
                            Text {
                                Layout.fillWidth: true
                                text: row.status || row.modelData.originalName
                                textFormat: Text.PlainText
                                elide: Text.ElideRight
                                color: row.status ? Theme.warningText : Theme.textSecondary
                                font.pixelSize: Theme.fontMeta
                            }
                        }
                        Text {
                            id: rangeLabel
                            text: "%1  –  %2".arg(Timecode.format(row.modelData.startMillis)).arg(Timecode.format(row.modelData.endMillis))
                            color: Theme.textSecondary
                            font.pixelSize: Theme.fontMeta
                        }
                    }
                }
            }

            Text {
                anchors.centerIn: parent
                width: Math.min(parent.width - 44, implicitWidth)
                visible: passages.visibleRows.length === 0 && passages.editable
                text: passages.queue ? qsTr("Add bookmarks to this queue from All bookmarks.")
                    : passages.rows.length > 0 ? qsTr("No bookmarks match this search.")
                    : qsTr("Save a passage from a recording or a search result to find it here.")
                color: Theme.textSecondary
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 7
            enabled: passages.editable && !!passages.selected
            EchoButton {
                objectName: "playBookmarkedPassage"
                ghost: true
                text: qsTr("Play passage")
                onClicked: passages.prepare(false, true)
            }
            EchoButton {
                objectName: "revealPassageOriginal"
                ghost: true
                text: qsTr("Show recording")
                enabled: !!passages.selected?.sourceId
                onClicked: {
                    passages.close();
                    passages.revealRequested(passages.selected.sourceId);
                }
            }
            EchoButton {
                objectName: "locatePassageOriginal"
                ghost: true
                text: qsTr("Locate file…")
                enabled: !!passages.selected?.sourceId
                onClicked: {
                    originalPicker.bookmarkId = passages.selected.id;
                    originalPicker.open();
                }
            }
            Item { Layout.fillWidth: true }
            EchoButton {
                objectName: "movePassageUp"
                visible: !!passages.queue
                enabled: list.currentIndex > 0
                ghost: true
                text: qsTr("Move up")
                onClicked: passages.update("move", {queueId: passages.queueId, bookmarkId: passages.selected.id, earlier: true})
            }
            EchoButton {
                objectName: "movePassageDown"
                visible: !!passages.queue
                enabled: list.currentIndex < passages.rows.length - 1
                ghost: true
                text: qsTr("Move down")
                onClicked: passages.update("move", {queueId: passages.queueId, bookmarkId: passages.selected.id, earlier: false})
            }
            EchoButton {
                objectName: "removeOrDeletePassage"
                ghost: true
                text: passages.queue ? qsTr("Remove") : qsTr("Delete bookmark")
                onClicked: {
                    confirm.action = passages.queue ? "removeFromQueue" : "deleteBookmark";
                    confirm.fields = passages.queue
                        ? {queueId: passages.queueId, bookmarkId: passages.selected.id} : {bookmarkId: passages.selected.id};
                    confirm.open();
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            visible: !passages.queue && passages.queues.length > 0 && !!passages.selected
            spacing: 8
            EchoComboBox {
                id: appendChoice
                objectName: "addPassageQueueChoice"
                Layout.fillWidth: true
                Accessible.name: qsTr("Queue to add to")
                model: passages.queues.map(queue => queue.name)
            }
            EchoButton {
                objectName: "addPassageToQueue"
                text: qsTr("Add to queue")
                ghost: true
                enabled: passages.editable && appendChoice.currentIndex >= 0
                onClicked: passages.update("addToQueue", {
                    queueId: passages.queues[appendChoice.currentIndex].id, bookmarkId: passages.selected.id
                })
            }
        }

        Text {
            Layout.fillWidth: true
            visible: !!text
            text: passageLibrary.busy ? qsTr("Checking your library…") : passages.message
            color: Theme.textSecondary
            wrapMode: Text.WordWrap
            Accessible.name: text
        }
    }

    footer: EchoDialogFooter {
        EchoButton { text: qsTr("Close"); ghost: true; onClicked: passages.close() }
        EchoButton {
            objectName: "restartPassageQueue"
            text: qsTr("Start from beginning")
            visible: !!passages.resumeRow
            enabled: passages.editable
            ghost: true
            onClicked: passages.prepare(true, true)
        }
        EchoButton {
            objectName: "playPassageQueue"
            text: passages.resumeRow ? qsTr("Continue queue") : qsTr("Listen to queue")
            enabled: !!passages.queue && passages.rows.length > 0 && passages.editable
            onClicked: passages.prepare(true, false)
        }
    }
}
