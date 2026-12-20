"""A proxy in front of the app under test, whose failures a test picks by writing a mode file.

    python3 failing_proxy.py <port> <mode file> <app address>

Modes: ok, hang (no answer until the mode changes), drop (closes at once), down (502 like a proxy
whose app is not running), slow (pages take 6 s, other requests do not), slowsave (changes
answer after 0.6 s and never reach the app; logged to <mode file>.log), signin (redirects to a
login page, as a proxy that asks for a login does), busy (pages take 6 s and the app's question
whether the server is there takes 3 s, as on a phone whose connection is full; the rest answers)."""
import sys, time, urllib.request, urllib.error
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler
PORT, MODE, TARGET = int(sys.argv[1]), sys.argv[2], sys.argv[3]
HOP = {"connection", "keep-alive", "transfer-encoding", "content-length", "content-encoding"}

class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def log_message(self, *a): pass
    def handle_one(self, body=None):
        mode = open(MODE).read().strip()
        if mode == "hang":
            # Hold the connection until the test moves on, then let it go without an answer.
            while open(MODE).read().strip() == "hang": time.sleep(0.2)
            self.close_connection = True; return
        if mode == "drop":
            self.close_connection = True; return
        if mode == "slowsave" and self.command == "POST":
            # Progress and other changes answer late and never reach the real server.
            time.sleep(0.6); self.send_response(204); self.send_header("Content-Length", "0"); self.end_headers()
            open(MODE + ".log", "a").write(f"{time.time()} {self.path}\n"); return
        if mode == "signin":
            self.send_response(302); self.send_header("Location", "/login?rd=" + self.path); self.send_header("Content-Length", "0"); self.end_headers(); return
        if mode == "down":
            data = b"<h1>502 Bad Gateway</h1>"
            self.send_response(502); self.send_header("Content-Type", "text/html"); self.send_header("Content-Length", str(len(data))); self.end_headers(); self.wfile.write(data); return
        if mode == "slow" and "text/html" in self.headers.get("Accept", ""):  # slow pages, healthy server
            time.sleep(6)
        if mode == "busy":
            time.sleep(3 if self.path.endswith("/healthz") else 6 if "text/html" in self.headers.get("Accept", "") else 0)
        headers = {k: v for k, v in self.headers.items() if k.lower() not in HOP | {"host", "accept-encoding"}}
        request = urllib.request.Request(TARGET + self.path, body, headers, method=self.command)
        try:
            reply = urllib.request.urlopen(request, timeout=90)
        except urllib.error.HTTPError as error:
            reply = error
        data = reply.read()
        self.send_response(reply.status if hasattr(reply, "status") else reply.code)
        for k, v in reply.headers.items():
            if k.lower() not in HOP: self.send_header(k, v)
        self.send_header("Content-Length", str(len(data))); self.end_headers(); self.wfile.write(data)
    def do_GET(self): self.handle_one()
    def do_POST(self): self.handle_one(self.rfile.read(int(self.headers.get("Content-Length", 0))))

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *a): return None
urllib.request.install_opener(urllib.request.build_opener(NoRedirect))
ThreadingHTTPServer(("127.0.0.1", PORT), Handler).serve_forever()
