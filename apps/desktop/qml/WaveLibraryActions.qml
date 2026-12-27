//! Echo's file-only Wave actions. Shell owns the selected sound identity.
import QtQuick
import QtQuick.Dialogs
import QtQuick.Controls
import QtQuick.Layouts
import EchoDesktop

Item {
    id: actions
    visible: false
    property var chosenSources: []
    property var editingCopies: []
    property int copyIndex: -1
    property bool moreCopies: false
    function openProject(): void { projectDialog.open(); }
    function collect(selected: var): void {
        if (waveCollection.busy)
            return;
        chosenSources = selected.map(sound => ({
            label: SoundSemantics.sourceTitle(sound),
            kind: sound.assemblyId ? "assembly" : "recording",
            id: sound.id,
            revision: sound.assemblyId ? Number(sound.assemblyRevisionId) : Number(sound.adjustmentRevision || 0)
        }));
        editingCopies = [];
        copyIndex = -1;
        loadEarlierCopies();
        link.checked = chosenSources.length === 1;
        intakeDialog.open();
    }

    function loadEarlierCopies(): void {
        const copies = Array.from(waveLibrary.recentEditingCopies(editingCopies.length));
        editingCopies = editingCopies.concat(copies);
        moreCopies = copies.length === 32;
    }
    function selectedSources(): var {
        return link.checked ? chosenSources.map(sound => ({kind: sound.kind, id: sound.id, revision: sound.revision})) : [];
    }
    function chooseSavedProject(retain: bool): void {
        savedProjectDialog.collectAsMemory = memory.checked;
        savedProjectDialog.sources = selectedSources();
        savedProjectDialog.editingCopy = copyIndex >= 0 ? editingCopies[copyIndex].id : "";
        savedProjectDialog.retainProject = retain;
        intakeDialog.close();
        savedProjectDialog.open();
    }
    Dialog {
        id: intakeDialog
        parent: Overlay.overlay
        anchors.centerIn: parent
        width: 520
        modal: true
        title: qsTr("Collect audio from Wave")
        footer: DialogButtonBox {
            EchoButton {
                text: qsTr("Cancel")
                ghost: true
                DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
            }
            EchoButton {
                text: qsTr("Choose files…")
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
        onAccepted: {
            fileDialog.collectAsMemory = memory.checked;
            fileDialog.sources = actions.selectedSources();
            fileDialog.editingCopy = actions.copyIndex >= 0 ? actions.editingCopies[actions.copyIndex].id : "";
            fileDialog.open();
        }
        ColumnLayout {
            anchors.fill: parent
            Text {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                color: Theme.textPrimary
                text: qsTr("Collect exported audio or choose a saved Wave project to render in the background.")
            }
            RadioButton { id: memory; text: qsTr("Memory library"); checked: true }
            RadioButton { text: qsTr("Materials") }
            CheckBox {
                id: link
                objectName: "waveReturnLinkSelected"
                Layout.fillWidth: true
                visible: actions.chosenSources.length > 0 && actions.chosenSources.length <= 256
                text: actions.chosenSources.length === 1
                    ? qsTr("Link to the selected version of %1").arg(actions.chosenSources[0].label)
                    : qsTr("Link to %1 selected sound versions").arg(actions.chosenSources.length)
                onToggled: if (checked) actions.copyIndex = -1
                contentItem: Text {
                    text: link.text
                    color: Theme.textPrimary
                    wrapMode: Text.Wrap
                    leftPadding: link.indicator.width + link.spacing
                }
            }
            EchoComboBox {
                id: copyPicker
                objectName: "waveEditingCopyPicker"
                Layout.fillWidth: true
                visible: actions.editingCopies.length > 0
                selectionIndex: actions.copyIndex + 1
                model: [qsTr("Link a previous Wave editing copy…")].concat(actions.editingCopies.map(copy => {
                    const date = new Date(copy.created_at_millis).toLocaleString(Qt.locale(), Locale.ShortFormat);
                    return qsTr("%1 · %2 sounds · %3").arg(copy.label).arg(copy.source_count).arg(date);
                }))
                Accessible.name: qsTr("Previous Wave editing copy")
                onActivated: index => {
                    actions.copyIndex = index - 1;
                    if (actions.copyIndex >= 0)
                        link.checked = false;
                }
            }
            RowLayout {
                Layout.fillWidth: true
                EchoButton {
                    text: qsTr("Finish as audio")
                    enabled: !waveListening.busy
                    onClicked: actions.chooseSavedProject(false)
                }
                EchoButton {
                    text: qsTr("Keep Wave project")
                    enabled: !waveListening.busy
                    onClicked: actions.chooseSavedProject(true)
                }
            }
            RowLayout {
                Layout.fillWidth: true
                visible: actions.copyIndex >= 0 || actions.moreCopies
                EchoButton {
                    visible: actions.copyIndex >= 0
                    enabled: !waveLibrary.busy
                    ghost: true
                    text: qsTr("Reopen this copy in Wave")
                    onClicked: {
                        waveLibrary.reopenEditingCopy(actions.editingCopies[actions.copyIndex].id);
                        intakeDialog.close();
                    }
                }
                Item { Layout.fillWidth: true }
                EchoButton {
                    visible: actions.moreCopies
                    ghost: true
                    text: qsTr("Earlier copies")
                    onClicked: actions.loadEarlierCopies()
                }
            }
        }
    }
    FileDialog {
        id: savedProjectDialog
        property bool collectAsMemory: true
        property var sources: []
        property string editingCopy: ""
        property bool retainProject: true
        title: qsTr("Choose a saved Wave project")
        fileMode: FileDialog.OpenFile
        nameFilters: [qsTr("Wave projects (*.wave)")]
        onAccepted: waveListening.render(selectedFile, collectAsMemory, retainProject, sources, editingCopy)
    }
    FileDialog {
        id: fileDialog
        property bool collectAsMemory: true
        property var sources: []
        property string editingCopy: ""
        title: qsTr("Select exported audio")
        fileMode: FileDialog.OpenFiles
        nameFilters: [backend.audioFileFilter, qsTr("All files (*)")]
        onAccepted: waveCollection.collect(selectedFiles, collectAsMemory, sources, editingCopy)
    }
    FileDialog {
        id: projectDialog
        title: qsTr("Open Wave project")
        fileMode: FileDialog.OpenFile
        nameFilters: [qsTr("Wave projects (*.wave)")]
        onAccepted: waveLibrary.openProject(selectedFile)
    }
}
