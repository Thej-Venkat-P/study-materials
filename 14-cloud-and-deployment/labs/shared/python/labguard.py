"""`import labguard` at the top of a lab script: it stops unless every AWS call goes to the stand-in.

The module exists only in the container that `pylab` starts. Anywhere else the import fails,
so the script can't reach a real account by mistake.
"""

import os
from urllib.parse import urlsplit

_host = urlsplit(os.environ.get("AWS_ENDPOINT_URL", "")).hostname or ""
if not (_host in ("127.0.0.1", "localhost") or _host.startswith("lab-")):
    raise SystemExit("labguard: AWS_ENDPOINT_URL doesn't point to a lab. Run this script with: pylab script.py")
if os.environ.get("AWS_ACCESS_KEY_ID") != "test":
    raise SystemExit("labguard: these aren't the made-up keys of the lab. Run this script with: pylab script.py")
