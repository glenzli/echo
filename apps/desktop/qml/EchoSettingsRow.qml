//! Label, supporting text and an interactive control for a preference.
import QtQuick
import QtQuick.Layouts

RowLayout {
    id: row
    property string title: ""
    property string detail: ""
    default property alias control: controls.data
    spacing: 22

    ColumnLayout {
        Layout.fillWidth: true
        spacing: 4
        Text {
            Layout.fillWidth: true
            text: row.title
            color: Theme.textPrimary
            wrapMode: Text.WordWrap
            font.pixelSize: 13
            font.weight: Font.DemiBold
        }
        Text {
            Layout.fillWidth: true
            visible: row.detail.length > 0
            text: row.detail
            color: Theme.textSecondary
            wrapMode: Text.WordWrap
            font.pixelSize: 11
        }
    }
    RowLayout { id: controls; spacing: 8 }
}
