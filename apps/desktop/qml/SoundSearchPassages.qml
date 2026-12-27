//! Selected transcript matches and audition on the immutable original timeline.
import QtQuick
import QtQuick.Layouts
import EchoDesktop

ColumnLayout {
    id: excerpts
    required property var passages
    required property var transport
    required property var formatPosition
    property var savePassage: null
    property string auditionPath: ""
    property double auditionStart: 0
    property double auditionSession: 0
    spacing: 7

    function ownsAudition(passage: var): bool {
        return transport.active && transport.sessionId === auditionSession
            && passage.originalPath === auditionPath && passage.startMillis === auditionStart;
    }

    function playOriginal(passage: var): void {
        if (!passage.originalPath)
            return;
        if (ownsAudition(passage)) {
            transport.togglePause();
            return;
        }
        const previous = transport.sessionId;
        transport.play(passage.originalPath);
        if (transport.active && transport.sessionId !== previous) {
            auditionPath = passage.originalPath;
            auditionStart = passage.startMillis;
            auditionSession = transport.sessionId;
            transport.seek(passage.startMillis);
        }
    }

    Repeater {
        model: excerpts.passages
        delegate: Rectangle {
            required property var modelData
            Layout.fillWidth: true
            radius: 8
            color: Theme.surfaceSubtle
            border.color: Theme.border
            implicitHeight: passageContent.implicitHeight + 18

            ColumnLayout {
                id: passageContent
                anchors.fill: parent
                anchors.margins: 9
                spacing: 7
                Text {
                    Layout.fillWidth: true
                    text: modelData.text
                    textFormat: Text.PlainText
                    wrapMode: Text.WordWrap
                    maximumLineCount: 4
                    elide: Text.ElideRight
                    color: Theme.textPrimary
                    font.pixelSize: Theme.fontBody
                }
                Flow {
                    Layout.fillWidth: true
                    spacing: 5
                    EchoButton {
                        objectName: "auditionSearchPassage"
                        ghost: true
                        implicitHeight: Theme.compactControlHeight
                        text: excerpts.ownsAudition(modelData)
                            ? (excerpts.transport.playing ? qsTr("Pause excerpt") : qsTr("Resume excerpt"))
                            : qsTr("Play original at %1").arg(excerpts.formatPosition(modelData.startMillis))
                        enabled: modelData.originalPath.length > 0
                        onClicked: excerpts.playOriginal(modelData)
                    }
                    EchoButton {
                        objectName: "bookmarkSearchPassage"
                        visible: !!excerpts.savePassage && modelData.originalPath.length > 0
                        ghost: true
                        implicitHeight: Theme.compactControlHeight
                        text: qsTr("Bookmark passage")
                        onClicked: excerpts.savePassage(modelData)
                    }
                }
            }
        }
    }
}
