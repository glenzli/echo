//! Registered Wave projects and the immutable audio editions used for listening.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import EchoDesktop

Dialog {
    id: view
    parent: Overlay.overlay
    anchors.centerIn: parent
    width: 560
    modal: true
    title: qsTr("Wave listening versions")
    standardButtons: Dialog.Close

    property var projects: []
    property var editions: []
    property string currentId: ""
    readonly property var project: projects.find(value => value.id === currentId) || null
    property bool moreEditions: false

    function present(id: string): void {
        currentId = id;
        refresh();
        open();
    }
    function refresh(): void {
        projects = Array.from(waveListening.projects());
        if (!project)
            currentId = projects.length ? projects[0].id : "";
        loadEditions(true);
    }
    function loadEditions(reset: bool): void {
        const rows = currentId ? Array.from(waveListening.history(currentId, reset ? 0 : editions.length)) : [];
        editions = reset ? rows : editions.concat(rows);
        moreEditions = rows.length === 32;
    }

    Connections {
        target: waveListening
        function onStateChanged(): void { if (view.visible) view.refresh(); }
    }

    ColumnLayout {
        anchors.fill: parent
        Text {
            visible: !view.projects.length
            text: qsTr("Collect a saved Wave project to prepare and retain its listening versions.")
            color: Theme.textSecondary
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }
        EchoComboBox {
            Layout.fillWidth: true
            visible: view.projects.length > 0
            model: view.projects.map(value => value.label)
            selectionIndex: view.projects.findIndex(value => value.id === view.currentId)
            Accessible.name: qsTr("Wave project")
            onActivated: index => {
                view.currentId = view.projects[index].id;
                view.loadEditions(true);
            }
        }
        Text {
            visible: !!view.project
            Layout.fillWidth: true
            color: Theme.textSecondary
            wrapMode: Text.WordWrap
            text: {
                const project = view.project;
                if (!project) return "";
                if (project.waiting)
                    return project.selected ? qsTr("Waiting for the new version. The previous version is ready to play.") : qsTr("Waiting for a listening render.");
                if (project.error) return qsTr("Render failed: %1").arg(project.error);
                return project.path;
            }
        }
        RowLayout {
            Layout.fillWidth: true
            visible: !!view.project
            EchoButton {
                text: qsTr("Open in Wave")
                enabled: !waveLibrary.busy
                onClicked: if (view.project) waveLibrary.openProjectPath(view.project.path)
            }
            EchoButton {
                text: qsTr("Update listening version")
                enabled: !waveListening.busy
                onClicked: waveListening.update(view.currentId)
            }
        }
        ListView {
            Layout.fillWidth: true
            Layout.preferredHeight: Math.min(5, view.editions.length) * 36
            visible: view.editions.length > 0
            clip: true
            model: view.editions
            delegate: RowLayout {
                required property var modelData
                width: ListView.view.width
                height: 36
                readonly property bool activeEdition: view.project && view.project.selected && view.project.selected.id === modelData.id
                Text {
                    Layout.fillWidth: true
                    text: new Date(modelData.created_at_millis).toLocaleString(Qt.locale(), Locale.ShortFormat)
                    color: Theme.textPrimary
                    elide: Text.ElideRight
                }
                EchoButton {
                    text: activeEdition ? qsTr("Default version") : qsTr("Use for listening")
                    enabled: !activeEdition
                    ghost: true
                    onClicked: waveListening.select(view.currentId, modelData.id)
                }
            }
        }
        EchoButton {
            visible: view.moreEditions
            ghost: true
            text: qsTr("Earlier listening versions")
            onClicked: view.loadEditions(false)
        }
    }

}
