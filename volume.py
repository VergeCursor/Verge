"""Volume relay. Parse only button and level markers, never persist device logs."""

import asyncio
import re
import time

from pymobiledevice3.remote.core_device.hid_service import IndigoHIDService
from pymobiledevice3.services.syslog import SyslogService

RAW = re.compile(
    r"Volume(?:Increment|Decrement).*?usage:0x(E9|EA) downEvent:([01])", re.IGNORECASE
)
PRESS = re.compile(r"Hardware Volume (increase|decrease) press", re.IGNORECASE)
LEVEL = re.compile(r"newEffectiveVolume: ([01]\.\d+) from AVSystem")


class Buttons:
    def __init__(self, change):
        self.change = change
        self.raw = None
        self.held = None
        self.echo = None
        self.echo_seen = False
        self.level = None
        self.undo = None
        self.until = 0.0
        self.pending = False
        self.press_time = 0.0
        self.last_level = -1.0
        self.wake = asyncio.Event()
        self.repeat = 0.0
        self.direction = 0
        self.next_try = 0.0
        self.attempts = 0

    def update(self, line, now):
        if "backboardd" in line and (match := RAW.search(line)):
            code = int(match[1], 16)
            if match[2] == "1":
                # The compensating key and the next physical tap can overlap.
                # Keep the physical key until its own direction report arrives.
                if self.echo and self.echo[0] == code and now < self.echo[1]:
                    self.echo_seen = True
                    return
                if self.held == code:
                    return
                self.raw = (now, code)
                self.held = code
                self.press_time = now
                self.pending = False
                self.direction = 0
            elif code == self.held:
                self.held = None
                self.wake.set()
                self.direction = 0
                if self.undo:
                    self.until = now + 5.0
        if "SpringBoard" not in line:
            return
        if match := LEVEL.search(line):
            # The final level can arrive before the HID echo, or after a stale
            # zero. Keep the direction until the burst has fully settled.
            self.level = float(match[1])
            self.last_level = now
            if self.held and self.direction > 0 and self.level:
                # A long hold can exceed the short retry budget. Renew it
                # only on fresh input from the device.
                if self.echo and self.level < self.echo[2]:
                    self.attempts = 0
                self.until = now + 5.0
            if self.level == 0:
                self.attempts = 0
                self.pending = False
                self.next_try = 0.0
            elif self.echo and self.level < self.echo[2]:
                self.next_try = min(self.next_try, now + 0.01)
            self.wake.set()
        if not (match := PRESS.search(line)):
            return
        up = match[1].lower() == "increase"
        raw = self.raw
        code = raw[1] if raw and now - raw[0] < 1.5 else None
        if (
            self.echo
            and now < self.echo[1]
            and (not up or (self.echo_seen and code is None))
        ):
            # A decrease acknowledges our outgoing command. Do not consume
            # any intervening physical increase or change the Windows gain.
            self.echo = None
            self.echo_seen = False
            self.next_try = min(self.next_try, now + 0.035)
            self.wake.set()
            if up:
                self.undo = None  # orientation changed: never repeat an increase
            return
        self.raw = None
        # Correct a known increase at release without waiting for the volume HUD.
        self.pending = bool(up and code)
        self.wake.set()
        self.change(5 if up else -5)
        self.until = now + 5.0
        self.attempts = 0
        if self.held:
            self.direction = 5 if up else -5
            self.repeat = now + 0.38
        if code:
            self.undo = (0xE9 if code == 0xEA else 0xEA) if up else code

    def tick(self, now):
        if self.held:
            if self.direction and now >= self.repeat and now < self.until:
                self.change(self.direction)
                self.repeat = now + 0.14
            # A level event may arrive before the direction or while a
            # previous correction is in flight. Keep correcting until zero
            # while telemetry remains fresh. Never guess orientation.
            if self.direction <= 0 or now < self.next_try:
                return
            fresh = self.last_level >= self.press_time and now - self.last_level < 0.45
            if not fresh and (not self.pending or now - self.press_time < 0.04):
                return
            if fresh and not self.level:
                return
        if not self.undo or now > self.until or not (self.pending or self.level):
            return
        if self.attempts >= 20 or (not self.pending and now < self.next_try):
            return
        if self.echo and now < self.echo[1]:
            return
        self.pending = False
        # Missing level notifications must not permanently disable correction.
        # Allow one outstanding tap and bound retries even if telemetry stops.
        self.next_try = now + (0.065 if self.held else 0.12)
        self.echo_seen = False
        self.echo = (
            self.undo,
            now + (0.065 if self.held else 0.115),
            self.level or 0.0,
        )
        self.attempts += 1
        return self.undo


async def watch(rsd, change):
    while True:
        try:
            state = Buttons(change)
            async with SyslogService(rsd) as service, IndigoHIDService(rsd) as hid:

                async def read(state):
                    async for line in service.watch():
                        if isinstance(line, bytes):
                            line = line.decode("utf8", "ignore")
                        if "Volume" in line:
                            state.update(line, time.monotonic())

                reader = asyncio.create_task(read(state))
                try:
                    while not reader.done():
                        # Wake on a release/level report, even between periodic checks.
                        try:
                            await asyncio.wait_for(state.wake.wait(), 0.025)
                        except TimeoutError:
                            pass
                        state.wake.clear()
                        code = state.tick(time.monotonic())
                        if code:
                            try:
                                await hid.send_button(12, code, 1)
                                await asyncio.sleep(0.018)
                            finally:
                                await hid.send_button(12, code, 2)
                    await reader
                finally:
                    reader.cancel()
                    await asyncio.gather(reader, return_exceptions=True)
        except Exception:
            pass
        await asyncio.sleep(2)
