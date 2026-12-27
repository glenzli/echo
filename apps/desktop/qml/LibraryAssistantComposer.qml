//! Shared prompt entry. The caller controls admission and keeps rejected drafts.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import EchoDesktop

Rectangle {
    id: composer

    required property string placeholder
    required property string submitLabel
    required property string privacyLabel
    required property string stopLabel
    required property string inputName
    required property string submitName
    required property bool canSubmit
    required property bool busy
    required property var submitText
    signal stopRequested

    radius: 10
    color: Theme.window
    border.color: input.activeFocus ? Theme.accent : Theme.border
    implicitHeight: controls.implicitHeight + 16

    function submit(): void {
        const value = input.text.trim();
        if (canSubmit && value.length > 0 && submitText(value))
            input.clear();
    }

    ColumnLayout {
        id: controls
        width: parent.width - 16
        x: 8
        y: 8
        spacing: 5

        TextArea {
            id: input
            objectName: composer.inputName
            Layout.fillWidth: true
            Layout.preferredHeight: 53
            padding: 3
            wrapMode: TextEdit.Wrap
            textFormat: TextEdit.PlainText
            placeholderText: composer.placeholder
            Accessible.name: placeholderText
            color: Theme.textPrimary
            placeholderTextColor: Theme.textMuted
            font.pixelSize: Theme.fontBody
            background: Item {}
            Keys.onReturnPressed: event => {
                if (!inputMethodComposing && !(event.modifiers & Qt.ShiftModifier)) {
                    event.accepted = true;
                    composer.submit();
                }
            }
            Keys.onEnterPressed: event => {
                if (!inputMethodComposing && !(event.modifiers & Qt.ShiftModifier)) {
                    event.accepted = true;
                    composer.submit();
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Text {
                Layout.fillWidth: true
                text: composer.privacyLabel
                elide: Text.ElideRight
                color: Theme.textSecondary
                font.pixelSize: Theme.fontMeta
            }
            EchoIconButton {
                visible: composer.busy
                source: "qrc:/EchoDesktop/icons/stop.svg"
                toolTipText: composer.stopLabel
                accessibleName: toolTipText
                buttonSize: 28
                onClicked: composer.stopRequested()
            }
            EchoButton {
                objectName: composer.submitName
                text: composer.submitLabel
                implicitHeight: Theme.compactControlHeight
                enabled: composer.canSubmit && input.text.trim().length > 0
                onClicked: composer.submit()
            }
        }
    }
}
