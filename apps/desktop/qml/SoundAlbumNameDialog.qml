//! Centered name editor shared by album creation, rename, and suggestion
//! confirmation. User text crosses persistence only on explicit confirmation.

import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import EchoDesktop

EchoDialog {
    id: dialog

    property string heading: ""
    property string actionText: ""

    signal submitted(string name)

    function show(title: string, action: string, name: string) : void {
        heading = title
        actionText = action
        nameField.text = name
        open()
    }

    title: heading
    titleIcon: "qrc:/EchoDesktop/icons/album.svg"
    preferredWidth: 400
    onOpened: { nameField.forceActiveFocus(); nameField.selectAll(); }

    contentItem: ColumnLayout {
        spacing: 8
        EchoTextField {
            id: nameField

            Layout.fillWidth: true
            placeholderText: qsTr("Collection name")
            maximumLength: 80
            onAccepted: if (confirmButton.enabled) confirmButton.clicked()
        }

    }
    footer: EchoDialogFooter {
        EchoButton { text: qsTr("Cancel"); ghost: true; onClicked: dialog.reject() }
        EchoButton {
            id: confirmButton
            text: dialog.actionText
            enabled: nameField.text.trim().length > 0
            onClicked: {
                const name = nameField.text.trim();
                if (!name.length)
                    return;
                dialog.submitted(name);
                dialog.accept();
            }
        }
    }
}
