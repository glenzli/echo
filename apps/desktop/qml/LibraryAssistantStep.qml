//! A progress row used for local checks and Codex tool activity.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import EchoDesktop

RowLayout {
    id: step
    required property string label
    property bool busy: false
    spacing: 7

    EchoIcon {
        visible: !step.busy
        Layout.alignment: Qt.AlignTop
        source: "qrc:/EchoDesktop/icons/history.svg"
        size: 13
        color: Theme.textMuted
    }
    BusyIndicator {
        visible: step.busy
        Layout.preferredWidth: 16
        Layout.preferredHeight: 16
        running: visible
    }
    Text {
        Layout.fillWidth: true
        text: step.label
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        color: Theme.textSecondary
        font.pixelSize: step.busy ? Theme.fontBody : Theme.fontMeta
    }
}
