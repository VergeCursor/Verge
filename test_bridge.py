import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import bridge


class SyncSettings(unittest.IsolatedAsyncioTestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.enterContext(patch.object(bridge, "ROOT", self.root))

    async def test_disabled_never_opens_tunnel(self):
        with patch.object(bridge, "run") as run:
            await bridge.supervise()
            (self.root / "ipad.conf").write_text(
                "# audio=true\nclipboard=false\naudio=false\n", encoding="utf-8"
            )
            await bridge.supervise()
            run.assert_not_awaited()

    def test_config_matches_controller(self):
        (self.root / "ipad.conf").write_text(
            " audio = true\nclipboard=false\n", encoding="utf-8-sig"
        )
        self.assertEqual(
            bridge.read_settings(), {"audio": "true", "clipboard": "false"}
        )


class Formats(unittest.TestCase):
    def test_compound_item(self):
        text = "café\r\n第二"
        html = "<strong>café</strong>".encode()
        raw = {
            bridge.clip.CF_UNICODETEXT: text,
            bridge.HTML: bridge.win_html(html),
            bridge.RTF: b"{rtf}\0",
            bridge.PNG: b"png",
        }
        item, _ = bridge.ipad_item(raw)
        values = item["data"]
        self.assertEqual(
            values["public.utf8-plain-text"]["data"].decode(), text.replace("\r", "")
        )
        self.assertEqual(values["public.html"]["data"], html)
        self.assertEqual(values["public.rtf"]["data"], b"{rtf}")
        self.assertEqual(values["public.png"]["data"], b"png")

    def test_rich_only(self):
        item, _ = bridge.ipad_item({bridge.HTML: bridge.win_html(b"<b>test</b>")})
        self.assertEqual(item["types"], ["public.html"])
        self.assertIsNone(bridge.ipad_item({bridge.HTML: b"bad offsets"}))

    def test_web_urls_only(self):
        url = "https://example.org/test"
        item, _ = bridge.ipad_item({bridge.URL: (url + "\0").encode("utf-16-le")})
        self.assertIn("public.url", item["types"])
        self.assertEqual(item["data"]["public.utf8-plain-text"]["data"].decode(), url)
        self.assertIsNone(bridge.ipad_item({bridge.URL: "file:///private"}))


class Lifecycle(unittest.TestCase):
    def test_disabled_helper_exits_with_parent_still_alive(self):
        import subprocess
        import sys

        with tempfile.TemporaryDirectory() as empty:
            script = (
                "import asyncio, bridge, sys; "
                "bridge.ROOT = bridge.Path(sys.argv[1]); "
                "asyncio.run(bridge.main())"
            )
            with subprocess.Popen(
                [sys.executable, "-B", "-c", script, empty],
                stdin=subprocess.PIPE,
            ) as child:
                try:
                    self.assertEqual(child.wait(timeout=25), 0)
                finally:
                    if child.poll() is None:
                        child.kill()
