"""Bounded Java server-list and optional login check for an owned Minecraft server."""

import argparse
import hashlib
import io
import json
import secrets
import socket
import struct
import time
import uuid
import zlib


def varint(value):
    output = bytearray()
    while value >= 128:
        output.append((value & 127) | 128)
        value >>= 7
    output.append(value)
    return bytes(output)


def exact(stream, size):
    data = stream.read(size)
    if len(data) != size:
        raise EOFError("Minecraft closed the packet early")
    return data


def read_varint(stream):
    value = 0
    for shift in range(0, 35, 7):
        byte = exact(stream, 1)[0]
        value |= (byte & 127) << shift
        if byte < 128:
            return value
    raise ValueError("Invalid Minecraft VarInt")


def string(value):
    data = value.encode("utf-8")
    return varint(len(data)) + data


def send(client, payload):
    client.sendall(varint(len(payload)) + payload)


def receive(stream, compressed=False):
    size = read_varint(stream)
    if not 1 <= size <= 256 * 1024:
        raise ValueError("Unexpected Minecraft frame length")
    contents = io.BytesIO(exact(stream, size))
    if compressed:
        plain_size = read_varint(contents)
        if plain_size:
            if plain_size > 256 * 1024:
                raise ValueError("Oversized compressed Minecraft frame")
            decoder = zlib.decompressobj()
            plain = decoder.decompress(contents.read(), plain_size + 1)
            if len(plain) != plain_size or not decoder.eof:
                raise ValueError("Invalid compressed Minecraft frame")
            contents = io.BytesIO(plain)
    return read_varint(contents), contents


def handshake(client, hostname, port, protocol, state):
    send(client, b"\0" + varint(protocol) + string(hostname) + struct.pack("!H", port) + varint(state))


def status(address, port, hostname):
    with socket.create_connection((address, port), timeout=3) as client, client.makefile("rb") as stream:
        handshake(client, hostname, port, 0xFFFFFFFF, 1)
        send(client, b"\0")
        packet, payload = receive(stream)
        if packet != 0:
            raise ValueError("Unexpected server-list response")
        game = json.loads(exact(payload, read_varint(payload)))["version"]

        cookie = secrets.token_bytes(8)
        sent = time.monotonic()
        send(client, b"\x01" + cookie)
        packet, payload = receive(stream)
        if packet != 1 or exact(payload, len(cookie)) != cookie:
            raise ValueError("Invalid Minecraft pong")
        return game, round((time.monotonic() - sent) * 1000, 2)


def confirm_login(address, port, hostname, protocol, username):
    # The login is only for an owned test server configured for offline clients.
    # Close at Login Success, before acknowledging login or entering the world.
    identity = uuid.UUID(bytes=hashlib.md5(("OfflinePlayer:" + username).encode()).digest(), version=3)
    with socket.create_connection((address, port), timeout=3) as client, client.makefile("rb") as stream:
        handshake(client, hostname, port, protocol, 2)
        send(client, b"\0" + string(username) + identity.bytes)
        compressed = False
        for _ in range(4):
            packet, payload = receive(stream, compressed)
            if packet == 3 and not compressed:
                compressed = True
                continue
            if packet != 2:
                raise ValueError(f"Server returned login packet {packet} instead of Login Success")
            exact(payload, 16)
            confirmed = exact(payload, read_varint(payload)).decode()
            if confirmed != username:
                raise ValueError("Server returned a different test identity")
            return
    raise ValueError("Server did not confirm login")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("address")
    parser.add_argument("--port", type=int, default=25565)
    parser.add_argument("--hostname")
    parser.add_argument("--login-as", help="Optional test identity on an owned offline-mode server")
    args = parser.parse_args()
    hostname = args.hostname or args.address
    version, rtt = status(args.address, args.port, hostname)
    result = {"version": version["name"], "protocol": version["protocol"], "pongMs": rtt}
    if args.login_as:
        confirm_login(args.address, args.port, hostname, version["protocol"], args.login_as)
        result["login"] = "accepted"
    print(json.dumps(result))


if __name__ == "__main__":
    main()
