//! Single file admission path for recordings and portable projects.
import QtQuick
import QtQuick.Dialogs
import QtQuick.Controls
import QtQuick.Layouts
import EchoDesktop

Item {
    id: intake
    visible: false
    property var files: []
    property var selectedSources: []
    property var editingCopies: []
    property bool moreCopies: false
    property int copyIndex: -1
    property int destination: 0
    property string category: ""
    property var request: null
    property var projectQueue: []
    property var unfinished: []
    readonly property bool available: !waveCollection.busy && !waveListening.busy
        && !audioStreamImport.busy && !audioStreamImport.choosing && !projectQueue.length
        && !review.opened && !picker.visible && !trackPicker.opened
    signal message(string text)

    function choose(selected: var, memory: bool, materialCategory = ""): void {
        if (!available)
            return;
        selectedSources = selected.map(sound => ({
            label: SoundSemantics.sourceTitle(sound),
            kind: sound.assemblyId ? "assembly" : "recording",
            id: sound.id,
            revision: sound.assemblyId ? Number(sound.assemblyRevisionId) : Number(sound.adjustmentRevision || 0)
        }));
        destination = memory ? 0 : 1;
        category = materialCategory;
        picker.open();
    }

    function reviewFiles(picked: var): void {
        files = Array.from(picked);
        if (!files.length)
            return;
        editingCopies = [];
        copyIndex = -1;
        linkSelection.checked = false;
        showLinks.checked = false;
        review.open();
    }

    function loadCopies(): void {
        const rows = Array.from(waveLibrary.recentEditingCopies(editingCopies.length));
        editingCopies = editingCopies.concat(rows);
        moreCopies = rows.length === 32;
    }

    function submit(): void {
        const sounds = [], projects = [];
        for (const file of files)
            (backend.isWaveProject(file) ? projects : sounds).push(file);
        request = {
            memory: destination === 0,
            category: destination === 1 ? category : "",
            sources: showLinks.checked && linkSelection.checked
                ? selectedSources.map(sound => ({kind: sound.kind, id: sound.id, revision: sound.revision})) : [],
            copy: showLinks.checked && copyIndex >= 0 ? editingCopies[copyIndex].id : ""
        };
        review.close();
        projectQueue = projects;
        if (sounds.length)
            trackPicker.present(sounds);
        startNextProject();
    }

    function startNextProject(): void {
        if (!request || waveListening.busy || !projectQueue.length)
            return;
        const file = projectQueue[0];
        projectQueue = projectQueue.slice(1);
        waveListening.render(file, request.memory, true, request.sources, request.copy);
    }

    function refreshUnfinished(): void {
        unfinished = Array.from(waveListening.projects()).filter(item => !item.sound && (item.waiting || item.error));
    }

    function showUnfinished(): void {
        refreshUnfinished();
        if (unfinished.length)
            importStatus.open();
    }

    Component.onCompleted: refreshUnfinished()
    Connections {
        target: waveListening
        function onStateChanged(): void {
            intake.refreshUnfinished();
            if (!waveListening.busy && intake.projectQueue.length)
                Qt.callLater(intake.startNextProject);
        }
    }

    FileDialog {
        id: picker
        title: qsTr("Import sounds")
        fileMode: FileDialog.OpenFiles
        nameFilters: [backend.libraryFileFilter(), qsTr("All files (*)")]
        onAccepted: intake.reviewFiles(selectedFiles)
    }

    EchoDialog {
        id: review
        objectName: "libraryImportReview"
        title: qsTr("Import sounds")
        titleIcon: "qrc:/EchoDesktop/icons/plus.svg"
        preferredWidth: 540
        footer: EchoDialogFooter {
            EchoButton { text: qsTr("Cancel"); ghost: true; onClicked: review.reject() }
            EchoButton { text: qsTr("Import"); enabled: intake.files.length > 0; onClicked: intake.submit() }
        }
        contentItem: ColumnLayout {
            spacing: 13
            Text {
                Layout.fillWidth: true
                text: qsTr("%1 selected").arg(intake.files.length)
                color: Theme.textPrimary
                font.pixelSize: 13
                font.weight: Font.DemiBold
            }
            Rectangle {
                Layout.fillWidth: true
                Layout.preferredHeight: Math.min(intake.files.length, 4) * 31 + 10
                color: Theme.panel
                radius: Theme.controlRadius
                border.color: Theme.border
                ListView {
                    anchors { fill: parent; margins: 5 }
                    clip: true
                    model: intake.files
                    delegate: Item {
                        required property var modelData
                        width: ListView.view.width
                        height: 31
                        Text {
                            anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter; leftMargin: 8; rightMargin: 8 }
                            text: decodeURIComponent(String(parent.modelData).split("/").pop())
                            color: Theme.textPrimary
                            font.pixelSize: 12
                            elide: Text.ElideMiddle
                        }
                    }
                    ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
                }
            }
            EchoSettingsRow {
                Layout.fillWidth: true
                title: qsTr("Add to")
                EchoComboBox {
                    Layout.preferredWidth: 178
                    Accessible.name: qsTr("Add to")
                    model: [qsTr("Memory library"), qsTr("Materials")]
                    selectionIndex: intake.destination
                    onActivated: index => intake.destination = index
                }
            }
            EchoCheckBox {
                id: showLinks
                text: qsTr("Link to an existing sound")
                onToggled: if (checked && !intake.editingCopies.length) intake.loadCopies()
            }
            ColumnLayout {
                visible: showLinks.checked
                Layout.fillWidth: true
                EchoCheckBox {
                    id: linkSelection
                    Layout.fillWidth: true
                    visible: intake.selectedSources.length > 0 && intake.selectedSources.length <= 256
                    text: intake.selectedSources.length === 1
                        ? qsTr("Link to %1").arg(intake.selectedSources[0].label)
                        : qsTr("Link to %1 selected sounds").arg(intake.selectedSources.length)
                    onToggled: if (checked) intake.copyIndex = -1
                }
                EchoComboBox {
                    Layout.fillWidth: true
                    visible: intake.editingCopies.length > 0
                    selectionIndex: intake.copyIndex + 1
                    Accessible.name: qsTr("Previous editing copy")
                    model: [qsTr("Choose an earlier editing copy…")].concat(intake.editingCopies.map(copy =>
                        qsTr("%1 · %2").arg(copy.label).arg(new Date(copy.created_at_millis).toLocaleString(Qt.locale(), Locale.ShortFormat))))
                    onActivated: index => {
                        intake.copyIndex = index - 1;
                        if (intake.copyIndex >= 0)
                            linkSelection.checked = false;
                    }
                }
                EchoButton {
                    visible: intake.moreCopies
                    ghost: true
                    text: qsTr("Earlier copies")
                    onClicked: intake.loadCopies()
                }
                Text {
                    Layout.fillWidth: true
                    visible: !linkSelection.visible && !intake.editingCopies.length
                    text: qsTr("Select a sound in the library to link it on import.")
                    color: Theme.textSecondary
                    wrapMode: Text.WordWrap
                }
            }
        }
    }

    AudioStreamImportDialog {
        id: trackPicker
        onFilesReady: ready => {
            if (!intake.request || !ready.length)
                return;
            if (intake.request.category && !intake.request.sources.length && !intake.request.copy) {
                const errors = ready.map(file => backend.importMaterial(file, "", true, intake.request.category)).filter(Boolean);
                intake.message(errors.length ? errors.join("\n") : qsTr("Import queued. Sounds appear here when ready."));
            } else {
                waveCollection.collect(ready, intake.request.memory, intake.request.sources, intake.request.copy);
            }
        }
    }

    EchoDialog {
        id: importStatus
        title: qsTr("Import status")
        preferredWidth: 550
        footer: EchoDialogFooter {
            EchoButton { text: qsTr("Done"); ghost: true; onClicked: importStatus.close() }
        }
        contentItem: ColumnLayout {
            spacing: 8
            Text {
                Layout.fillWidth: true
                visible: intake.unfinished.length === 0
                text: qsTr("Your imports are up to date.")
                color: Theme.textSecondary
                wrapMode: Text.WordWrap
            }
            ListView {
                Layout.fillWidth: true
                Layout.preferredHeight: Math.min(270, intake.unfinished.length * 64)
                visible: intake.unfinished.length > 0
                clip: true
                model: intake.unfinished
                delegate: RowLayout {
                    id: item
                    required property var modelData
                    width: ListView.view.width - 8
                    height: 64
                    ColumnLayout {
                        Layout.fillWidth: true
                        Text { Layout.fillWidth: true; text: item.modelData.label; elide: Text.ElideRight; color: Theme.textPrimary; font.weight: Font.Medium }
                        Text { Layout.fillWidth: true; text: item.modelData.error || qsTr("Waiting for listening audio"); elide: Text.ElideRight; color: Theme.textSecondary; font.pixelSize: 11 }
                    }
                    EchoButton { text: qsTr("Retry"); ghost: true; enabled: !waveListening.busy && !intake.projectQueue.length; onClicked: waveListening.update(item.modelData.id) }
                }
            }
        }
    }
}
