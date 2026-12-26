"""Pass connections on port 3000 to Juice Shop, which sits on the isolated network and can't publish a port itself."""

import asyncio

SHOP = ("juice-shop", 3000)


async def copy(reader, writer):
    """Copy bytes in one direction until the sender is done."""
    try:
        while data := await reader.read(65536):
            writer.write(data)
            await writer.drain()
        writer.write_eof()
    except OSError:
        writer.close()


async def handle(reader, writer):
    """Connect one browser connection with one connection to the shop."""
    try:
        shop_reader, shop_writer = await asyncio.open_connection(*SHOP)
    except OSError:  # the shop is still starting
        writer.close()
        return
    await asyncio.gather(copy(reader, shop_writer), copy(shop_reader, writer))
    shop_writer.close()
    writer.close()


async def main():
    """Listen until the container stops."""
    server = await asyncio.start_server(handle, "0.0.0.0", 3000)
    async with server:
        await server.serve_forever()


asyncio.run(main())
