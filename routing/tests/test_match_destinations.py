import importlib.util
import json
import pathlib
import sys
import subprocess
import tempfile
import unittest
from datetime import datetime, timedelta, timezone


tool = pathlib.Path(__file__).resolve().parents[1] / "tools/match-destinations.py"
spec = importlib.util.spec_from_file_location("match_destinations", tool)
module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = module
spec.loader.exec_module(module)

DEVICE = "10.42.0.10"
GAME = "11.28.0.10"
ROTATED = "11.28.0.11"
OTHER = "11.28.0.12"
LOBBY = "11.28.0.13"


class MatchCaptureTest(unittest.TestCase):
    def setUp(self):
        self.work = tempfile.TemporaryDirectory()
        self.addCleanup(self.work.cleanup)
        self.path = pathlib.Path(self.work.name) / "manifest.json"

    def fixture(self, label, endpoint, offset):
        data = self.path.parent / f"{label}.tsv"
        audit = self.path.parent / f"{label}.xml"
        rows = [
            f"{t + offset}\t{src}\t{dst}\t{p}\t{q}\t\t\n"
            for remote, start, port in ((endpoint, 25, 7400), (OTHER, 25, 443),
                                        (LOBBY, 0, 7500), (LOBBY, 25, 7500))
            for t in range(start, start + 14)
            for src, dst, p, q in ((DEVICE, remote, 50100, port), (remote, DEVICE, port, 50100))
        ]
        data.write_text("".join(rows))
        items = []
        for remote, port, app in ((endpoint, 7400, "game.exe"), (OTHER, 443, "browser.exe"),
                                  (LOBBY, 7500, "game.exe")):
            fields = {"Application": "C:/Games/" + app, "SourceAddress": DEVICE, "SourcePort": "50100",
                      "DestAddress": remote, "DestPort": str(port), "Protocol": "17"}
            xml = "".join(f'<Data Name="{key}">{value}</Data>' for key, value in fields.items())
            items.append(f'<Event><System><EventID>5156</EventID></System><EventData>{xml}</EventData></Event>')
        audit.write_text('<Events xmlns="http://schemas.microsoft.com/win/2004/08/events/event">'
                         + "".join(items) + "</Events>")
        return {"id": label, "deviceIp": DEVICE, "capture": data.name, "windowsEvents": audit.name,
                "lobby": [0, 20], "gameplay": [21, 55],
                "capturedAt": (datetime.now(timezone.utc) - timedelta(minutes=2)).isoformat()}

    def write(self, game, platform, matches, executable=None):
        plan = {"gameId": game, "platform": platform, "gameRegion": "in", "matches": matches}
        if executable:
            plan["windowsProcess"] = executable
        self.path.write_text(json.dumps(plan))

    def test_windows_uses_process_attribution_and_preserves_rotating_candidates(self):
        self.write("valorant", "windows", [self.fixture("one", GAME, 0), self.fixture("two", ROTATED, 1)], "game.exe")
        result = module.analyze(self.path)
        self.assertEqual(result["attribution"], "windows-process-audit")
        self.assertEqual([entry["address"] for entry in result["candidates"]], [GAME, ROTATED])
        self.assertEqual([len(entry["matches"]) for entry in result["candidates"]], [1, 1])

    def test_mobile_flags_shared_ports_and_excludes_lobby(self):
        matches = [self.fixture("one", GAME, 0), self.fixture("two", GAME, 1)]
        for game, platform in (("pubg-mobile", "android"), ("wild-rift", "ios")):
            self.write(game, platform, matches)
            result = module.analyze(self.path)
            by_address = {candidate["address"]: candidate for candidate in result["candidates"]}
            self.assertEqual(set(by_address), {GAME, OTHER})
            self.assertEqual(len(by_address[GAME]["matches"]), 2)
            self.assertTrue(by_address[OTHER]["sharedServicePort"])

    def test_onboarding_queues_catalog_and_exports_two_reviewable_matches(self):
        cli = tool.with_name("game-relay-onboarding.py")

        def invoke(*arguments, check=True):
            return subprocess.run([sys.executable, str(cli), *map(str, arguments)],
                                  text=True, capture_output=True, check=check)

        queued = json.loads(invoke("queue", "--region", "sg").stdout)
        titles = json.loads(module.CATALOG.read_text())
        self.assertEqual(len(queued), sum(len(title["platforms"]) for title in titles))
        self.assertEqual(len({row["profile"] for row in queued}), len(queued))
        wild_rift = [row for row in queued if row["gameId"] == "wild-rift"]
        self.assertEqual({row["platform"] for row in wild_rift}, {"ios", "android"})
        self.assertEqual({row["source"] for row in wild_rift}, {"match-capture"})

        invoke("init", self.path, "--game", "valorant", "--platform", "windows",
               "--region", "in", "--process", "game.exe")
        for index, address in enumerate((GAME, ROTATED)):
            record = self.fixture(f"qa-{index}", address, index)
            args = ["add-match", self.path, self.path.parent / record["capture"], "--id", record["id"],
                    "--audit", self.path.parent / record["windowsEvents"], "--device-ip", DEVICE,
                    "--captured-at", record["capturedAt"], "--lobby", *record["lobby"],
                    "--gameplay", *record["gameplay"]]
            invoke(*args)
            again = invoke(*args, check=False)
            self.assertNotEqual(again.returncode, 0)

        candidate_report = json.loads(invoke("report", self.path).stdout)
        self.assertEqual([row["address"] for row in candidate_report["candidates"]], [GAME, ROTATED])
        self.assertEqual(len(json.loads(self.path.read_text())["matches"]), 2)
        self.assertNotIn(DEVICE, json.dumps(candidate_report))

    def test_duplicate_capture_cannot_count_twice(self):
        first = self.fixture("one", GAME, 0)
        second = {**first, "id": "different"}
        self.write("free-fire", "android", [first, second])
        with self.assertRaisesRegex(ValueError, "same capture"):
            module.analyze(self.path)
