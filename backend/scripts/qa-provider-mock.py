"""Loopback-only QA responses for Siteverify and password range lookups.

The application still executes its normal HTTP verification paths. This process
must never be used as evidence of real Cloudflare or Pwned Passwords behavior.
"""

from datetime import datetime, timezone
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import re
from urllib.parse import parse_qs, urlparse


class Handler(BaseHTTPRequestHandler):
    def log_message(self, format_string, *args):
        # Do not log tokens, passwords, or request bodies.
        pass

    def respond(self, code, body, content_type="application/json"):
        payload = body.encode("utf-8")
        self.send_response(code)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

    def do_GET(self):
        path = urlparse(self.path).path
        if re.fullmatch(r"/range/[A-Fa-f0-9]{5}", path):
            self.respond(200, "", "text/plain")
        elif path == "/health":
            self.respond(200, json.dumps({"qa_mock": True}))
        else:
            self.respond(404, "{}")

    def do_POST(self):
        if urlparse(self.path).path != "/siteverify":
            self.respond(404, "{}")
            return
        try:
            length = int(self.headers.get("Content-Length", "0"))
        except ValueError:
            length = 0
        if length <= 0 or length > 4096:
            self.respond(400, "{}")
            return
        form = parse_qs(self.rfile.read(length).decode("utf-8"), keep_blank_values=True)
        token = form.get("response", [""])[0]
        secret_ok = form.get("secret", [""])[0] == "qa-local-siteverify-secret"
        match = re.fullmatch(r"qa:(register|login|admin_login|forgot_password|reset_password):[A-Za-z0-9-]{8,80}", token)
        success = bool(secret_ok and match)
        result = {
            "success": success,
            "hostname": "127.0.0.1",
            "action": match.group(1) if match else None,
            "challenge_ts": datetime.now(timezone.utc).isoformat(),
        }
        self.respond(200, json.dumps(result))


if __name__ == "__main__":
    ThreadingHTTPServer(("127.0.0.1", 8002), Handler).serve_forever()
