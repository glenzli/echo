//! Confirms one query-only request to the managed cloud search route.
import QtQuick
import QtQuick.Layouts
import EchoDesktop

EchoDialog {
    id: dialog
    title: qsTr("Expand search with cloud AI")
    titleIcon: "qrc:/EchoDesktop/icons/sparkles.svg"
    preferredWidth: 480
    property string query: ""
    signal expansionRequested(string query)

    contentItem: ColumnLayout {
        spacing: 12
        Text {
            Layout.fillWidth: true
            text: qsTr("Send the search text below to Sol 6.2 for alternative keywords. Echo searches your recordings and transcripts on this device.")
            wrapMode: Text.WordWrap
            color: Theme.textSecondary
            font.pixelSize: Theme.fontBody
        }
        Rectangle {
            Layout.fillWidth: true
            implicitHeight: queryText.implicitHeight + 20
            radius: 8
            color: Theme.surfaceSubtle
            border.color: Theme.border
            Text {
                id: queryText
                anchors.fill: parent
                anchors.margins: 10
                color: Theme.textPrimary
                textFormat: Text.PlainText
                text: dialog.query
                wrapMode: Text.Wrap
                font.pixelSize: Theme.fontBody
                maximumLineCount: 5
                elide: Text.ElideRight
            }
        }
    }
    footer: EchoDialogFooter {
        EchoButton { text: qsTr("Cancel"); ghost: true; onClicked: dialog.close() }
        EchoButton {
            text: qsTr("Expand query")
            onClicked: {
                dialog.expansionRequested(dialog.query);
                dialog.close();
            }
        }
    }
}
