//! Virtualized Library results with the evidence that matched the current query.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import EchoDesktop

ListView {
    id: results
    required property var assets
    required property var evidence
    required property var selectedAssetIds
    signal selectionRequested(var asset, int modifiers)
    signal openRequested(var asset)

    model: visible ? assets : []
    spacing: 7
    clip: true
    boundsBehavior: Flickable.StopAtBounds
    ScrollBar.vertical: ScrollBar {}

    function fileName(path: string): string {
        return path.split(/[/\\]/).pop();
    }

    function duration(millis: double): string {
        const seconds = Math.floor(millis / 1000);
        if (seconds >= 3600)
            return Math.floor(seconds / 3600) + ":" + String(Math.floor(seconds / 60) % 60).padStart(2, "0")
                + ":" + String(seconds % 60).padStart(2, "0");
        return Math.floor(seconds / 60) + ":" + String(seconds % 60).padStart(2, "0");
    }

    function evidenceLabel(hit: var): string {
        if (hit?.expanded)
            return qsTr("Expanded query");
        switch (hit?.evidence) {
        case "confirmed":
            return qsTr("Checked transcript")
        case "transcript":
            return qsTr("Transcript match");
        case "description":
            return qsTr("Description match");
        case "semantic":
            return qsTr("Related meaning");
        default:
            return qsTr("Name or metadata");
        }
    }

    delegate: ItemDelegate {
        id: row
        required property var modelData
        readonly property var hit: results.evidence[modelData.id]
        readonly property string filename: results.fileName(modelData.displayPath || modelData.path)
        readonly property string heading: modelData.soundCaption || modelData.sourceTitle || filename
        readonly property bool selected: results.selectedAssetIds.indexOf(modelData.id) >= 0
        readonly property double dateMillis: modelData.recordedAtMillis || modelData.importedAtMillis || 0
        width: results.width - 10
        height: Math.max(58, summary.implicitHeight + 21)
        horizontalPadding: 12
        verticalPadding: 10
        focusPolicy: Qt.StrongFocus
        Accessible.name: heading
        Accessible.description: results.evidenceLabel(hit)
        onClicked: results.selectionRequested(modelData, Qt.NoModifier)
        Keys.onReturnPressed: results.openRequested(modelData)
        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            onClicked: mouse => {
                row.forceActiveFocus(Qt.MouseFocusReason);
                results.selectionRequested(row.modelData, mouse.modifiers);
            }
            onDoubleClicked: results.openRequested(row.modelData)
        }
        background: Rectangle {
            radius: 9
            color: row.selected ? Theme.accentSurfaceQuiet : row.hovered ? Theme.surfaceSubtle : Theme.panelRaised
            border.color: row.selected || row.activeFocus ? Theme.accent : Theme.border
        }
        contentItem: ColumnLayout {
            id: summary
            spacing: 5
            RowLayout {
                Layout.fillWidth: true
                spacing: 12
                Text {
                    Layout.fillWidth: true
                    text: row.heading
                    textFormat: Text.PlainText
                    elide: Text.ElideRight
                    font.bold: true
                    font.pixelSize: Theme.fontBody
                    color: Theme.textPrimary
                }
                Text {
                    visible: row.dateMillis > 0
                    text: visible ? new Date(row.dateMillis).toLocaleDateString(Qt.locale(), Locale.ShortFormat) : ""
                    font.pixelSize: Theme.fontMeta
                    color: Theme.textMuted
                }
                Text {
                    visible: Number(row.modelData.durationMillis || 0) > 0
                    text: visible ? results.duration(row.modelData.durationMillis) : ""
                    font.pixelSize: Theme.fontMeta
                    color: Theme.textMuted
                }
            }
            Text {
                Layout.fillWidth: true
                visible: text.length > 0
                text: row.hit?.snippet || row.modelData.summary || ""
                textFormat: Text.PlainText
                wrapMode: Text.WordWrap
                maximumLineCount: 2
                elide: Text.ElideRight
                font.pixelSize: Theme.fontBody
                color: Theme.textSecondary
            }
            Text {
                Layout.fillWidth: true
                text: row.heading === row.filename || row.filename.length === 0 ? results.evidenceLabel(row.hit) : results.evidenceLabel(row.hit) + " · " + row.filename
                textFormat: Text.PlainText
                elide: Text.ElideRight
                font.pixelSize: Theme.fontMeta
                color: row.selected ? Theme.accent : Theme.textMuted
            }
        }
    }
}
