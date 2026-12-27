//! Local recording identity and a source-bound audition shared by both modes.
import QtQuick
import QtQuick.Layouts
import EchoDesktop

ColumnLayout {
    id: evidence

    required property string recordingTitle
    required property var passage
    required property var transport
    signal recordingRequested
    signal bookmarkRequested(var passage)

    spacing: 5

    function formatPosition(millis: double): string {
        const seconds = Math.floor(millis / 1000);
        const minutes = Math.floor(seconds / 60);
        const clock = (minutes % 60) + ":" + String(seconds % 60).padStart(2, "0");
        return minutes < 60 ? clock : Math.floor(minutes / 60) + ":" + clock.padStart(5, "0");
    }

    EchoButton {
        Layout.fillWidth: true
        text: evidence.recordingTitle
        ghost: true
        implicitHeight: Theme.compactControlHeight
        onClicked: evidence.recordingRequested()
    }

    Text {
        Layout.fillWidth: true
        text: evidence.passage.query ? qsTr("Search · %1").arg(evidence.passage.query) : ""
        visible: text.length > 0
        elide: Text.ElideRight
        textFormat: Text.PlainText
        color: Theme.textSecondary
        font.pixelSize: Theme.fontMeta
    }

    SoundSearchPassages {
        Layout.fillWidth: true
        visible: Boolean(evidence.passage.originalPath)
        passages: visible ? [evidence.passage] : []
        transport: evidence.transport
        formatPosition: millis => evidence.formatPosition(millis)
        savePassage: passage => evidence.bookmarkRequested(passage)
    }

    Text {
        Layout.fillWidth: true
        visible: !evidence.passage.originalPath && text.length > 0
        text: evidence.passage.text
        textFormat: Text.PlainText
        wrapMode: Text.WordWrap
        color: Theme.textPrimary
        font.pixelSize: Theme.fontBody
    }
}
