#!/usr/bin/env python3
"""Pass the game's Discord Rich Presence on to Discord on Linux.

The runtime speaks to Discord through the Windows pipe \\\\.\\pipe\\discord-ipc-N,
which Proton does not connect to the Linux client's socket. Unless
LARP_DISCORD=0, run.sh points the runtime at a status file instead
(LARP_DISCORD_STATUS) and starts this helper, which:

- connects to Discord's socket (the native, Flatpak or Snap client, or
  Vesktop), retrying while Discord is closed;
- shows "Playing <application name>" with the session timer and the Download
  button as soon as the game starts;
- sends each activity the runtime writes to the status file, at most one every
  15 seconds as Discord asks;
- exits when the process given in --parent is gone, which clears the presence.

Started automatically by run.sh during play.
"""
import argparse
import json
import os
import select
import socket
import struct
import sys
import time

OP_HANDSHAKE, OP_FRAME, OP_CLOSE, OP_PING, OP_PONG = range(5)
MIN_UPDATE = 15.0
POLL = 1.0
RETRY = 15.0
DOWNLOAD = {"label": "Download", "url": "https://github.com/ayozetr/smirnoff-vICE"}


def socket_paths(env=os.environ):
    """Where Discord clients listen, in the order to try."""
    bases = []
    runtime = env.get("XDG_RUNTIME_DIR")
    if runtime:
        bases += [
            runtime,
            os.path.join(runtime, "app", "com.discordapp.Discord"),
            os.path.join(runtime, "app", "com.discordapp.DiscordCanary"),
            os.path.join(runtime, ".flatpak", "dev.vencord.Vesktop", "xdg-run"),
            os.path.join(runtime, "snap.discord"),
        ]
    for key in ("TMPDIR", "TMP", "TEMP"):
        if env.get(key):
            bases.append(env[key])
    bases.append("/tmp")
    seen, paths = set(), []
    for base in bases:
        for i in range(10):
            path = os.path.join(base, f"discord-ipc-{i}")
            if path not in seen:
                seen.add(path)
                paths.append(path)
    return paths


def encode(op, payload):
    body = json.dumps(payload, separators=(",", ":")).encode()
    return struct.pack("<II", op, len(body)) + body


def read_frame(sock):
    header = recv_exact(sock, 8)
    op, length = struct.unpack("<II", header)
    if length > 1 << 20:
        raise OSError("oversized frame")
    return op, recv_exact(sock, length)


def recv_exact(sock, size):
    data = b""
    while len(data) < size:
        chunk = sock.recv(size - len(data))
        if not chunk:
            raise OSError("Discord closed the connection")
        data += chunk
    return data


def connect(client_id, env=os.environ):
    for path in socket_paths(env):
        try:
            sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            sock.settimeout(5)
            sock.connect(path)
        except OSError:
            continue
        try:
            sock.sendall(encode(OP_HANDSHAKE, {"v": 1, "client_id": client_id}))
            op, _ = read_frame(sock)
            if op == OP_CLOSE:
                raise OSError("handshake refused")
            sock.settimeout(None)
            return sock
        except OSError:
            sock.close()
    return None


def base_activity(start):
    return {"type": 0, "timestamps": {"start": start}, "buttons": [DOWNLOAD]}


def read_status(path, start):
    """The runtime's activity, or the base one while there is none yet."""
    try:
        with open(path, encoding="utf-8") as f:
            activity = json.load(f)
    except (OSError, ValueError):
        return base_activity(start)
    if not isinstance(activity, dict):
        return base_activity(start)
    activity.setdefault("timestamps", {"start": start})
    activity.setdefault("buttons", [DOWNLOAD])
    return activity


def drain(sock):
    """Answers pings; raises when Discord closes the connection."""
    while select.select([sock], [], [], 0)[0]:
        op, body = read_frame(sock)
        if op == OP_PING:
            sock.sendall(struct.pack("<II", OP_PONG, len(body)) + body)
        elif op == OP_CLOSE:
            raise OSError("Discord closed the connection")


def alive(pid):
    try:
        with open(f"/proc/{pid}/stat", encoding="ascii", errors="replace") as f:
            state = f.read().rsplit(")", 1)[1].split()[0]
    except (OSError, IndexError):
        return False
    return state not in ("Z", "X")


def run(args):
    start = int(time.time())
    nonce = 0
    sock, next_try = None, 0.0
    shown, sent_at = None, 0.0
    while alive(args.parent):
        now = time.monotonic()
        if sock is None and now >= next_try:
            sock = connect(args.client_id)
            next_try = now + RETRY
            shown = None
        if sock is not None:
            try:
                drain(sock)
                activity = read_status(args.status, start)
                if activity != shown and now - sent_at >= MIN_UPDATE:
                    nonce += 1
                    sock.sendall(encode(OP_FRAME, {
                        "cmd": "SET_ACTIVITY",
                        "args": {"pid": os.getpid(), "activity": activity},
                        "nonce": f"svice-{nonce}",
                    }))
                    shown, sent_at = activity, now
            except OSError:
                sock.close()
                sock = None
        time.sleep(POLL)
    if sock is not None:
        sock.close()


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--parent", type=int, required=True)
    parser.add_argument("--status", required=True)
    parser.add_argument("--client-id", required=True)
    args = parser.parse_args(argv)
    if not args.client_id.isdigit():
        parser.error("--client-id must be a decimal Discord application id")
    # Keep no descriptor run.sh handed down (see fullscreen.py).
    for fd in os.listdir("/proc/self/fd"):
        if fd.isdigit() and int(fd) > 2:
            try:
                os.close(int(fd))
            except OSError:
                pass
    try:
        run(args)
    except KeyboardInterrupt:
        pass
    return 0


if __name__ == "__main__":
    sys.exit(main())
