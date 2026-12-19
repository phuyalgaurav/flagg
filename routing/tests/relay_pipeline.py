"""Run against disposable Linux network namespaces and PostgreSQL.

Requires root inside a network-isolated test container with a running PostgreSQL
cluster. Arguments are the checkout root and the directory of built Go binaries.
"""
import base64
import contextlib
import datetime
import hashlib
import json
import os
from pathlib import Path
import secrets
import ssl
import subprocess
import sys
import tempfile
import time
import urllib.request

from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ed25519, rsa
from cryptography.x509.oid import NameOID

NODE = "in-pipeline"
GAME = "counter-strike-2"
PROFILE = "session-pipeline-fixture"
DOMAIN = "flagg-relay-fixture.test"
ENDPOINT = "11.28.1.1:51821"
TARGET = "11.28.0.10"
TARGET_PORT = 27015


def run(*command, **options):
    return subprocess.run(command, check=True, timeout=18, **options)


def output(*command, **options):
    return run(*command, stdout=subprocess.PIPE, text=True, **options).stdout.strip()


def in_ns(namespace, *command):
    return ("ip", "netns", "exec", namespace, *command)


def write_private(path, contents):
    with os.fdopen(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), "wb") as handle:
        handle.write(contents)


def b64(data):
    return base64.b64encode(data).decode("ascii")


def request(url, token=None, data=None, context=None):
    headers = {"Content-Type": "application/json"}
    if token:
        headers["Authorization"] = "Bearer " + token
    body = None if data is None else json.dumps(data).encode("ascii")
    with urllib.request.urlopen(urllib.request.Request(url, data=body, headers=headers),
                                timeout=3, context=context) as response:
        return response.read()


def wait_for(check):
    deadline = time.monotonic() + 8
    while time.monotonic() < deadline:
        try:
            if check():
                return
        except OSError:
            pass
        time.sleep(0.12)
    raise RuntimeError("fixture service did not become ready")


def topology():
    run("ip", "link", "set", "lo", "up")
    for namespace in ("relay", "game"):
        run("ip", "netns", "add", namespace)
        run(*in_ns(namespace, "ip", "link", "set", "lo", "up"))
    run("ip", "link", "add", "access0", "type", "veth", "peer", "name", "ingress0", "netns", "relay")
    run(*in_ns("relay", "ip", "link", "add", "egress0", "type", "veth",
               "peer", "name", "wan0", "netns", "game"))
    for prefix, interface, address in [
        ((), "access0", "11.28.1.2/30"),
        (in_ns("relay"), "ingress0", "11.28.1.1/30"),
        (in_ns("relay"), "egress0", "192.168.90.1/24"),
        (in_ns("game"), "wan0", "192.168.90.2/24"),
    ]:
        run(*prefix, "ip", "addr", "add", address, "dev", interface)
        run(*prefix, "ip", "link", "set", interface, "up")
    run(*in_ns("game", "ip", "addr", "add", TARGET + "/32", "dev", "lo"))
    run(*in_ns("relay", "ip", "route", "add", TARGET + "/32", "via", "192.168.90.2"))
    run(*in_ns("relay", "ip", "link", "add", "wgflag0", "type", "wireguard"))
    run(*in_ns("relay", "ip", "addr", "add", "10.78.0.1/24", "dev", "wgflag0"))


def serve_process(stack, log_path, *command, **options):
    log_file = stack.enter_context(log_path.open("w+"))
    process = subprocess.Popen(command, stdout=log_file, stderr=log_file, **options)

    def terminate():
        process.terminate()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()
        if sys.exc_info()[0]:
            log_file.seek(0)
            print(log_file.read()[-1200:], file=sys.stderr)

    stack.callback(terminate)


def main(root, binaries, fixture, stack):
    if not Path("/.dockerenv").exists() or json.loads(output("ip", "-j", "route", "show", "default")):
        raise RuntimeError("the relay fixture requires an isolated Docker container with --network none")
    topology()
    env = {**os.environ, "FLAGG_DEV": "1", "FLAGG_DEBUG": "1", "FLAGG_ADMIN_HOST": DOMAIN,
           "FLAGG_LEASE_BROKER_TOKEN": secrets.token_urlsafe(32), "FLAGG_ROUTING_ACCESS_TOKEN": secrets.token_urlsafe(32),
           "LAB_RELAY_TOKEN": secrets.token_urlsafe(32), "LAB_PROBE_TOKEN": secrets.token_urlsafe(32),
           "FLAGG_PATH_PROBE_KEY": secrets.token_hex(32), "FLAGG_COMMERCE_ORIGIN": "http://127.0.0.1:8000",
           "POSTGRES_HOST": "127.0.0.1", "POSTGRES_DB": "flagg_broker_fixture", "POSTGRES_USER": "flagg_fixture",
           "POSTGRES_PASSWORD": secrets.token_hex(16), "POSTGRES_SSLMODE": "disable",
           "FLAGG_LEASE_KEY_FILE": str(fixture / "lease.key"), "FLAGG_RELAY_POLICY_DIR": str(fixture)}
    env["ROUTING_DATABASE_URL"] = (
        f"postgresql://flagg_fixture:{env['POSTGRES_PASSWORD']}@127.0.0.1/flagg_route_fixture?sslmode=disable"
    )
    sql = (
        f"CREATE ROLE flagg_fixture LOGIN PASSWORD '{env['POSTGRES_PASSWORD']}';\n"
        "CREATE DATABASE flagg_broker_fixture OWNER flagg_fixture;\n"
        "CREATE DATABASE flagg_route_fixture OWNER flagg_fixture;\n"
    )
    run("runuser", "-u", "postgres", "--", "psql", "-q", "-v", "ON_ERROR_STOP=1", input=sql, text=True)

    relay_key = output("wg", "genkey")
    relay_public = output("wg", "pubkey", input=relay_key + "\n")
    write_private(fixture / "relay.key", (relay_key + "\n").encode("ascii"))
    run(*in_ns("relay", "wg", "set", "wgflag0", "listen-port", "51821",
               "private-key", str(fixture / "relay.key")))
    run(*in_ns("relay", "ip", "link", "set", "wgflag0", "up"))
    authority = ed25519.Ed25519PrivateKey.generate()
    write_private(fixture / "lease.key", b64(authority.private_bytes_raw()).encode("ascii"))
    (fixture / "lease.pub").write_text(b64(authority.public_key().public_bytes_raw()))
    targets = [{"address": TARGET, "protocol": "udp", "port": TARGET_PORT}]
    policy = json.dumps({
        "node": NODE, "wireGuardInterface": "wgflag0", "egressInterface": "egress0", "pool": "10.78.0.0/24",
        "authorityKey": b64(authority.public_key().public_bytes_raw()), "policyRevision": "fixture",
        "profiles": {PROFILE: targets}, "peers": [], "managedPeers": True,
    }).encode("ascii")
    digest = hashlib.sha256(policy).hexdigest()
    (fixture / f"{NODE}.json").write_bytes(policy)
    (fixture / "inventory.json").write_text(json.dumps([{
        "id": NODE, "region": "in", "label": "Isolated relay", "tokenEnv": "LAB_RELAY_TOKEN",
        "probeTokenEnv": "LAB_PROBE_TOKEN", "gamePolicySha256": digest,
        "tunnelEndpoint": ENDPOINT, "tunnelPublicKey": relay_public,
    }]))
    now = datetime.datetime.now(datetime.UTC)
    approval_key = ed25519.Ed25519PrivateKey.generate()
    approval_payload = json.dumps({"version": 1, "revision": "fixture", "approvals": [{
        "gameId": GAME, "platform": "windows", "gameRegion": "in", "relayId": NODE, "profileId": PROFILE,
        "policySha256": digest, "comparableTarget": "owned-fixture", "authorizationRef": "isolated-fixture",
        "qualificationRef": "relay-pipeline", "visibility": "public",
        "notBefore": (now - datetime.timedelta(minutes=1)).isoformat(),
        "expiresAt": (now + datetime.timedelta(hours=1)).isoformat(),
    }]}).encode("ascii")
    pieces = (approval_payload, approval_key.sign(approval_payload))
    (fixture / "approvals").write_bytes(b".".join(base64.urlsafe_b64encode(part).rstrip(b"=") for part in pieces))
    (fixture / "approvals.pub").write_text(b64(approval_key.public_key().public_bytes_raw()))

    # Exercise the real Django edge host gate and TLS validation.
    key = rsa.generate_private_key(65537, 2048)
    subject = x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, DOMAIN)])
    certificate = (
        x509.CertificateBuilder().subject_name(subject).issuer_name(subject).public_key(key.public_key())
        .serial_number(x509.random_serial_number()).not_valid_before(now - datetime.timedelta(minutes=1))
        .not_valid_after(now + datetime.timedelta(hours=1)).add_extension(
            x509.SubjectAlternativeName([x509.DNSName(DOMAIN)]), critical=False
        ).sign(key, hashes.SHA256())
    )
    (fixture / "tls.crt").write_bytes(certificate.public_bytes(serialization.Encoding.PEM))
    write_private(fixture / "tls.key", key.private_bytes(
        serialization.Encoding.PEM, serialization.PrivateFormat.PKCS8, serialization.NoEncryption()
    ))
    with Path("/etc/hosts").open("a") as hosts:
        hosts.write(f"\n127.0.0.1 {DOMAIN}\n")

    control = [str(binaries / "route-control"), "-inventory", str(fixture / "inventory.json"),
               "-game-approvals", str(fixture / "approvals"), "-game-approval-key", str(fixture / "approvals.pub")]
    run(*control, "-migrate", env=env)
    serve_process(stack, fixture / "control.log", *control, "-management", "0.0.0.0:8082", env=env)
    wait_for(lambda: request("http://127.0.0.1:8081/readyz"))
    backend = root / "backend"
    manage = [sys.executable, str(backend / "manage.py")]
    run(*manage, "migrate", "--noinput", "--verbosity=0", env=env, cwd=backend)
    account_id = output(*manage, "shell", "--verbosity=0", "-c",
                        "from platform_api.models import Account; print(Account.objects.create_user('relay-fixture').pk)",
                        env=env, cwd=backend)
    peer = output(str(binaries / "relay-pilot"), "-keygen", "-device-key", str(fixture / "client.key"))
    _, token = output(*manage, "provision_routing_device", account_id, peer, "windows", env=env, cwd=backend).split()
    serve_process(stack, fixture / "backend.log", sys.executable, "-m", "gunicorn", "flagg.wsgi:application",
                  "--bind", "127.0.0.1:8000", env=env, cwd=backend)
    serve_process(stack, fixture / "tls.log", sys.executable, "-m", "gunicorn", "flagg.wsgi:application",
                  "--bind", "127.0.0.1:8443", "--certfile", str(fixture / "tls.crt"),
                  "--keyfile", str(fixture / "tls.key"), env=env, cwd=backend)
    origin = f"https://{DOMAIN}:8443"
    tls = ssl.create_default_context(cafile=str(fixture / "tls.crt"))
    wait_for(lambda: request(origin + "/platform/healthz", context=tls))

    relay = (*in_ns("relay"), str(binaries / "relay-dataplane"), "-policy", str(fixture / f"{NODE}.json"),
             "-state", str(fixture / "state"))
    (fixture / "state").mkdir(mode=0o700)
    run(*relay, "init")
    run(*in_ns("relay", "sysctl", "-qw", "net.ipv4.ip_forward=1"))
    serve_process(stack, fixture / "dataplane.log", *relay, "pull", env={
        **env, "RELAY_TOKEN": env["LAB_RELAY_TOKEN"], "ROUTING_MANAGEMENT_ORIGIN": "http://11.28.1.2:8082",
    })
    serve_process(stack, fixture / "probe.log", *in_ns("game"), str(binaries / "route-probe"),
                  "-listen", f"{TARGET}:{TARGET_PORT}", "serve", env=env)
    management = f"http://127.0.0.1:8082/internal/v1/nodes/{NODE}"
    request(management + "/heartbeat", env["LAB_RELAY_TOKEN"], {})
    request(management + "/forwarding", env["LAB_PROBE_TOKEN"], {"forwardingReady": True, "cleanProbes": 40})
    public = f"http://127.0.0.1:8081/v1/games/{GAME}/routes?platform=windows&gameRegion=in"
    wait_for(lambda: json.loads(request(public))["candidates"])

    subprocess.run([
        str(binaries / "relay-pilot"), "-origin", origin, "-device-key", str(fixture / "client.key"),
        "-authority-key", str(fixture / "lease.pub"), "-game", GAME, "-region", "in",
        "-relay", NODE, "-target", f"{TARGET}:{TARGET_PORT}",
    ], check=True, timeout=40, env={**env, "FLAGG_DEVICE_TOKEN": token, "SSL_CERT_FILE": str(fixture / "tls.crt")})


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="flagg-relay-fixture-") as fixture, contextlib.ExitStack() as stack:
        main(Path(sys.argv[1]), Path(sys.argv[2]), Path(fixture), stack)
