"""Run against disposable Linux network namespaces and PostgreSQL.

Requires root inside a network-isolated test container with a running PostgreSQL
cluster. Arguments are the checkout root and the directory of built Go binaries.
"""
import base64
import contextlib
import copy
from dataclasses import dataclass
import datetime
import hashlib
import json
import os
from pathlib import Path
import secrets
import selectors
import ssl
import statistics
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
import uuid

from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ed25519, rsa
from cryptography.x509.oid import NameOID

NODE = "in-pipeline"
GAME = "counter-strike-2"
PROFILE = "session-pipeline-fixture"
DOMAIN = "flagg-relay-fixture.test"
TARGET = "11.28.0.10"
TARGET_PORT = 27015
COMPARISON_PORT = 27115
COMPARISON_PROFILE = "comparison-fixture"


@dataclass(frozen=True)
class RelayFixture:
    node: str
    region: str
    label: str
    namespace: str
    access_link: str
    client_ip: str
    listen_ip: str
    egress_ip: str
    game_ip: str
    game_link: str
    pool: str
    gateway: str
    token_env: str
    probe_env: str


PRIMARY = RelayFixture(
    NODE, "in", "Isolated relay", "relay", "access0", "11.28.1.2", "11.28.1.1",
    "11.28.90.1", "11.28.90.2", "wan0", "10.78.0.0/24", "10.78.0.1",
    "LAB_RELAY_TOKEN", "LAB_PROBE_TOKEN",
)
SECONDARY = RelayFixture(
    "sg-pipeline", "sg", "Alternate relay", "alternate", "access1", "11.28.3.2", "11.28.3.1",
    "11.28.91.1", "11.28.91.2", "wan2", "10.79.0.0/24", "10.79.0.1",
    "LAB_SECONDARY_TOKEN", "LAB_SECONDARY_PROBE",
)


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


def topology(relays, comparison_enabled):
    run("ip", "link", "set", "lo", "up")
    for namespace in ["game", *(relay.namespace for relay in relays)]:
        run("ip", "netns", "add", namespace)
        run(*in_ns(namespace, "ip", "link", "set", "lo", "up"))
    run(*in_ns("game", "ip", "addr", "add", TARGET + "/32", "dev", "lo"))
    for relay in relays:
        run("ip", "link", "add", relay.access_link, "type", "veth", "peer", "name", "ingress0",
            "netns", relay.namespace)
        run(*in_ns(relay.namespace, "ip", "link", "add", "egress0", "type", "veth",
                   "peer", "name", relay.game_link, "netns", "game"))
        for prefix, interface, address in [
            ((), relay.access_link, f"{relay.client_ip}/30"),
            (in_ns(relay.namespace), "ingress0", f"{relay.listen_ip}/30"),
            (in_ns(relay.namespace), "egress0", f"{relay.egress_ip}/24"),
            (in_ns("game"), relay.game_link, f"{relay.game_ip}/24"),
        ]:
            run(*prefix, "ip", "addr", "add", address, "dev", interface)
            run(*prefix, "ip", "link", "set", interface, "up")
        run(*in_ns(relay.namespace, "ip", "route", "add", TARGET + "/32", "via", relay.game_ip))
        run(*in_ns(relay.namespace, "ip", "link", "add", "wgflag0", "type", "wireguard"))
        run(*in_ns(relay.namespace, "ip", "addr", "add", f"{relay.gateway}/24", "dev", "wgflag0"))
    if comparison_enabled:
        run("ip", "link", "add", "direct0", "type", "veth", "peer", "name", "wan1", "netns", "game")
        for prefix, interface, address in [
            ((), "direct0", "11.28.2.1/30"),
            (in_ns("game"), "wan1", "11.28.2.2/30"),
        ]:
            run(*prefix, "ip", "addr", "add", address, "dev", interface)
            run(*prefix, "ip", "link", "set", interface, "up")
        run("ip", "route", "add", TARGET + "/32", "via", "11.28.2.2")
        run("tc", "qdisc", "add", "dev", "direct0", "root", "netem", "delay", "35ms")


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
    legacy = os.environ.get("FLAGG_TEST_LEGACY_RELAY_INVENTORY") == "1"
    relays = (PRIMARY,) if legacy else (PRIMARY, SECONDARY)
    topology(relays, not legacy)
    env = {**os.environ, "FLAGG_DEV": "1", "FLAGG_DEBUG": "1", "FLAGG_ADMIN_HOST": DOMAIN,
           "FLAGG_LEASE_BROKER_TOKEN": secrets.token_urlsafe(32), "FLAGG_ROUTING_ACCESS_TOKEN": secrets.token_urlsafe(32),
           "FLAGG_PATH_PROBE_KEY": secrets.token_hex(32), "FLAGG_COMMERCE_ORIGIN": "http://127.0.0.1:8000",
           "POSTGRES_HOST": "127.0.0.1", "POSTGRES_DB": "flagg_broker_fixture", "POSTGRES_USER": "flagg_fixture",
           "POSTGRES_PASSWORD": secrets.token_hex(16), "POSTGRES_SSLMODE": "disable",
           "FLAGG_LEASE_KEY_FILE": str(fixture / "lease.key"), "FLAGG_RELAY_POLICY_DIR": str(fixture)}
    for relay in relays:
        env[relay.token_env], env[relay.probe_env] = secrets.token_urlsafe(32), secrets.token_urlsafe(32)
    if not legacy:
        env["FLAGG_COMPARISON_PROBE_KEY"] = secrets.token_hex(32)
    env["ROUTING_DATABASE_URL"] = (
        f"postgresql://flagg_fixture:{env['POSTGRES_PASSWORD']}@127.0.0.1/flagg_route_fixture?sslmode=disable"
    )
    sql = (
        f"CREATE ROLE flagg_fixture LOGIN PASSWORD '{env['POSTGRES_PASSWORD']}';\n"
        "CREATE DATABASE flagg_broker_fixture OWNER flagg_fixture;\n"
        "CREATE DATABASE flagg_route_fixture OWNER flagg_fixture;\n"
    )
    run("runuser", "-u", "postgres", "--", "psql", "-q", "-v", "ON_ERROR_STOP=1", input=sql, text=True)

    authority = ed25519.Ed25519PrivateKey.generate()
    write_private(fixture / "lease.key", b64(authority.private_bytes_raw()).encode("ascii"))
    (fixture / "lease.pub").write_text(b64(authority.public_key().public_bytes_raw()))
    now = datetime.datetime.now(datetime.UTC)
    inventory_rows, approvals = [], []
    for relay in relays:
        relay_key = output("wg", "genkey")
        relay_public = output("wg", "pubkey", input=relay_key + "\n")
        key_path = fixture / f"{relay.node}.key"
        write_private(key_path, (relay_key + "\n").encode("ascii"))
        run(*in_ns(relay.namespace, "wg", "set", "wgflag0", "listen-port", "51821",
                   "private-key", str(key_path)))
        run(*in_ns(relay.namespace, "ip", "link", "set", "wgflag0", "up"))
        policy = json.dumps({
            "node": relay.node, "wireGuardInterface": "wgflag0", "egressInterface": "egress0", "pool": relay.pool,
            "authorityKey": b64(authority.public_key().public_bytes_raw()), "policyRevision": "fixture",
            "profiles": {
                PROFILE: [{"address": TARGET, "protocol": "udp", "port": TARGET_PORT}],
                COMPARISON_PROFILE: [{"address": TARGET, "protocol": "udp", "port": COMPARISON_PORT}],
            },
            "peers": [], "managedPeers": True,
        }).encode("ascii")
        digest = hashlib.sha256(policy).hexdigest()
        (fixture / f"{relay.node}.json").write_bytes(policy)
        inventory_rows.append({
            "id": relay.node, "region": relay.region, "label": relay.label, "tokenEnv": relay.token_env,
            "probeTokenEnv": relay.probe_env, "gamePolicySha256": digest,
            "tunnelEndpoint": f"{relay.listen_ip}:51821", "tunnelPublicKey": relay_public, "probeEgress": relay.egress_ip,
        })
        approvals.append({
            "gameId": GAME, "platform": "windows", "gameRegion": "in", "relayId": relay.node, "profileId": PROFILE,
            "policySha256": digest, "comparableTarget": "owned-fixture", "authorizationRef": "isolated-fixture",
            "qualificationRef": "relay-pipeline", "visibility": "public",
            "comparisonTarget": f"{TARGET}:{COMPARISON_PORT}", "comparisonProfile": COMPARISON_PROFILE,
            "notBefore": (now - datetime.timedelta(minutes=1)).isoformat(),
            "expiresAt": (now + datetime.timedelta(hours=1)).isoformat(),
        })
    (fixture / "inventory.json").write_text(json.dumps(inventory_rows))
    approval_key = ed25519.Ed25519PrivateKey.generate()
    approval_payload = json.dumps({"version": 1, "revision": "fixture", "approvals": approvals}).encode("ascii")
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

    controller = str(binaries / "route-control")
    inventory = ["-inventory", str(fixture / "inventory.json")]
    control = [controller, "-game-approval-key", str(fixture / "approvals.pub")]
    if legacy:
        control += [*inventory, "-game-approvals", str(fixture / "approvals")]
    else:
        control += ["-relay-registry"]
    run(*control, "-migrate", env=env)
    serve_process(stack, fixture / "control.log", *control, "-management", "0.0.0.0:8082", env=env)
    wait_for(lambda: request("http://127.0.0.1:8081/readyz"))
    if not legacy:
        assert json.loads(request("http://127.0.0.1:8081/v1/regions"))["nodes"] == []
        bootstraps = {relay.token_env: secrets.token_urlsafe(32) for relay in relays}
        until = (datetime.datetime.now(datetime.UTC) + datetime.timedelta(minutes=5)).isoformat()
        run(controller, "relays", "stage", *inventory, "-until", until, env={**env, **bootstraps})
        for relay in relays:
            relay_agent = [str(binaries / "relay-agent"), "-enroll"]
            enrollment_env = {
                **env, "RELAY_NODE_ID": relay.node, "RELAY_ENROLLMENT_TOKEN": bootstraps[relay.token_env],
                "RELAY_TOKEN": env[relay.token_env], "ROUTING_MANAGEMENT_ORIGIN": "http://127.0.0.1:8082",
            }
            run(*relay_agent, env=enrollment_env)
            replay = subprocess.run(relay_agent, env=enrollment_env, capture_output=True, timeout=5)
            assert replay.returncode != 0 and b"HTTP 401" in replay.stderr
        run(controller, "relays", "publish-approvals", "-edition", "0",
            "-bundle", str(fixture / "approvals"), "-key", str(fixture / "approvals.pub"), env=env)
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

    for relay in relays:
        state_dir = fixture / f"{relay.node}-state"
        state_dir.mkdir(mode=0o700)
        dataplane = (
            *in_ns(relay.namespace), str(binaries / "relay-dataplane"), "-policy",
            str(fixture / f"{relay.node}.json"), "-state", str(state_dir),
        )
        run(*dataplane, "init")
        run(*in_ns(relay.namespace, "sysctl", "-qw", "net.ipv4.ip_forward=1"))
        serve_process(stack, fixture / f"{relay.node}.log", *dataplane, "pull", env={
            **env, "RELAY_TOKEN": env[relay.token_env],
            "ROUTING_MANAGEMENT_ORIGIN": f"http://{relay.client_ip}:8082",
        })
    serve_process(stack, fixture / "probe.log", *in_ns("game"), str(binaries / "route-probe"),
                  "-listen", f"{TARGET}:{TARGET_PORT}", "serve", env=env)

    def refresh():
        for relay in relays:
            management = f"http://127.0.0.1:8082/internal/v1/nodes/{relay.node}"
            request(management + "/heartbeat", env[relay.token_env], {})
            request(management + "/forwarding", env[relay.probe_env], {"forwardingReady": True, "cleanProbes": 40})

    refresh()
    if not legacy:
        assert json.loads(request("http://127.0.0.1:8081/v1/regions"))["nodes"] == []
        for relay in relays:
            activate = [controller, "relays", "activate", "-id", relay.node, "-revision", "1"]
            wait_for(lambda: subprocess.run(activate, env=env, capture_output=True, timeout=3).returncode == 0)
    public = f"http://127.0.0.1:8081/v1/games/{GAME}/routes?platform=windows&gameRegion=in&relayPreference=in"
    wait_for(lambda: json.loads(request(public))["candidates"])
    options = f"{origin}/routing/v2/games/{GAME}/routing-options?gameRegion=in"
    locations = json.loads(request(options, token, context=tls))["relayLocations"]
    assert locations == [
        {"id": "auto", "label": "Automatic"},
        *({"id": relay.region, "label": relay.label} for relay in relays),
    ]

    pilot = [
        str(binaries / "relay-pilot"), "-origin", origin, "-device-key", str(fixture / "client.key"),
        "-authority-key", str(fixture / "lease.pub"), "-game", GAME, "-region", "in",
        "-relay", NODE, "-target", f"{TARGET}:{TARGET_PORT}",
    ]
    pilot_env = {**env, "FLAGG_DEVICE_TOKEN": token, "SSL_CERT_FILE": str(fixture / "tls.crt")}
    if legacy:
        subprocess.run(pilot, check=True, timeout=40, env=pilot_env)
        return

    serve_process(stack, fixture / "comparison.log", *in_ns("game"), str(binaries / "route-probe"),
                  "-listen", f"{TARGET}:{COMPARISON_PORT}", "serve-comparison", env=env)

    def measured_decision(location="in", alternate=False, path_counts=(2,), winner="in"):
        refresh()
        attempts = origin + "/routing/v2/route-attempts"
        plan_body = {
            "requestId": str(uuid.uuid4()), "gameId": GAME, "gameRegion": "in",
            "relayLocationId": location, "capability": "paired-udp-v2",
            "allowAlternateLocation": alternate,
        }
        plan = json.loads(request(attempts, token, plan_body, context=tls))
        assert json.loads(request(attempts, token, plan_body, context=tls)) == plan
        measurements_url = f"{attempts}/{plan['attemptId']}/measurements"
        overall_deadline = plan["validUntil"]
        first_evidence, followup = None, None
        summaries = []
        for round_number, path_count in enumerate(path_counts, 1):
            assert plan["mode"] == "measure" and plan["round"] == round_number, plan
            assert len(plan["probes"]) == path_count and plan["validUntil"] == overall_deadline
            plan_path = fixture / "measure.json"
            plan_path.write_text(json.dumps(plan))
            evidence = json.loads(output(
                str(binaries / "relay-pilot"), "-device-key", str(fixture / "client.key"),
                "-authority-key", str(fixture / "lease.pub"), "-measure-plan", str(plan_path),
            ))
            assert evidence["round"] == round_number
            summaries.append([
                (len(replies), statistics.median(replies) if replies else None,
                 [i for i, sample in enumerate(path["samples"]) if sample["rttMs"] == 0])
                for path in evidence["paths"]
                for replies in [[sample["rttMs"] for sample in path["samples"] if sample["rttMs"] > 0]]
            ])
            assert all(count >= 15 for count, _, _ in summaries[-1]), summaries
            refresh()
            forged = copy.deepcopy(evidence)
            candidate = next(sample for sample in forged["paths"][1]["samples"] if sample["rttMs"] > 0)
            candidate["receipt"] = next(sample["receipt"] for sample in forged["paths"][0]["samples"] if sample["rttMs"] > 0)
            try:
                request(measurements_url, token, forged, context=tls)
            except urllib.error.HTTPError as error:
                assert error.code == 400 and json.loads(error.read())["error"] == "INVALID_ROUTE_MEASUREMENTS"
            else:
                raise AssertionError("the controller accepted a receipt from the wrong path")
            plan = json.loads(request(measurements_url, token, evidence, context=tls))
            assert json.loads(request(measurements_url, token, evidence, context=tls)) == plan
            if round_number == 1 and len(path_counts) == 2:
                first_evidence, followup = evidence, plan
        if first_evidence is not None:
            assert json.loads(request(measurements_url, token, first_evidence, context=tls)) == followup
        assert plan["mode"] == "relay" and plan["relayLocationId"] == winner, (plan, summaries)
        return plan["decisionToken"]

    run("tc", "qdisc", "add", "dev", PRIMARY.access_link, "root", "netem", "delay", "60ms")
    measured_decision(alternate=True, path_counts=(2, 2), winner="sg")
    run("tc", "qdisc", "del", "dev", PRIMARY.access_link, "root")
    run("tc", "qdisc", "add", "dev", SECONDARY.access_link, "root", "netem", "delay", "60ms")
    measured_decision(location="auto", path_counts=(3,), winner="in")
    print("Two real relay paths won under different access delays; explicit alternate used round two", flush=True)

    decision = measured_decision()
    deadline = (datetime.datetime.now(datetime.UTC) + datetime.timedelta(seconds=65)).isoformat()
    run(controller, "relays", "drain", "-id", NODE, "-revision", "2", "-until", deadline, env=env)
    try:
        request(origin + "/routing/v2/sessions/start", token,
                {"requestId": str(uuid.uuid4()), "decisionToken": decision}, context=tls)
    except urllib.error.HTTPError as error:
        assert error.code == 409 and json.loads(error.read())["error"] == "REPLAN_REQUIRED"
    else:
        raise AssertionError("the drained decision started a session")
    run(controller, "relays", "activate", "-id", NODE, "-revision", "3", env=env)
    decision = measured_decision()
    pilot_env["FLAGG_ROUTE_DECISION"] = decision
    pilot_env["FLAGG_ROUTE_REQUEST_ID"] = str(uuid.uuid4())
    start_url = origin + "/routing/v2/sessions/start"
    start_body = {"requestId": pilot_env["FLAGG_ROUTE_REQUEST_ID"], "decisionToken": decision}
    started = json.loads(request(start_url, token, start_body, context=tls))
    assert started["freeRemaining"] == 3585 and started["relayId"] == NODE
    assert json.loads(request(start_url, token, start_body, context=tls)) == started
    try:
        request(start_url, token, {**start_body, "requestId": str(uuid.uuid4())}, context=tls)
    except urllib.error.HTTPError as error:
        assert error.code == 409 and json.loads(error.read())["error"] == "REPLAN_REQUIRED"
    else:
        raise AssertionError("the decision authorized a second request")
    print("Paired UDP chose the relay; drain forced replanning; the accepted decision debited access once", flush=True)

    with subprocess.Popen(pilot, stdout=subprocess.PIPE, text=True, env=pilot_env) as active:
        try:
            with selectors.DefaultSelector() as selector:
                selector.register(active.stdout, selectors.EVENT_READ)
                if not selector.select(timeout=12):
                    raise RuntimeError("the pilot did not confirm forwarding before the drain test")
            first = active.stdout.readline()
            assert first.startswith("Forwarding confirmed"), first
            print(first.rstrip(), flush=True)
            deadline = (datetime.datetime.now(datetime.UTC) + datetime.timedelta(seconds=65)).isoformat()
            run(controller, "relays", "drain", "-id", NODE, "-revision", "4", "-until", deadline, env=env)
            directory = json.loads(request("http://127.0.0.1:8081/v1/regions"))["nodes"]
            assert [node["id"] for node in directory] == [SECONDARY.node]
            assert json.loads(request(public))["candidates"] == []
            assert json.loads(request(options, token, context=tls))["relayLocations"] == [
                {"id": "auto", "label": "Automatic"},
                {"id": SECONDARY.region, "label": SECONDARY.label},
            ]
            outcome, _ = active.communicate(timeout=30)
            print(outcome, end="")
            assert active.returncode == 0
            assert "Renewal confirmed past original deadline" in outcome
            assert "forwarding blocked after revocation" in outcome
        finally:
            if active.poll() is None:
                active.kill()

    run(controller, "relays", "retire", "-id", NODE, "-revision", "5", env=env)
    try:
        request(f"http://127.0.0.1:8082/internal/v1/nodes/{NODE}/heartbeat", env[PRIMARY.token_env], {})
    except urllib.error.HTTPError as error:
        assert error.code == 401
    else:
        raise AssertionError("retired relay could still authenticate")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="flagg-relay-fixture-") as fixture, contextlib.ExitStack() as stack:
        main(Path(sys.argv[1]), Path(sys.argv[2]), Path(fixture), stack)
