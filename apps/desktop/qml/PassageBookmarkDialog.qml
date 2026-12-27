//! Confirms a named interval on the original recording.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import EchoDesktop
import "Timecode.js" as Timecode

EchoDialog {
    id: bookmark
    objectName: "passageBookmarkDialog"
    title: qsTr("Save passage bookmark")
    titleIcon: "qrc:/EchoDesktop/icons/marker.svg"
    property string assetId: ""
    property string sourceName: ""
    property string expectedHash: ""
    property real durationMillis: 0
    property var queues: []
    property string errorMessage: ""
    readonly property var startMillis: Timecode.parse(startField.text)
    readonly property var endMillis: Timecode.parse(endField.text)
    readonly property bool rangeValid: startMillis !== null && endMillis !== null
        && endMillis > startMillis && endMillis <= durationMillis

    function present(id: string, at: real, label: string): void {
        if (!id || passageLibrary.busy)
            return;
        assetId = id;
        nameField.text = label.trim().slice(0, 120);
        startField.text = Timecode.format(at);
        endField.text = "";
        sourceName = "";
        expectedHash = "";
        durationMillis = 0;
        queues = [];
        queueChoice.currentIndex = 0;
        errorMessage = "";
        open();
        passageLibrary.request("source", {assetId: id});
    }

    Connections {
        target: passageLibrary
        function onFinished(action, result): void {
            if (!bookmark.visible || (action !== "source" && action !== "saveBookmark"))
                return;
            if (result.error) {
                if (result.error === "original_removed")
                    bookmark.errorMessage = qsTr("The original recording is no longer in this library.");
                else if (result.error === "invalid_range")
                    bookmark.errorMessage = qsTr("Choose a range within the original recording.");
                else
                    bookmark.errorMessage = qsTr("Echo could not save this bookmark. Reopen the form and try again.");
                return;
            }
            if (action === "source") {
                bookmark.sourceName = result.name;
                bookmark.expectedHash = result.expectedHash;
                bookmark.durationMillis = result.durationMillis;
                bookmark.queues = result.queues;
                const start = Math.min(bookmark.startMillis ?? 0, bookmark.durationMillis - 1);
                startField.text = Timecode.format(start);
                endField.text = Timecode.format(Math.min(start + 10000, bookmark.durationMillis));
                nameField.forceActiveFocus();
                nameField.selectAll();
            } else {
                bookmark.accept();
            }
        }
    }

    footer: EchoDialogFooter {
        EchoButton { text: qsTr("Cancel"); ghost: true; onClicked: bookmark.reject() }
        EchoButton {
            objectName: "confirmPassageBookmark"
            text: qsTr("Save bookmark")
            enabled: !passageLibrary.busy && !!bookmark.expectedHash && bookmark.rangeValid && !!nameField.text.trim()
            onClicked: {
                bookmark.errorMessage = "";
                const queue = queueChoice.currentIndex > 0 ? bookmark.queues[queueChoice.currentIndex - 1].id : null;
                passageLibrary.request("saveBookmark", {
                    assetId: bookmark.assetId, expectedHash: bookmark.expectedHash, label: nameField.text,
                    startMillis: bookmark.startMillis, endMillis: bookmark.endMillis, queueId: queue
                });
            }
        }
    }

    contentItem: ColumnLayout {
        spacing: 12
        Text {
            Layout.fillWidth: true
            visible: !!bookmark.sourceName
            text: qsTr("Original · %1").arg(bookmark.sourceName)
            textFormat: Text.PlainText
            color: Theme.textPrimary
            font.weight: Font.DemiBold
            elide: Text.ElideMiddle
        }
        Text {
            Layout.fillWidth: true
            text: qsTr("Review the suggested start and end on the original timeline before saving.")
            wrapMode: Text.WordWrap
            color: Theme.textSecondary
        }
        Label { text: qsTr("Bookmark name"); color: Theme.textPrimary }
        EchoTextField {
            id: nameField
            objectName: "passageBookmarkName"
            Layout.fillWidth: true
            maximumLength: 160
            Accessible.name: qsTr("Bookmark name")
        }
        GridLayout {
            Layout.fillWidth: true
            columns: 2
            columnSpacing: 12
            Label { text: qsTr("Start"); color: Theme.textPrimary }
            Label { text: qsTr("End"); color: Theme.textPrimary }
            EchoTextField {
                id: startField
                objectName: "passageBookmarkStart"
                Layout.fillWidth: true
                Accessible.name: qsTr("Start")
            }
            EchoTextField {
                id: endField
                objectName: "passageBookmarkEnd"
                Layout.fillWidth: true
                Accessible.name: qsTr("End")
            }
        }
        Text {
            Layout.fillWidth: true
            visible: bookmark.durationMillis > 0
            text: qsTr("Original duration · %1").arg(Timecode.format(bookmark.durationMillis))
            color: bookmark.rangeValid ? Theme.textSecondary : Theme.warningText
            font.pixelSize: Theme.fontMeta
        }
        RowLayout {
            Layout.fillWidth: true
            visible: bookmark.queues.length > 0
            Label { text: qsTr("Listening queue"); color: Theme.textPrimary }
            EchoComboBox {
                id: queueChoice
                objectName: "passageBookmarkQueueChoice"
                Layout.fillWidth: true
                Accessible.name: qsTr("Listening queue")
                model: [qsTr("Save to bookmarks only")].concat(bookmark.queues.map(queue => queue.name))
            }
        }
        Text {
            Layout.fillWidth: true
            visible: !!bookmark.errorMessage
            text: bookmark.errorMessage
            color: Theme.warningText
            wrapMode: Text.WordWrap
        }
    }
}
