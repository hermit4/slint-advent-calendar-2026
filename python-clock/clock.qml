// アナログ時計(PySide6 / QML 版)。Slint 版 clock.slint と同じ見た目・同じ寸法にしてある。
// 針の角度は Python から受け取る(0 度が 12 時の向き、時計回りが正)。
import QtQuick
import QtQuick.Window

Window {
    id: root
    visible: true
    title: "Analog clock (PySide6)"
    width: 320
    height: 240
    minimumWidth: 320
    maximumWidth: 320
    minimumHeight: 240
    maximumHeight: 240
    color: "#646464"

    property real hourAngle: 0
    property real minuteAngle: 0
    property real secondAngle: 0

    readonly property real cx: width / 2
    readonly property real cy: height / 2
    readonly property real radius: 100

    // 文字板
    Rectangle {
        x: root.cx - root.radius
        y: root.cy - root.radius
        width: root.radius * 2
        height: root.radius * 2
        radius: root.radius
        color: "#1c2430"
        border.width: 4
        border.color: "#d0d6de"
    }

    // 目盛り(12 本。3 の倍数は長く)。中心を軸に回す
    Repeater {
        model: 12
        Rectangle {
            required property int index
            readonly property real inset: 8
            x: root.cx - 1.5
            y: root.cy - root.radius + inset
            width: 3
            height: index % 3 === 0 ? 14 : 8
            color: "white"
            transform: Rotation {
                origin.x: 1.5
                origin.y: root.radius - 8
                angle: index * 30
            }
        }
    }

    component Numeral: Text {
        width: 30
        color: "white"
        font.pixelSize: 14
        horizontalAlignment: Text.AlignHCenter
    }
    Numeral { x: root.cx - 15; y: root.cy - root.radius + 24; text: "12" }
    Numeral { x: root.cx + root.radius - 44; y: root.cy - 9; text: "3" }
    Numeral { x: root.cx - 15; y: root.cy + root.radius - 42; text: "6" }
    Numeral { x: root.cx - root.radius + 14; y: root.cy - 9; text: "9" }

    // 時針
    Rectangle {
        x: root.cx - 4
        y: root.cy - 50
        width: 8
        height: 58
        radius: 4
        color: "#e8edf3"
        transform: Rotation {
            origin.x: 4
            origin.y: 50
            angle: root.hourAngle
            Behavior on angle { NumberAnimation { duration: 250; easing.type: Easing.InOutQuad } }
        }
    }

    // 分針
    Rectangle {
        x: root.cx - 3
        y: root.cy - 76
        width: 6
        height: 84
        radius: 3
        color: "#e8edf3"
        transform: Rotation {
            origin.x: 3
            origin.y: 76
            angle: root.minuteAngle
            Behavior on angle { NumberAnimation { duration: 250; easing.type: Easing.InOutQuad } }
        }
    }

    // 秒針(後ろに短い尾がある)
    Rectangle {
        x: root.cx - 1
        y: root.cy - 84
        width: 2
        height: 100
        color: "#ff5a4d"
        transform: Rotation {
            origin.x: 1
            origin.y: 84
            angle: root.secondAngle
            Behavior on angle { NumberAnimation { duration: 250; easing.type: Easing.InOutQuad } }
        }
    }

    // 中心のキャップ
    Rectangle {
        x: root.cx - 6
        y: root.cy - 6
        width: 12
        height: 12
        radius: 6
        color: "#ff5a4d"
    }
}
