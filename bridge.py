"""USB-only clipboard and shared audio output. No screen, microphone or content logs."""

import asyncio
import audioop
import contextlib
import io
import logging
import plistlib
import re
import sys
import time
import uuid
from pathlib import Path
from types import SimpleNamespace

import sounddevice as sd
import win32clipboard as clip
import win32gui
from PIL import BmpImagePlugin, Image
from pymobiledevice3.remote.core_device.display_service import DisplayService
from pymobiledevice3.remote.core_device.pasteboard_service import (
    POLICY_PROMISE_SECONDARY,
    PasteboardContent,
    PasteboardMonitor,
    PasteboardService,
    _change_id,
    _fingerprint,
    _promises_an_image,
    text_item,
)
from pymobiledevice3.remote.core_device.screen_stream import (
    extend_sequence,
    rtcp_receiver_report,
    rtcp_sdes,
    rtp_payload,
)
from pymobiledevice3.remote.userspace_tunnel import UserspaceRsdTunnel, UserspaceUdp

import volume
from ipad_usb import usb_provider

logging.disable(logging.CRITICAL)
ROOT = Path(__file__).resolve().parent / "iPad USB"
PNG = clip.RegisterClipboardFormat("PNG")
HTML = clip.RegisterClipboardFormat("HTML Format")
RTF = clip.RegisterClipboardFormat("Rich Text Format")
URL = clip.RegisterClipboardFormat("UniformResourceLocatorW")
JPEG = clip.RegisterClipboardFormat("JFIF")
SEQ = clip.GetClipboardSequenceNumber
diag = "--test" in sys.argv
stats = dict(
    audio=0, frames=0, nonzero=0, played=0, errors=0, monitor=0, to_pc=0, to_pad=0
)


def encode(image, fmt):
    buf = io.BytesIO()
    image.save(buf, fmt)
    return buf.getvalue()


def fragment(data):
    fields = dict(re.findall(rb"(StartFragment|EndFragment): *([0-9]+)", data[:1024]))
    a, b = int(fields.get(b"StartFragment", 0)), int(fields.get(b"EndFragment", 0))
    return data[a:b] if 0 < a < b <= len(data) else None


def win_html(data):
    template = b"Version:1.0\r\nStartHTML:%010d\r\nEndHTML:%010d\r\nStartFragment:%010d\r\nEndFragment:%010d\r\n"
    start = len(template % (0, 0, 0, 0))
    pre = b"<html><body><!--StartFragment-->"
    post = b"<!--EndFragment--></body></html>"
    a = start + len(pre)
    b = a + len(data)
    return template % (start, b + len(post), a, b) + pre + data + post + b"\0"


class Monitor(PasteboardMonitor):
    async def _check(self):
        version = SEQ()
        async with PasteboardService(self._rsd) as service:
            snap = await asyncio.wait_for(
                service.get(data_policy=POLICY_PROMISE_SECONDARY), 10
            )
        change = _change_id(snap)
        if change and change == self._last_change:
            return
        content = PasteboardContent.from_snapshot(snap)
        extra = {}
        for item in snap.get("pasteboard", snap).get("items", []):
            for uti, entry in item.get("data", {}).items():
                data = entry.get("data")
                if not isinstance(data, bytes) or not data:
                    continue
                if uti == "public.url":
                    try:
                        url = plistlib.loads(data)
                        if isinstance(url, list):
                            url = url[0]
                    except Exception:
                        url = data.decode("utf8", "ignore")
                    if isinstance(url, str) and url.startswith(("http://", "https://")):
                        extra[URL] = (url + "\0").encode("utf-16-le")
                        if not content.text:
                            content = PasteboardContent(
                                text=url,
                                image=content.image,
                                image_uti=content.image_uti,
                            )
                if uti == "public.html":
                    extra[HTML] = win_html(data)
                if uti == "public.rtf":
                    extra[RTF] = data
        if not content and not extra and _promises_an_image(snap):
            return await super()._check()
        if self._set_tasks:
            await asyncio.wait(list(self._set_tasks), timeout=1.0)
        self._last_change = change
        now = time.monotonic()
        self._recent_host_content = {
            k: v for k, v in self._recent_host_content.items() if now - v < 3
        }
        fp = _fingerprint(content.image or (content.text or "").encode())
        if (
            change in self._own_changes
            or fp in self._recent_host_content
            or version != SEQ()
        ):
            return
        if content or extra:
            self._on_change(
                SimpleNamespace(text=content.text, image=content.image, extra=extra)
            )


def read_clip():
    """Copy the available representations while holding the clipboard briefly."""
    clip.OpenClipboard()
    try:
        formats = {}
        for fmt in (clip.CF_UNICODETEXT, HTML, RTF, URL, PNG, JPEG, clip.CF_DIB):
            if not clip.IsClipboardFormatAvailable(fmt):
                continue
            if fmt in (JPEG, clip.CF_DIB) and (PNG in formats or JPEG in formats):
                continue
            with contextlib.suppress(Exception):
                raw = clip.GetClipboardData(fmt)
                if raw:
                    formats[fmt] = raw
        return formats
    finally:
        clip.CloseClipboard()


def ipad_item(formats):
    """Keep alternate formats together so the receiving app can choose."""
    text = formats.get(clip.CF_UNICODETEXT, "").replace("\r\n", "\n")
    raw_url = formats.get(URL, b"")
    url = (
        raw_url.decode("utf-16-le", "ignore").rstrip("\0")
        if isinstance(raw_url, bytes)
        else raw_url
    )
    if not url and re.fullmatch(r"https?://[^\s]+", text):
        url = text
    extra = {}
    if url.startswith(("https://", "http://")):
        extra["public.url"] = plistlib.dumps([url, ""], fmt=plistlib.FMT_BINARY)
        text = text or url
    html = fragment(formats.get(HTML, b""))
    if html:
        extra["public.html"] = html
    rtf = formats.get(RTF, b"").rstrip(b"\0")
    if rtf:
        extra["public.rtf"] = rtf
    image = formats.get(PNG)
    if not image:
        try:
            if JPEG in formats:
                image = encode(Image.open(io.BytesIO(formats[JPEG])), "PNG")
            elif clip.CF_DIB in formats:
                image = encode(
                    BmpImagePlugin.DibImageFile(io.BytesIO(formats[clip.CF_DIB])), "PNG"
                )
        except (OSError, ValueError, SyntaxError):
            pass
    if image:
        extra = {"public.png": image, **extra}
    item = text_item(text) if text else {"types": [], "data": {}}
    for uti, raw in extra.items():
        item["types"].append(uti)
        item["data"][uti] = {"data": raw}
    if not item["types"]:
        return None
    return item, _fingerprint(image or text.encode() or next(iter(extra.values())))


def image_formats(raw):
    im = Image.open(io.BytesIO(raw))
    return encode(im, "PNG"), encode(im.convert("RGB"), "BMP")[14:]


async def clipboard(rsd):
    owner = win32gui.CreateWindow("STATIC", "", 0, 0, 0, 0, 0, 0, 0, 0, None)
    seen = SEQ()
    changes = asyncio.Queue()
    monitor = Monitor(
        rsd, lambda item: changes.put_nowait((SEQ(), item)), allow_full_pull=True
    )
    try:
        await monitor.start()
        while True:
            await asyncio.sleep(0.065)
            stats["monitor"] = int(monitor._last_change is not None)
            while changes.qsize() > 1:
                changes.get_nowait()
            if not changes.empty():
                version, item = changes.get_nowait()
                formats = list(getattr(item, "extra", {}).items())
                if item.image:
                    try:
                        png, dib = await asyncio.to_thread(image_formats, item.image)
                        formats.extend([(PNG, png), (clip.CF_DIB, dib)])
                    except Exception:
                        pass
                if item.text is not None:
                    formats.append(
                        (
                            clip.CF_UNICODETEXT,
                            item.text.replace("\r\n", "\n").replace("\n", "\r\n"),
                        )
                    )
                if not formats or version != seen:
                    continue
                for _ in range(10):
                    try:
                        clip.OpenClipboard(owner)
                    except Exception:
                        await asyncio.sleep(0.025)
                        continue
                    try:
                        if SEQ() == version:
                            clip.EmptyClipboard()
                            for fmt, data in formats:
                                clip.SetClipboardData(fmt, data)
                            stats["to_pc"] += 1
                    finally:
                        clip.CloseClipboard()
                        seen = SEQ()
                    break
            current = SEQ()
            if current == seen:
                continue
            try:
                value = read_clip()
            except Exception:
                continue
            if value:
                prepared = await asyncio.to_thread(ipad_item, value)
                if prepared and SEQ() == current:
                    item, fingerprint = prepared
                    await monitor._set([item], fingerprint, 5.0)
                    stats["to_pad"] += 1
            seen = current
    finally:
        stats["monitor"] = 0
        try:
            await monitor.stop()
        finally:
            win32gui.DestroyWindow(owner)


level = 100


def change_volume(delta):
    global level
    level = max(0, min(100, level + delta))
    path = ROOT / "ipad.conf"
    with contextlib.suppress(OSError):
        config = path.read_text(encoding="utf-8-sig")
        clean = re.sub(r"(?m)^volume=.*$", "", config).rstrip()
        temp = path.with_suffix(".gain.tmp")
        temp.write_text(clean + "\nvolume=" + str(level) + "\n", encoding="utf8")
        temp.replace(path)


class Output:
    def __init__(self):
        self.buf = bytearray()
        self.primed = False

    def mix(self, out, frames, t, status):
        n = frames * 4
        if len(self.buf) < n or (not self.primed and len(self.buf) < 7680):
            out[:] = bytes(n)
            self.primed = False
            return
        self.primed = True
        out[:] = self.buf[:n]
        del self.buf[:n]
        stats["played"] += frames

    def push(self, pcm):
        self.buf.extend(audioop.mul(pcm, 2, level / 100.0) if level < 100 else pcm)
        if len(self.buf) > 30720:
            del self.buf[:-11520]


async def sound(rsd):
    from pymobiledevice3.remote.core_device.aac_eld import LibavAACELDDecoder

    decoder = LibavAACELDDecoder()
    output = Output()
    device = next(
        h["default_output_device"]
        for h in sd.query_hostapis()
        if h["name"] == "Windows WASAPI"
    )
    if device < 0:
        raise RuntimeError("No shared output")
    with sd.RawOutputStream(
        device=device,
        channels=2,
        dtype="int16",
        samplerate=48000,
        extra_settings=sd.WasapiSettings(exclusive=False, auto_convert=True),
        callback=output.mix,
        blocksize=480,
        latency="low",
    ) as player:
        async with DisplayService(rsd) as svc:
            sock = UserspaceUdp()
            peer = rsd.service.address[0]
            session = uuid.uuid4()
            try:
                answer = await asyncio.wait_for(
                    svc.start_audio_stream(
                        sock.local_ip, sock.port, peer, client_session_id=session
                    ),
                    12,
                )
                cfg = answer["connection"]["streamConfig"]
                local, remote, port = (
                    int(cfg[k]) for k in ("RemoteSSRC", "LocalSSRC", "SourcePort")
                )
                stats["audio"] = 1
                highest = 0

                async def keepalive():
                    while True:
                        await asyncio.sleep(1)
                        await sock.sendto(
                            rtcp_receiver_report(local, remote, highest)
                            + rtcp_sdes(local),
                            peer,
                            port,
                        )
                        if not player.active:
                            raise RuntimeError("Output changed")

                keep = asyncio.create_task(keepalive())
                buttons = asyncio.create_task(volume.watch(rsd, change_volume))
                try:
                    fails = 0
                    while True:
                        if keep.done():
                            await keep
                        try:
                            raw = await asyncio.wait_for(sock.recv(65535), 3)
                        except TimeoutError:
                            await asyncio.wait_for(
                                svc.get_media_stream_server_status(), 4
                            )
                            continue
                        payload = rtp_payload(raw)
                        if not payload:
                            continue
                        highest = extend_sequence(
                            highest, int.from_bytes(raw[2:4], "big")
                        )
                        try:
                            pcm = decoder.decode(payload)
                            fails = 0
                        except Exception:
                            stats["errors"] += 1
                            fails += 1
                            if fails == 5:
                                decoder = LibavAACELDDecoder()
                                fails = 0
                            continue
                        stats["frames"] += 1
                        if diag and any(pcm):
                            stats["nonzero"] += 1
                        output.push(pcm)
                finally:
                    keep.cancel()
                    buttons.cancel()
                    await asyncio.gather(keep, buttons, return_exceptions=True)
            finally:
                stats["audio"] = 0
                sock.close()
                # Never stop unrelated CoreDevice sessions.
                with contextlib.suppress(Exception):
                    sessions = (
                        await asyncio.wait_for(svc.get_media_stream_server_status(), 2)
                    )["sessions"]
                    if len(sessions) == 1:
                        opts = sessions[0]["connection"]["options"]
                        if str(
                            opts["avcMediaStreamOptionClientSessionID"]["uuid"]
                        ) == str(session):
                            await asyncio.wait_for(
                                svc.stop_media_stream(stop_all=True), 2
                            )


def read_settings():
    path = ROOT / "ipad.conf"
    if not path.is_file():
        return {}
    values = {}
    for line in path.read_text(encoding="utf-8-sig").splitlines():
        if line.strip() and not line.lstrip().startswith("#"):
            key, value = line.split("=", 1)
            values[key.strip()] = value.strip()
    return values


async def run():
    global level
    async with UserspaceRsdTunnel(
        provider_factory=usb_provider, remotepairing_fallback=False
    ) as rsd:
        tasks = {}
        try:
            i = 0
            while True:
                settings = read_settings()
                level = max(0, min(100, int(settings.get("volume", "100"))))
                for key, func in [("audio", sound), ("clipboard", clipboard)]:
                    enabled = settings.get(key, "false") == "true"
                    task = tasks.get(key)
                    if task and (task.done() or not enabled):
                        task.cancel()
                        result = await asyncio.gather(task, return_exceptions=True)
                        if diag:
                            print(key, type(result[0]).__name__, flush=True)
                        del tasks[key]
                    if enabled and key not in tasks:
                        tasks[key] = asyncio.create_task(func(rsd))
                if not tasks:
                    return
                i += 1
                if i % 5 == 0:
                    await asyncio.wait_for(rsd.service.ping(), 3)
                    if diag:
                        print(stats, flush=True)
                await asyncio.sleep(1)
        finally:
            for task in tasks.values():
                task.cancel()
            await asyncio.gather(*tasks.values(), return_exceptions=True)


async def supervise():
    while True:
        try:
            settings = read_settings()
            if not any(settings.get(k) == "true" for k in ("audio", "clipboard")):
                return
            await run()
        except Exception as err:
            if diag:
                print(type(err).__name__, flush=True)
        await asyncio.sleep(3)


async def main():
    task = asyncio.create_task(supervise())
    if diag:
        await asyncio.sleep(int(sys.argv[-1]))
        print(stats, flush=True)
    else:
        # The parent closes stdin on exit. A daemon reader also lets the
        # helper finish if the supervisor exits first (both toggles off).
        import threading

        loop = asyncio.get_running_loop()
        closed = asyncio.Event()

        def watch_parent():
            try:
                import os

                os.read(sys.stdin.fileno(), 1)
            finally:
                with contextlib.suppress(RuntimeError):
                    loop.call_soon_threadsafe(closed.set)

        threading.Thread(target=watch_parent, daemon=True).start()
        waiter = asyncio.create_task(closed.wait())
        await asyncio.wait([task, waiter], return_when=asyncio.FIRST_COMPLETED)
        waiter.cancel()
        await asyncio.gather(waiter, return_exceptions=True)
    task.cancel()
    await asyncio.gather(task, return_exceptions=True)


if __name__ == "__main__":
    asyncio.run(main())
