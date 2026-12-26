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
    signal recoverLegacyRequested(string assemblyId)

    function openLegacyProjects(): void {
        legacyBox.model = backend.listSoundAssemblies();
        legacyPicker.open();
    }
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
        link.checked = false;
        intakeDialog.open();
    }

    function loadEarlierCopies(): void {
        const copies = Array.from(waveLibrary.recentEditingCopies(editingCopies.length));
        editingCopies = editingCopies.concat(copies);
        moreCopies = copies.length === 32;
    }
    Dialog {
        id: intakeDialog
        parent: Overlay.overlay
        anchors.centerIn: parent
        width: 440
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
            fileDialog.sources = link.checked ? actions.chosenSources.map(sound => ({kind: sound.kind, id: sound.id, revision: sound.revision})) : [];
            fileDialog.editingCopy = actions.copyIndex >= 0 ? actions.editingCopies[actions.copyIndex].id : "";
            fileDialog.open();
        }
        ColumnLayout {
            anchors.fill: parent
            Text {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                color: Theme.textPrimary
                text: qsTr("Choose exported audio to preserve as a new library recording or reusable material.")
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
    Dialog {
        id: legacyPicker
        parent: Overlay.overlay
        anchors.centerIn: parent
        width: 430
        modal: true
        title: qsTr("Existing Echo projects")
        ColumnLayout {
            anchors.fill: parent
            spacing: 10
            Text {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                color: Theme.textPrimary
                text: legacyBox.count > 0 ? qsTr("Open a saved project as a private editing copy in Wave.")
                                         : qsTr("No saved Echo projects.")
            }
            EchoComboBox {
                id: legacyBox
                visible: count > 0
                Layout.fillWidth: true
                textRole: "name"
            }
            RowLayout {
                Layout.fillWidth: true
                EchoButton {
                    text: qsTr("Recover in Echo")
                    enabled: legacyBox.currentIndex >= 0
                    onClicked: {
                        const saved = legacyBox.model[legacyBox.currentIndex];
                        legacyPicker.close();
                        actions.recoverLegacyRequested(saved.assemblyId);
                    }
                }
                Item { Layout.fillWidth: true }
                EchoButton {
                    text: qsTr("Open in Wave")
                    enabled: legacyBox.currentIndex >= 0 && !waveLibrary.busy
                    onClicked: {
                        const saved = legacyBox.model[legacyBox.currentIndex];
                        waveLibrary.openAssembly(saved.assemblyId, Number(saved.revisionId));
                        legacyPicker.close();
                    }
                }
            }
        }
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
        nameFilters: [qsTr("Wave and Echo projects (*.wave *.echo)")]
        onAccepted: waveLibrary.openProject(selectedFile)
    }
}
