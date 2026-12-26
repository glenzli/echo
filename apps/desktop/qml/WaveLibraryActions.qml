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
        link.checked = false;
        intakeDialog.open();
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
                contentItem: Text {
                    text: link.text
                    color: Theme.textPrimary
                    wrapMode: Text.Wrap
                    leftPadding: link.indicator.width + link.spacing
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
        title: qsTr("Select exported audio")
        fileMode: FileDialog.OpenFiles
        nameFilters: [backend.audioFileFilter, qsTr("All files (*)")]
        onAccepted: waveCollection.collect(selectedFiles, collectAsMemory, sources)
    }
    FileDialog {
        id: projectDialog
        title: qsTr("Open Wave project")
        fileMode: FileDialog.OpenFile
        nameFilters: [qsTr("Wave and Echo projects (*.wave *.echo)")]
        onAccepted: waveLibrary.openProject(selectedFile)
    }
}
