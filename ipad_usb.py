"""Select a single paired USB iPad without writing pairing records."""

import re

from pymobiledevice3.lockdown import create_using_usbmux
from pymobiledevice3.remote.tunnel_service import CoreDeviceTunnelProxy
from pymobiledevice3.remote.userspace_tunnel import TunnelProvider
from pymobiledevice3.usbmux import list_devices

MUX = "127.0.0.1:27015"


async def trusted_ipad(expected=None):
    devices = [d for d in await list_devices(usbmux_address=MUX) if d.is_usb]
    if len(devices) != 1:
        raise RuntimeError("Expected one USB device")
    if expected and devices[0].serial != expected:
        raise RuntimeError("Device changed")
    client = await create_using_usbmux(
        serial=devices[0].serial,
        connection_type="USB",
        usbmux_address=MUX,
        autopair=False,
    )
    try:
        values = client.all_values
        if not client.paired or not re.fullmatch(
            r"iPad[0-9]+,[0-9]+", values.get("ProductType", "")
        ):
            raise RuntimeError("Unexpected or unpaired device")
        return client
    except BaseException:
        await client.close()
        raise


async def usb_provider(expected=None):
    client = await trusted_ipad(expected)
    try:
        proxy = await CoreDeviceTunnelProxy.create(client)
        return TunnelProvider(proxy, client)
    except BaseException:
        await client.close()
        raise
