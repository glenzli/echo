//! The listening editions of the sound selected in the Library or Materials.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import EchoDesktop

EchoDialog {
    id: versions
    objectName: "listeningVersions"
    preferredWidth: 570
    title: qsTr("Listening versions")
    titleIcon: "qrc:/EchoDesktop/icons/history.svg"
    property string projectId: ""
    property string soundTitle: ""
    property var project: null
    property var editions: []
    property bool more: false

    function present(asset: var): void {
        if (!asset || !asset.waveProjectId)
            return;
        projectId = asset.waveProjectId;
        soundTitle = SoundSemantics.sourceTitle(asset);
        reload();
        open();
    }
    function reload(): void {
        project = Array.from(waveListening.projects()).find(row => row.id === projectId) || null;
        editions = [];
        loadMore();
    }
    function loadMore(): void {
        const page = project ? Array.from(waveListening.history(projectId, editions.length)) : [];
        editions = editions.concat(page);
        more = page.length === 32;
    }

    Connections {
        target: waveListening
        function onStateChanged(): void { if (versions.opened) versions.reload(); }
    }

    footer: EchoDialogFooter {
        EchoButton {
            visible: !!versions.project && versions.project.retain_project
            enabled: !waveLibrary.busy
            text: qsTr("Open in Wave")
            ghost: true
            onClicked: waveLibrary.openProjectPath(versions.project.selected?.project_path || versions.project.path)
        }
        EchoButton {
            visible: !!versions.project && versions.project.selected && versions.project.selected.retain_project
            enabled: !waveListening.busy && !versions.project?.waiting
            text: qsTr("Finish as audio")
            ghost: true
            onClicked: waveListening.update(versions.projectId, true)
        }
        EchoButton {
            visible: !!versions.project && versions.project.retain_project
            enabled: !waveListening.busy
            text: versions.project && versions.project.error ? qsTr("Retry render") : qsTr("Update listening version")
            onClicked: waveListening.update(versions.projectId)
        }
    }

    contentItem: ColumnLayout {
        spacing: 12
        Text {
            Layout.fillWidth: true
            text: versions.soundTitle
            font.pixelSize: 15
            font.weight: Font.DemiBold
            color: Theme.textPrimary
            elide: Text.ElideMiddle
        }
        Text {
            Layout.fillWidth: true
            visible: !!text
            color: versions.project && versions.project.error ? Theme.warningText : Theme.textSecondary
            wrapMode: Text.WordWrap
            font.pixelSize: 12
            text: {
                const project = versions.project;
                if (!project) return qsTr("The listening versions are unavailable.");
                if (project.waiting) return project.selected ? qsTr("Preparing a new version. The previous version is available.") : qsTr("Waiting for listening audio");
                if (project.error) return qsTr("Render failed: %1").arg(project.error);
                return "";
            }
        }
        ListView {
            Layout.fillWidth: true
            Layout.preferredHeight: Math.min(262, versions.editions.length * 49)
            visible: versions.editions.length > 0
            clip: true
            spacing: 5
            model: versions.editions
            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
            delegate: Rectangle {
                id: edition
                required property var modelData
                width: ListView.view.width - 8
                height: 44
                radius: Theme.controlRadius
                readonly property bool isDefault: !!versions.project?.selected && versions.project.selected.id === modelData.id
                color: isDefault ? Theme.accentSurfaceQuiet : Theme.panel
                border.color: isDefault ? Theme.accentBorder : Theme.border
                RowLayout {
                    anchors { fill: parent; leftMargin: 10; rightMargin: 7 }
                    Text {
                        Layout.fillWidth: true
                        text: new Date(edition.modelData.created_at_millis).toLocaleString(Qt.locale(), Locale.ShortFormat)
                        color: Theme.textPrimary
                        font.pixelSize: 12
                        elide: Text.ElideRight
                    }
                    Text {
                        visible: edition.isDefault
                        Layout.rightMargin: 4
                        text: qsTr("Default version")
                        color: Theme.accentSelectionText
                        font.pixelSize: 12
                    }
                    EchoButton {
                        visible: !edition.isDefault
                        implicitHeight: 28
                        text: qsTr("Set as default")
                        ghost: true
                        onClicked: waveListening.select(versions.projectId, edition.modelData.id)
                    }
                }
            }
        }
        EchoButton {
            visible: versions.more
            text: qsTr("Earlier listening versions")
            ghost: true
            onClicked: versions.loadMore()
        }
    }
}
