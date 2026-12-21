"""Tests for linux/discord_presence.py against a stand-in Discord socket."""
import importlib.util
import json
import os
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from pathlib import Path

HELPER = Path(__file__).resolve().parent.parent / "discord_presence.py"
spec = importlib.util.spec_from_file_location("discord_presence", HELPER)
presence = importlib.util.module_from_spec(spec)
spec.loader.exec_module(presence)


def read_frame(conn):
    header = b""
    while len(header) < 8:
        chunk = conn.recv(8 - len(header))
        if not chunk:
            return None
        header += chunk
    op, length = struct.unpack("<II", header)
    body = b""
    while len(body) < length:
        body += conn.recv(length - len(body))
    return op, json.loads(body)


class FakeDiscord(threading.Thread):
    def __init__(self, path):
        super().__init__(daemon=True)
        self.server = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.server.bind(path)
        self.server.listen(1)
        self.frames = []

    def run(self):
        conn, _ = self.server.accept()
        with conn:
            while True:
                frame = read_frame(conn)
                if frame is None:
                    return
                self.frames.append(frame)
                if frame[0] == presence.OP_HANDSHAKE:
                    body = json.dumps({"cmd": "DISPATCH", "evt": "READY"}).encode()
                    conn.sendall(struct.pack("<II", 1, len(body)) + body)


class DiscordPresenceTests(unittest.TestCase):
    def test_socket_paths_cover_native_flatpak_and_snap(self):
        paths = presence.socket_paths({"XDG_RUNTIME_DIR": "/run/user/1000"})
        self.assertEqual(paths[0], "/run/user/1000/discord-ipc-0")
        self.assertIn("/run/user/1000/app/com.discordapp.Discord/discord-ipc-0", paths)
        self.assertIn("/run/user/1000/snap.discord/discord-ipc-9", paths)
        self.assertIn("/tmp/discord-ipc-0", paths)
        self.assertEqual(len(paths), len(set(paths)))

    def test_status_falls_back_to_the_base_activity(self):
        with tempfile.TemporaryDirectory() as tmp:
            status = Path(tmp, "status.json")
            base = presence.read_status(status, 100)
            self.assertEqual(base["timestamps"], {"start": 100})
            self.assertEqual(base["buttons"], [presence.DOWNLOAD])
            status.write_text('{"type":0,"details":"Driving a Primo","timestamps":{"start":90}}')
            read = presence.read_status(status, 100)
            self.assertEqual(read["details"], "Driving a Primo")
            self.assertEqual(read["timestamps"], {"start": 90})
            self.assertEqual(read["buttons"], [presence.DOWNLOAD])
            status.write_text("{half")
            self.assertEqual(presence.read_status(status, 100), base)

    def test_the_helper_shows_the_game_and_exits_with_its_parent(self):
        with tempfile.TemporaryDirectory() as tmp:
            fake = FakeDiscord(os.path.join(tmp, "discord-ipc-0"))
            fake.start()
            status = Path(tmp, "status.json")
            status.write_text('{"type":0,"details":"Exploring Leonida on foot","state":"Jason · 30 FPS"}')
            parent = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(3)"])
            env = dict(os.environ, XDG_RUNTIME_DIR=tmp)
            helper = subprocess.Popen(
                [sys.executable, "-B", str(HELPER), "--parent", str(parent.pid),
                 "--status", str(status), "--client-id", "1584542792342962239"],
                env=env,
            )
            try:
                self.assertEqual(helper.wait(timeout=15), 0)
            finally:
                parent.wait()
                helper.kill()
            fake.join(timeout=5)
            ops = [op for op, _ in fake.frames]
            self.assertEqual(ops[:2], [presence.OP_HANDSHAKE, presence.OP_FRAME])
            self.assertEqual(fake.frames[0][1]["client_id"], "1584542792342962239")
            command = fake.frames[1][1]
            self.assertEqual(command["cmd"], "SET_ACTIVITY")
            activity = command["args"]["activity"]
            self.assertEqual(activity["details"], "Exploring Leonida on foot")
            self.assertEqual(activity["state"], "Jason · 30 FPS")
            self.assertEqual(activity["buttons"][0]["url"], "https://github.com/ayozetr/smirnoff-vICE")

    def test_the_client_id_must_be_decimal(self):
        result = subprocess.run(
            [sys.executable, "-B", str(HELPER), "--parent", "1", "--status", "x", "--client-id", "abc"],
            capture_output=True,
        )
        self.assertEqual(result.returncode, 2)


if __name__ == "__main__":
    unittest.main()
