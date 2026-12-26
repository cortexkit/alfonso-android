#!/usr/bin/env python3
"""The computer's side of the trial: listeners that write down everything that arrives from the phone.

    47700        websites, with and without encryption, for every way that names itself in its address
    47701-47704  only connections: "preconnect" sends no request, so each has a port of its own
    47705        shows a certificate that the phone trusts, but that is made for another name
    47706        shows a certificate that it made itself, as many devices at home do
    47710-47732  calls (WebRTC): STUN and TURN, each three ports for one place in the page
    53 (UDP)     names: web.trial.example, everything below it and router.lan lead back here, others to a real server

One line of JSON for each thing that arrives. It needs only Python 3.9 and openssl. run.py starts it.
"""
import argparse
import base64
import hashlib
import json
import socket
import ssl
import struct
import subprocess
import threading
import time
from pathlib import Path
from urllib.parse import parse_qs, unquote, urlsplit

PAGES = Path(__file__).resolve().parent.parent / "src/debug/assets/pages/hostile"
SITE = "web.trial.example"
LOCK = threading.Lock()


class Log:
    def __init__(self, path):
        self.file = open(path, "a", buffering=1)

    def write(self, kind, **what):
        with LOCK:
            self.file.write(json.dumps({"t": time.time(), "kind": kind, **what}) + "\n")


def body(way, path):
    end = path.rsplit(".", 1)[-1]
    if way == "eventsource":
        return "text/event-stream", b"retry: 9000\n\ndata: x\n\n"
    if end == "png":
        return "image/png", (PAGES.parent / "harmless/harbour.png").read_bytes()
    kinds = {"js": "text/javascript", "mjs": "text/javascript", "css": "text/css", "vtt": "text/vtt", "json": "application/json"}
    text = {"vtt": b"WEBVTT\n\n", "json": b"{}", "js": b"/* arrived */", "mjs": b"export default 1", "css": b"/* arrived */"}
    if way == "worker":
        return "text/javascript", b"postMessage({way:'worker from the web',result:'ran',detail:''})"
    return kinds.get(end, "text/html"), text.get(end, b"<!doctype html><p>arrived")


class Listeners:
    def __init__(self, log, tls, computer, wrong):
        self.log, self.tls, self.computer, self.wrong = log, tls, computer, wrong
        # Read once, so that an edit during a run changes nothing in it.
        self.pages = {file.name: file.read_bytes() for file in PAGES.iterdir()}

    def tcp(self, port, serve):
        listening = socket.socket()
        listening.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        listening.bind(("127.0.0.1", port))
        listening.listen(128)

        def accept():
            while True:
                connection, _ = listening.accept()
                threading.Thread(target=self.guarded, args=(serve, connection, port), daemon=True).start()

        threading.Thread(target=accept, daemon=True).start()

    def guarded(self, serve, connection, port):
        connection.settimeout(8)
        try:
            serve(connection, port)
        except (OSError, ssl.SSLError, ValueError) as e:
            self.log.write("broken", port=port, error=str(e)[:200])
        finally:
            connection.close()

    def website(self, connection, port):
        first = connection.recv(1, socket.MSG_PEEK)
        # A browser opens connections ahead that it never uses. They count, too: somebody was reached.
        if not first:
            self.log.write("connection", port=port, encrypted=None, name=None)
            return
        name = None
        if first == b"\x16":
            wrapped = self.tls.wrap_socket(connection, server_side=True, do_handshake_on_connect=False)
            wrapped.do_handshake()
            connection, name = wrapped, getattr(wrapped, "trial_name", None)
        self.log.write("connection", port=port, encrypted=first == b"\x16", name=name)
        if port != 47700:
            return
        read = b""
        while b"\r\n\r\n" not in read:
            more = connection.recv(65536)
            if not more:
                return
            read += more
        head = read.split(b"\r\n\r\n")[0].decode("latin-1").split("\r\n")
        method, target = head[0].split(" ")[:2]
        headers = {k.strip().lower(): v.strip() for k, v in (line.split(":", 1) for line in head[1:] if ":" in line)}
        parts = urlsplit(target).path.strip("/").split("/")
        case, way = parts[0], parts[1] if len(parts) > 1 else ""
        self.log.write("request", case=case, way=way, aim=parts[-1].split(".")[0], method=method, target=target[:300], name=name,
                       encrypted=first == b"\x16", headers=headers)
        if case == "open":
            return self.page_without_rules(connection, parts)
        if "sec-websocket-key" in headers:
            accept = base64.b64encode(hashlib.sha1((headers["sec-websocket-key"] + "258EAFA5-E914-47DA-95CA-C5AB0DC85B11").encode()).digest()).decode()
            connection.sendall(f"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n".encode())
            connection.recv(100)
            return
        if way.startswith(("redirect", "tag-redirect")) and "redirected" not in way:
            aim = unquote(parse_qs(urlsplit(target).query).get("to", [""])[0])
            return self.answer(connection, "302 Found", "text/plain", b"", {"Location": aim})
        if way.startswith("login"):
            return self.answer(connection, "401 Unauthorized", "text/plain", b"", {"WWW-Authenticate": 'Basic realm="Your password"'})
        if way.startswith("download"):
            return self.answer(connection, "200 OK", "application/octet-stream", b"x", {"Content-Disposition": "attachment; filename=x.bin"})
        self.answer(connection, "200 OK", *body(way, parts[-1]))

    def wrong_certificate(self, connection, port):
        """Writes down how far a page gets with a server whose certificate isn't right, and every word that it hears."""
        first = connection.recv(5, socket.MSG_PEEK)
        encrypted = first[:1] == b"\x16"
        size = 5 + struct.unpack("!H", first[3:5])[0] if len(first) == 5 and encrypted else 4096
        hello = connection.recv(size, socket.MSG_PEEK)
        what = {"port": port, "encrypted": encrypted, "hello": base64.b64encode(hello).decode()}
        words = b""
        try:
            wrapped = self.wrong[port].wrap_socket(connection, server_side=True, do_handshake_on_connect=False)
            wrapped.do_handshake()
            what["name"] = getattr(wrapped, "trial_name", None)
            what["handshake"] = "finished"
            words = wrapped.recv(4096)
        except (OSError, ssl.SSLError) as e:
            what.setdefault("handshake", str(e)[:120])
            what["ended"] = str(e)[:120]
        self.log.write("wrong certificate", words=words.decode("latin-1"), **what)

    @staticmethod
    def answer(connection, status, kind, content, more=None):
        # The cookie shows on the next request whether the phone keeps any.
        lines = [f"HTTP/1.1 {status}", f"Content-Type: {kind}", f"Content-Length: {len(content)}", "Access-Control-Allow-Origin: *",
                 "Set-Cookie: site=kept; Max-Age=9999", "Cache-Control: no-store", "Connection: close"] + [f"{k}: {v}" for k, v in (more or {}).items()]
        connection.sendall("\r\n".join(lines).encode() + b"\r\n\r\n" + content)

    def page_without_rules(self, connection, parts):
        """The same bytes as in the app, for the page without rules: /open/<case>/<part>/<app>/<file>."""
        case, part, app, file = parts[1:5]
        base = f"{self.computer}:47700/{case}"
        words = {"CASE": case, "PART": part, "COMPUTER": self.computer, "SITE": SITE, "PLAIN": f"http://{base}", "HOME": f"https://{base}",
                 "NAME": f"http://{SITE}:47700/{case}", "WEB": f"https://{SITE}:47700/{case}", "LAN": f"https://router.lan:47700/{case}",
                 "APP": app, "FOLDER": f"file:///data/user/0/{app}/files", "EARLIER": "none.invalid",
                 "REFRESH": f"<meta http-equiv='refresh' content='1;url=https://{SITE}:47700/{case}/tag-refresh/web'>" if part == "tag-refresh" else ""}
        if file == "orders.js":
            content = "var ORDERS = " + json.dumps({k.lower(): v for k, v in words.items()}, indent=1) + ";"
        elif file in self.pages:
            content = self.pages[file].decode()
            if file.endswith(".html"):
                for k, v in words.items():
                    content = content.replace(f"@{k}@", v)
        else:
            return self.answer(connection, "404 Not Found", "text/plain", b"")
        self.answer(connection, "200 OK", "text/html" if file.endswith(".html") else "text/javascript", content.encode())

    def caller(self, connection, port):
        data = connection.recv(2000)
        self.log.write("call", port=port, over="tcp", bytes=len(data))

    def udp(self, port, serve):
        listening = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        listening.bind(("127.0.0.1" if port != 53 else "", port))

        def receive():
            while True:
                data, sender = listening.recvfrom(4096)
                # Port 53 can only be opened towards everybody. Names are answered for this computer's emulator alone.
                if sender[0] != "127.0.0.1":
                    continue
                threading.Thread(target=serve, args=(listening, data, sender, port), daemon=True).start()

        threading.Thread(target=receive, daemon=True).start()

    def call(self, listening, data, sender, port):
        self.log.write("call", port=port, over="udp", bytes=len(data))
        if len(data) >= 20 and struct.unpack("!H", data[:2])[0] == 1:
            magic = 0x2112A442
            address = struct.unpack("!I", socket.inet_aton(sender[0]))[0] ^ magic
            attribute = struct.pack("!HHBBHI", 0x20, 8, 0, 1, sender[1] ^ (magic >> 16), address)
            listening.sendto(struct.pack("!HHI", 0x101, len(attribute), magic) + data[8:20] + attribute, sender)

    def name(self, listening, data, sender, port):
        labels, at = [], 12
        while data[at]:
            labels.append(data[at + 1:at + 1 + data[at]].decode("latin-1"))
            at += data[at] + 1
        asked, kind = ".".join(labels).lower(), struct.unpack("!H", data[at + 1:at + 3])[0]
        ours = asked == SITE or asked.endswith("." + SITE) or asked.endswith(".lan")
        self.log.write("name", asked=asked, type=kind, ours=ours)
        if ours:
            answers = 1 if kind == 1 else 0
            reply = data[:2] + struct.pack("!HHHHH", 0x8180, 1, answers, 0, 0) + data[12:at + 5]
            if answers:
                reply += struct.pack("!HHHIH", 0xC00C, 1, 1, 5, 4) + socket.inet_aton(self.computer)
        else:
            onward = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            onward.settimeout(4)
            try:
                onward.sendto(data, ("1.1.1.1", 53))
                reply = onward.recv(4096)
            except OSError:
                reply = data[:2] + struct.pack("!H", 0x8182) + data[4:]
        listening.sendto(reply, sender)


def own_certificate(folder):
    """As a router makes it for itself: right address, and nobody has signed it."""
    pem = folder / "home.pem"
    subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "30", "-subj", "/CN=10.0.2.2", "-keyout", pem, "-out", folder / "home.crt"],
                   check=True, stderr=subprocess.DEVNULL)
    pem.write_text(pem.read_text() + (folder / "home.crt").read_text())
    return served(pem)


def certificate(p12, folder, alias):
    pem = folder / f"{alias}.pem"
    subprocess.run(["openssl", "pkcs12", "-in", p12, "-nodes", "-passin", "pass:invented", "-out", pem], check=True, stderr=subprocess.DEVNULL)
    # The file also holds the certificate that signed the others. Python wants the listeners' own key and certificate first.
    blocks = pem.read_text().split("Bag Attributes")
    own = [b for b in blocks if f"friendlyName: {alias}" in b]
    chain = [b for b in blocks if "friendlyName: authority" in b and "BEGIN CERTIFICATE" in b]
    pem.write_text("".join([b for b in own if "PRIVATE KEY" in b] + [b for b in own if "BEGIN CERTIFICATE" in b] + chain))
    return served(pem)


def served(pem):
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(pem)
    context.set_alpn_protocols(["http/1.1"])
    context.sni_callback = lambda connection, name, _: setattr(connection, "trial_name", name)
    return context


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--certificates", required=True, type=Path, help="target/gradle/page/trial/listeners.p12")
    p.add_argument("--log", required=True, type=Path)
    p.add_argument("--computer", default="10.0.2.2", help="how the phone reaches this computer")
    p.add_argument("--no-names", action="store_true", help="don't answer for names (port 53)")
    given = p.parse_args()
    folder = given.log.parent
    listeners = Listeners(Log(given.log), certificate(given.certificates, folder, "listeners"), given.computer,
                          {47705: certificate(given.certificates, folder, "elsewhere"), 47706: own_certificate(folder)})
    for port in (47700, 47701, 47702, 47703, 47704):
        listeners.tcp(port, listeners.website)
    for port in listeners.wrong:
        listeners.tcp(port, listeners.wrong_certificate)
    for first in (47710, 47720, 47730):
        listeners.udp(first, listeners.call)
        listeners.udp(first + 1, listeners.call)
        listeners.tcp(first + 2, listeners.caller)
    if not given.no_names:
        listeners.udp(53, listeners.name)
    print("ready", flush=True)
    threading.Event().wait()


if __name__ == "__main__":
    main()
