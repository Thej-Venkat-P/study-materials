"""Practice target for the security labs: harmless services that reveal more than they should.

Everything here is made up. There is no real login, no data and no known vulnerability, only talkative banners:
  8080  a web page with a version in its headers and a robots.txt that names a "hidden" page
  2121  a fake file server that announces its name and version
  9000  a fake admin port that nobody remembered to close
"""

import asyncio
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from threading import Thread

PAGES = {
    "/": ("text/html", "<h1>Lakeside Library</h1><p>Opening hours: 9 to 18.</p><!-- build 2.4.1, staging copy -->"),
    "/robots.txt": ("text/plain", "User-agent: *\nDisallow: /staff-notes\n"),
    "/staff-notes": ("text/html", "<p>Old staff page. Reminder: close port 9000 after the migration.</p>"),
}
BANNERS = {
    2121: "220 lakeside-files ExampleFTP 1.0.3 ready\r\n",
    9000: "lakeside-admin console v0.9 (test build)\r\n",
}


class Website(BaseHTTPRequestHandler):
    def version_string(self) -> str:  # becomes the "Server" header
        return "ExampleHTTPd/2.4.1"

    def do_GET(self) -> None:
        kind, body = PAGES.get(self.path, ("text/plain", "not found\n"))
        self.send_response(200 if self.path in PAGES else 404)
        self.send_header("Content-Type", f"{kind}; charset=utf-8")
        self.send_header("Content-Length", str(len(body.encode())))
        self.send_header("X-Powered-By", "ExampleCMS 5.2")
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(body.encode())

    do_HEAD = do_GET  # same headers, no body: "curl -I" works

    def log_message(self, *args) -> None:  # keep the container log quiet
        pass


async def serve_banner(port: int, text: str) -> None:
    async def greet(reader: asyncio.StreamReader, writer: asyncio.StreamWriter) -> None:
        try:
            writer.write(text.encode())
            await writer.drain()
            await asyncio.wait_for(reader.read(256), timeout=5)  # read once, ignore it, hang up
        except (TimeoutError, ConnectionError):
            pass
        finally:
            writer.close()

    server = await asyncio.start_server(greet, "0.0.0.0", port)
    await server.serve_forever()


async def main() -> None:
    Thread(target=ThreadingHTTPServer(("0.0.0.0", 8080), Website).serve_forever, daemon=True).start()
    await asyncio.gather(*(serve_banner(port, text) for port, text in BANNERS.items()))


if __name__ == "__main__":
    asyncio.run(main())
