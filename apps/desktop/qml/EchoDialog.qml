//! Shared chrome for Library dialogs in both appearance modes.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Dialog {
    id: dialog
    property int preferredWidth: 520
    property url titleIcon

    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(preferredWidth, parent ? parent.width - 48 : preferredWidth)
    padding: 20
    modal: true
    dim: true
    focus: true
    closePolicy: Popup.CloseOnEscape
    spacing: 0

    Overlay.modal: Rectangle { color: Theme.dialogOverlay }

    background: Rectangle {
        radius: Theme.dialogRadius
        color: Theme.panelRaised
        border.color: Theme.borderStrong
    }

    header: Item {
        implicitHeight: 57
        Rectangle {
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
            height: 1
            color: Theme.border
        }
        RowLayout {
            anchors { fill: parent; leftMargin: 20; rightMargin: 14 }
            spacing: 10
            EchoIcon {
                visible: dialog.titleIcon.toString().length > 0
                source: dialog.titleIcon
                color: Theme.accentSelectionText
                size: 18
            }
            Text {
                Layout.fillWidth: true
                text: dialog.title
                color: Theme.textPrimary
                font.pixelSize: 17
                font.weight: Font.DemiBold
                elide: Text.ElideRight
                textFormat: Text.PlainText
            }
            EchoIconButton {
                source: "qrc:/EchoDesktop/icons/circle-x.svg"
                toolTipText: qsTr("Close")
                buttonSize: 28
                iconSize: 15
                onClicked: dialog.reject()
            }
        }
    }
}
