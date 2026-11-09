"""Smoke: asyncio."""
import asyncio

async def worker(name, delay):
    await asyncio.sleep(delay)
    return name

async def amain():
    return await asyncio.gather(worker("A", 0.01), worker("B", 0.01))

def main():
    print(asyncio.run(amain()))

if __name__ == "__main__":
    main()
