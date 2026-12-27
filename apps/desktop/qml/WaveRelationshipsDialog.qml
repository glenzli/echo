import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import EchoDesktop

EchoDialog {
    id: relationships
    objectName: "waveRelationships"
    property string soundId: ""
    property var rows: []
    property bool more: false
    property string errorText: ""
    signal soundRequested(var relation)

    function present(id: string): void {
        soundId = id;
        refresh();
        open();
    }

    function refresh(): void {
        errorText = "";
        rows = [];
        appendPage();
    }

    function appendPage(): void {
        const page = Array.from(waveCollection.relatedSounds(soundId, rows.length));
        more = page.length === 32;
        rows = rows.concat(page);
    }

    preferredWidth: 540
    title: qsTr("Related sounds")
    titleIcon: "qrc:/EchoDesktop/icons/memory-info.svg"
    footer: EchoDialogFooter {
        EchoButton { text: qsTr("Done"); ghost: true; onClicked: relationships.close() }
    }

    contentItem: ColumnLayout {
        spacing: 8
        Label {
            Layout.fillWidth: true
            visible: relationships.rows.length === 0
            text: qsTr("No related sounds yet.")
            color: Theme.textSecondary
            wrapMode: Text.WordWrap
        }
        ListView {
            Layout.fillWidth: true
            Layout.preferredHeight: Math.min(relationships.rows.length * 68, 300)
            visible: relationships.rows.length > 0
            clip: true
            model: relationships.rows
            ScrollBar.vertical: ScrollBar {}

            delegate: RowLayout {
                id: row
                required property var modelData
                width: ListView.view.width - 12
                height: 68
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 4
                    Label {
                        Layout.fillWidth: true
                        text: row.modelData.label || qsTr("Unavailable sound")
                        elide: Text.ElideMiddle
                        color: Theme.textPrimary
                        font.weight: Font.DemiBold
                    }
                    Label {
                        Layout.fillWidth: true
                        text: {
                            if (!row.modelData.is_source)
                                return qsTr("Wave return · User linked");
                            const revision = Number(row.modelData.source.revision);
                            return revision > 0 ? qsTr("Source revision %1 · User linked").arg(revision)
                                                : qsTr("Original source · User linked");
                        }
                        elide: Text.ElideRight
                        color: Theme.textSecondary
                    }
                }
                EchoButton {
                    text: qsTr("Show sound")
                    ghost: true
                    enabled: row.modelData.in_memory || row.modelData.in_materials
                    onClicked: {
                        relationships.close();
                        relationships.soundRequested(row.modelData);
                    }
                }
                EchoButton {
                    text: qsTr("Unlink")
                    ghost: true
                    onClicked: {
                        confirmation.relation = row.modelData;
                        confirmation.open();
                    }
                }
            }
        }
        EchoButton {
            visible: relationships.more
            text: qsTr("Load more")
            ghost: true
            onClicked: relationships.appendPage()
        }
        Label {
            visible: relationships.errorText.length > 0
            Layout.fillWidth: true
            text: relationships.errorText
            color: Theme.textSecondary
            wrapMode: Text.WordWrap
        }
    }

    EchoDialog {
        id: confirmation
        property var relation: null
        preferredWidth: 390
        title: qsTr("Unlink sounds")
        footer: EchoDialogFooter {
            EchoButton { text: qsTr("Cancel"); ghost: true; onClicked: confirmation.reject() }
            EchoButton { text: qsTr("Unlink"); onClicked: confirmation.accept() }
        }
        Label {
            text: qsTr("Remove this relationship and keep both sounds?")
            color: Theme.textPrimary
        }
        onAccepted: {
            if (waveCollection.removeRelation(relation))
                relationships.refresh();
            else
                relationships.errorText = qsTr("The relationship could not be removed.");
        }
    }
}
