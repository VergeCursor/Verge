import unittest

from volume import Buttons


class TestVolume(unittest.TestCase):
    def setUp(self):
        self.changes = []
        self.b = Buttons(self.changes.append)

    def press(self, up, t, early=None):
        code = "EA" if up else "E9"
        name = "increase" if up else "decrease"
        for i in (1, 0):
            self.b.update(
                f"backboardd VolumeIncrement usage:0x{code} downEvent:{i}",
                t + 0.03 * (1 - i),
            )
        if early is not None:
            self.level(early, t + 0.04)
        self.b.update(f"SpringBoard Hardware Volume {name} press", t + 0.05)

    def level(self, x, t):
        self.b.update(f"SpringBoard newEffectiveVolume: {x:.6f} from AVSystem", t)

    def test_rapid(self):
        for i in range(6):
            self.press(True, i * 0.1)
            self.level((i + 1) / 16, i * 0.1 + 0.06)

        for i in range(6):
            t = 0.8 + 0.18 * i
            self.assertEqual(self.b.tick(t), 233)
            self.press(False, t, (5 - i) / 16)
        self.assertIsNone(self.b.tick(2))
        self.assertEqual(self.changes, [5] * 6)

    def test_immediate_on_release(self):
        self.b.update("backboardd VolumeDecrement usage:0xEA downEvent:1", 0)
        self.b.update("SpringBoard Hardware Volume increase press", 0.01)
        self.assertIsNone(self.b.tick(0.011))
        self.b.update("backboardd VolumeDecrement usage:0xEA downEvent:0", 0.02)
        self.assertEqual(self.b.tick(0.02), 233)
        self.press(False, 0.025)
        self.level(0, 0.08)
        self.assertIsNone(self.b.tick(0.4))
        self.assertEqual(self.changes, [5])

    def test_confirmed_increase_during_hold(self):
        self.b.update("backboardd VolumeIncrement usage:0xE9 downEvent:1", 0)
        self.b.update("SpringBoard Hardware Volume increase press", 0.01)
        self.assertIsNone(self.b.tick(0.02))
        self.level(0.0625, 0.03)
        self.assertEqual(self.b.tick(0.04), 0xEA)
        self.assertIsNone(self.b.tick(0.05))
        self.level(0, 0.06)
        self.assertIsNone(self.b.tick(0.2))

    def test_late_update(self):
        self.press(True, 0)
        self.level(0, 0.08)
        self.level(0.0625, 0.23)
        self.assertEqual(self.b.tick(0.25), 233)
        self.assertIsNone(self.b.tick(0.31))
        self.assertEqual(self.b.tick(0.55), 233)
        self.assertIsNone(self.b.tick(6))

    def test_level_before_direction_during_hold(self):
        self.b.update("backboardd VolumeIncrement usage:0xE9 downEvent:1", 0)
        self.level(0.125, 0.01)
        self.b.update("SpringBoard Hardware Volume increase press", 0.02)
        self.assertEqual(self.b.tick(0.03), 0xEA)
        self.b.update("backboardd VolumeIncrement usage:0xE9 downEvent:1", 0.04)
        self.level(0.0625, 0.06)
        self.assertEqual(self.b.tick(0.11), 0xEA)
        self.level(0, 0.13)
        self.assertIsNone(self.b.tick(0.2))

    def test_hold_without_level_is_bounded(self):
        self.b.update("backboardd VolumeDecrement usage:0xEA downEvent:1", 0)
        self.b.update("SpringBoard Hardware Volume increase press", 0.01)
        self.assertEqual(self.b.tick(0.045), 0xE9)
        self.assertIsNone(self.b.tick(0.25))
        self.assertIsNone(self.b.tick(0.6))
        self.assertEqual(self.changes, [5, 5])

    def test_confirmed_zero_ends_hold_correction(self):
        self.b.update("backboardd VolumeIncrement usage:0xE9 downEvent:1", 0)
        self.b.update("SpringBoard Hardware Volume increase press", 0.01)
        self.level(0, 0.02)
        self.assertIsNone(self.b.tick(0.1))
        self.level(0.0625, 0.15)
        self.assertEqual(self.b.tick(0.16), 0xEA)
        self.level(0, 0.17)
        self.assertIsNone(self.b.tick(0.4))

    def test_physical_tap_overlaps_correction(self):
        # The raw keys can arrive in either order before SpringBoard
        # acknowledges the correction and then the next physical press.
        for physical_first in (False, True):
            for physical, correction in (("EA", "E9"), ("E9", "EA")):
                changes = []
                b = Buttons(changes.append)

                def key(code, down, t, b=b):
                    b.update(
                        f"backboardd VolumeIncrement usage:0x{code} downEvent:{down}", t
                    )

                key(physical, 1, 0)
                key(physical, 0, 0.03)
                b.update("SpringBoard Hardware Volume increase press", 0.04)
                self.assertEqual(b.tick(0.04), int(correction, 16))
                a, c = (
                    (physical, correction) if physical_first else (correction, physical)
                )
                key(a, 1, 0.05)
                key(c, 1, 0.06)
                key(correction, 0, 0.07)
                b.update("SpringBoard Hardware Volume decrease press", 0.08)
                b.update("SpringBoard newEffectiveVolume: 0.000000 from AVSystem", 0.09)
                key(physical, 0, 0.10)
                b.update("SpringBoard Hardware Volume increase press", 0.11)
                self.assertEqual(changes, [5, 5])
                self.assertEqual(b.tick(0.12), int(correction, 16))

    def test_wrong_direction_echo_disarms_correction(self):
        self.press(True, 0)
        self.assertEqual(self.b.tick(0.06), 0xE9)
        self.b.update("backboardd VolumeIncrement usage:0xE9 downEvent:1", 0.07)
        self.b.update("SpringBoard Hardware Volume increase press", 0.08)
        self.level(0.125, 0.10)
        self.assertIsNone(self.b.tick(0.3))
        self.assertEqual(self.changes, [5])
