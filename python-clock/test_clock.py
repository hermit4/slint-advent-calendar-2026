"""角度の計算のテスト(画面は使わない)。python test_clock.py で実行する。"""
import datetime
import unittest

from clock import Angles, hand_angles


def at(h, m, s):
    return datetime.datetime(2026, 12, 22, h, m, s)


class HandAngles(unittest.TestCase):
    def test_noon_and_three(self):
        self.assertEqual(hand_angles(at(0, 0, 0)), (0, 0, 0))
        self.assertEqual(hand_angles(at(15, 0, 0)), (90, 0, 0))

    def test_half_past_six(self):
        self.assertEqual(hand_angles(at(6, 30, 0)), (195, 180, 0))

    def test_hour_hand_moves_with_minutes(self):
        self.assertEqual(hand_angles(at(11, 59, 0))[0], 359.5)


class Unwrapped(unittest.TestCase):
    def run_through(self, start, seconds):
        angles, history = Angles(), []
        for i in range(seconds):
            history.append(angles.update(start + datetime.timedelta(seconds=i)))
        return history

    def test_never_goes_backwards_across_a_minute(self):
        history = self.run_through(at(10, 59, 55), 12)
        for hand in range(3):
            values = [h[hand] for h in history]
            self.assertEqual(values, sorted(values), hand)
        self.assertEqual(history[-1][2] - history[0][2], 11 * 6)

    def test_never_goes_backwards_across_midnight(self):
        history = self.run_through(at(23, 59, 55), 12)
        for hand in range(3):
            values = [h[hand] for h in history]
            self.assertEqual(values, sorted(values), hand)

    def test_steps_stay_small(self):
        history = self.run_through(at(11, 58, 0), 300)
        for before, after in zip(history, history[1:]):
            for hand in range(3):
                self.assertLessEqual(after[hand] - before[hand], 6.0001)


if __name__ == "__main__":
    unittest.main()
