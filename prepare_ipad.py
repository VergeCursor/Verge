"""First-run actions. Only touch a single trusted iPad over USB on a button click."""

import asyncio
import logging
import sys

from packaging.version import Version
from pymobiledevice3.exceptions import AlreadyMountedError, MessageNotSupportedError
from pymobiledevice3.remote.userspace_tunnel import UserspaceRsdTunnel
from pymobiledevice3.services.amfi import AmfiService
from pymobiledevice3.services.mobile_image_mounter import (
    CRYPTEX_IMAGE_MIN_VERSION,
    MobileImageMounterService,
    auto_mount,
    image_type_for_device,
)

from ipad_usb import trusted_ipad, usb_provider

READY, ENABLE, MOUNT, UNSUPPORTED, RETRY, FAILED = 0, 10, 11, 12, 13, 14
STATUS_UNKNOWN = 16


async def prepare(action):
    if action not in ("check", "mount"):
        return FAILED
    device = await trusted_ipad()
    try:
        version = Version(device.product_version)
        if version < Version("17"):
            return UNSUPPORTED
        try:
            async with MobileImageMounterService(device) as mounter:
                enabled = await mounter.query_developer_mode_status()
                if enabled and action == "check":
                    # An image can be mounted without its HID service being ready.
                    # Don't offer a second download just because input failed.
                    try:
                        mounted = await mounter.is_image_mounted(image_type_for_device(device))
                    except MessageNotSupportedError:
                        mounted = False
                    if mounted:
                        return READY
        except MessageNotSupportedError:
            # Revealing the switch is independent of querying its status.
            # Never infer permission to mount from a missing status.
            if action != "check":
                return FAILED
            await AmfiService(device).reveal_developer_mode_option_in_ui()
            return STATUS_UNKNOWN
        if not enabled:
            if action == "check":
                await AmfiService(device).reveal_developer_mode_option_in_ui()
            return ENABLE
        if action != "mount":
            return MOUNT
        if version < CRYPTEX_IMAGE_MIN_VERSION:
            await auto_mount(device, replace=False)
            return READY
        serial = device.udid
    finally:
        await device.close()

    # Newer images require a userspace tunnel. Refuse a mid-setup device swap.
    async def same_device():
        return await usb_provider(expected=serial)

    async with UserspaceRsdTunnel(
        provider_factory=same_device, remotepairing_fallback=False
    ) as rsd:
        await auto_mount(rsd, replace=False)
    return READY


async def run(action):
    try:
        return await asyncio.wait_for(prepare(action), 480 if action == "mount" else 30)
    except AlreadyMountedError:
        return READY
    except Exception:
        return RETRY if action == "check" else FAILED


if __name__ == "__main__":
    logging.disable(logging.CRITICAL)
    sys.exit(asyncio.run(run(sys.argv[1] if len(sys.argv) == 2 else "")))
