"""Slint-Python のアナログ時計。時刻の取得と角度の計算を Python で行う。

使い方: python clock.py [--at HH:MM:SS]
--at を付けると、その時刻から進み始める(画面の確認とテスト用)。
"""
import datetime
import os
import sys


def hand_angles(t):
    """時刻から (時針, 分針, 秒針) の角度(度。0〜360 未満)を返す。

    時針は 1 分で 0.5 度、分針は 1 秒で 0.1 度ずつ動く(なめらかに動く針)。
    秒針は 1 秒ごとに 6 度進む。
    """
    hour = (t.hour % 12) * 30 + t.minute * 0.5
    minute = t.minute * 6 + t.second * 0.1
    second = t.second * 6
    return hour, minute, second


def unwrap(previous, new):
    """new(0〜360 未満)に 360 の倍数を足し、previous に最も近い値にして返す。

    59 秒から 0 秒に戻るときに、角度が 354 度から 0 度へ急に減って針が逆回りに
    アニメーションするのを防ぐ。前の値より少し大きい値(360 度、720 度、…)を返す。
    """
    return new + 360 * round((previous - new) / 360)


class Angles:
    """3 本の針の角度を、折り返さない値(単調に増える値)として保持する。"""

    def __init__(self):
        self.values = None

    def update(self, t):
        new = hand_angles(t)
        if self.values is None:
            self.values = new
        else:
            self.values = tuple(unwrap(p, n) for p, n in zip(self.values, new))
        return self.values


def main():
    import slint

    offset = datetime.timedelta()
    if "--at" in sys.argv:
        h, m, s = (int(x) for x in sys.argv[sys.argv.index("--at") + 1].split(":"))
        now = datetime.datetime.now()
        offset = now.replace(hour=h, minute=m, second=s, microsecond=0) - now

    here = os.path.dirname(os.path.abspath(__file__))
    angles = Angles()

    class App(slint.load_file(os.path.join(here, "clock.slint")).Clock):
        @slint.callback
        def tick(self):
            hour, minute, second = angles.update(datetime.datetime.now() + offset)
            self.hour_angle = hour
            self.minute_angle = minute
            self.second_angle = second

    app = App()
    app.tick()
    app.run()


if __name__ == "__main__":
    main()
