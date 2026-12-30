"""Exercise setup with synthetic devices. No Apple services or network needed."""

import unittest
from unittest.mock import AsyncMock, MagicMock, patch

import prepare_ipad as setup


class Preparation(unittest.IsolatedAsyncioTestCase):
    def setUp(self):
        self.device = MagicMock(product_version="18.0", udid="synthetic")
        self.device.close = AsyncMock()
        self.connect = self.enterContext(
            patch.object(setup, "trusted_ipad", return_value=self.device)
        )
        self.mount = self.enterContext(patch.object(setup, "auto_mount"))
        self.amfi = self.enterContext(patch.object(setup, "AmfiService")).return_value
        self.amfi.reveal_developer_mode_option_in_ui = AsyncMock()
        mounter = self.enterContext(patch.object(setup, "MobileImageMounterService"))
        self.mode = (
            mounter.return_value.__aenter__.return_value.query_developer_mode_status
        )
        self.mode.return_value = True
        self.mounted = mounter.return_value.__aenter__.return_value.is_image_mounted
        self.mounted.return_value = False

    async def test_mounted_image_rechecks_input_without_another_download(self):
        self.device.product_version = "27.2"
        self.mounted.return_value = True
        self.assertEqual(await setup.run("check"), setup.READY)
        self.mount.assert_not_awaited()
        self.device.close.assert_awaited_once()

    async def test_check_never_downloads(self):
        self.assertEqual(await setup.prepare("check"), setup.MOUNT)
        self.mount.assert_not_awaited()
        self.device.close.assert_awaited_once()

    async def test_disabled_mode_only_reveals_switch(self):
        self.mode.return_value = False
        self.assertEqual(await setup.prepare("check"), setup.ENABLE)
        self.amfi.reveal_developer_mode_option_in_ui.assert_awaited_once()
        self.assertEqual(await setup.prepare("mount"), setup.ENABLE)
        self.mount.assert_not_awaited()

    async def test_missing_status_still_allows_reveal_but_never_mounts(self):
        self.mode.side_effect = setup.MessageNotSupportedError("QueryDeveloperModeStatus", {})
        self.assertEqual(await setup.run("check"), setup.STATUS_UNKNOWN)
        self.assertEqual(await setup.run("mount"), setup.FAILED)
        self.amfi.reveal_developer_mode_option_in_ui.assert_awaited_once()
        self.mount.assert_not_awaited()

    async def test_mount_preserves_existing_image(self):
        self.mount.side_effect = setup.AlreadyMountedError()
        self.assertEqual(await setup.run("mount"), setup.READY)
        self.mount.assert_awaited_once_with(self.device, replace=False)
        self.device.close.assert_awaited_once()

    async def test_tunnel_stays_bound_to_device(self):
        self.device.product_version = "27.2"
        with (
            patch.object(setup, "UserspaceRsdTunnel") as tunnel,
            patch.object(setup, "usb_provider") as provider,
        ):
            self.assertEqual(await setup.prepare("mount"), setup.READY)
            args = tunnel.call_args.kwargs
            self.assertFalse(args["remotepairing_fallback"])
            await args["provider_factory"]()
            provider.assert_awaited_once_with(expected="synthetic")
            self.mount.assert_awaited_once_with(
                tunnel.return_value.__aenter__.return_value, replace=False
            )

    async def test_no_action_on_unsupported_device(self):
        self.device.product_version = "16.6"
        self.assertEqual(await setup.prepare("mount"), setup.UNSUPPORTED)
        self.mount.assert_not_awaited()
        self.device.close.assert_awaited_once()
