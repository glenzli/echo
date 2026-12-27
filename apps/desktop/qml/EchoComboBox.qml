//! Theme-aligned selector shared by the source bin and project inspector.
import QtQuick
import QtQuick.Controls

ComboBox {
    id: control
    // Opt-in semantic selection. Rebuilding translated string models resets
    // ComboBox.currentIndex internally, even when the authored value is stable.
    property int selectionIndex: -1
    onSelectionIndexChanged: {
        if (selectionIndex >= 0)
            currentIndex = selectionIndex;
    }
    onModelChanged: Qt.callLater(() => {
        if (control.selectionIndex >= 0)
            control.currentIndex = control.selectionIndex;
    })
    implicitHeight: Theme.controlHeight
    hoverEnabled: true
    font.pixelSize: Theme.fontBody
    leftPadding: 10
    rightPadding: 28
    contentItem: Text {
        text: control.displayText
        font: control.font
        color: control.enabled ? Theme.textPrimary : Theme.textDisabled
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
    }
    indicator: EchoIcon {
        x: control.width - width - 9
        y: (control.height - height) / 2
        source: "qrc:/EchoDesktop/icons/chevron-down.svg"
        color: Theme.textMuted
        size: 14
    }
    background: Rectangle {
        radius: Theme.controlRadius
        color: control.down ? Theme.controlPressed : control.hovered ? Theme.buttonHoverSurface : Theme.control
        border.color: control.visualFocus ? Theme.focusRing : Theme.buttonBorder
    }
    delegate: ItemDelegate {
        id: option
        required property int index
        width: control.popup.availableWidth
        height: Theme.compactControlHeight + 3
        highlighted: control.highlightedIndex === index
        text: control.textAt(index)
        contentItem: Text {
            text: option.text
            color: option.index === control.currentIndex ? Theme.accentSelectionText : Theme.textPrimary
            font: control.font
            elide: Text.ElideRight
            verticalAlignment: Text.AlignVCenter
        }
        background: Rectangle {
            radius: Theme.compactControlRadius
            color: option.highlighted || option.hovered ? Theme.accentSurface : Theme.transparent
        }
    }
    popup: Popup {
        y: control.height + 4
        width: control.width
        implicitHeight: Math.min(contentItem.implicitHeight + 8, 252)
        padding: 4
        contentItem: ListView {
            clip: true
            implicitHeight: contentHeight
            model: control.popup.visible ? control.delegateModel : null
            currentIndex: control.highlightedIndex
            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
        }
        background: Rectangle {
            radius: Theme.controlRadius
            color: Theme.panelRaised
            border.color: Theme.borderStrong
        }
    }
}
