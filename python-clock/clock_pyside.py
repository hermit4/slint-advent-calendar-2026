"""PySide6(QML)のアナログ時計。角度の計算は clock.py(Slint 版と共通)を使う。

使い方: python clock_pyside.py [--at HH:MM:SS]
--at を付けると、その時刻から進み始める(画面の確認用)。
"""
import datetime
import os
import sys

from PySide6.QtCore import QTimer
from PySide6.QtGui import QGuiApplication
from PySide6.QtQml import QQmlApplicationEngine

from clock import Angles


def main():
    offset = datetime.timedelta()
    if "--at" in sys.argv:
        h, m, s = (int(x) for x in sys.argv[sys.argv.index("--at") + 1].split(":"))
        now = datetime.datetime.now()
        offset = now.replace(hour=h, minute=m, second=s, microsecond=0) - now

    here = os.path.dirname(os.path.abspath(__file__))
    app = QGuiApplication(sys.argv)
    engine = QQmlApplicationEngine()
    engine.load(os.path.join(here, "clock.qml"))
    if not engine.rootObjects():
        sys.exit(1)
    window = engine.rootObjects()[0]
    angles = Angles()

    def tick():
        hour, minute, second = angles.update(datetime.datetime.now() + offset)
        window.setProperty("hourAngle", hour)
        window.setProperty("minuteAngle", minute)
        window.setProperty("secondAngle", second)

    timer = QTimer()
    timer.setInterval(100)
    timer.timeout.connect(tick)
    tick()
    timer.start()
    sys.exit(app.exec())


if __name__ == "__main__":
    main()
