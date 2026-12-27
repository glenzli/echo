//! Content-sized actions aligned at the trailing edge of a dialog.
import QtQuick
import QtQuick.Layouts

Item {
    default property alias actions: buttons.data
    implicitHeight: 58
    implicitWidth: buttons.implicitWidth + 40

    Rectangle {
        anchors { left: parent.left; right: parent.right; top: parent.top }
        height: 1
        color: Theme.border
    }
    RowLayout {
        id: buttons
        anchors { right: parent.right; rightMargin: 20; verticalCenter: parent.verticalCenter }
        spacing: 8
    }
}
