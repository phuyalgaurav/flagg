import json
import sys
from pathlib import Path

from django.core.management.base import BaseCommand, CommandError

from ...match_destinations import MAX_REPORT_BYTES, approve_capture, collector_document, import_report
from ...relay_drafts import write_draft


class Command(BaseCommand):
    help = "Import QA match observations, review exact endpoints, and export a Relay collector document."

    def add_arguments(self, parser):
        commands = parser.add_subparsers(dest="operation", required=True)
        ingest = commands.add_parser("import", help="Import analyzer JSON from a file or stdin.")
        ingest.add_argument("report", help="Report file, or - to read stdin.")
        approve = commands.add_parser("approve", help="Record a review for selected destination IDs.")
        approve.add_argument("capture", type=int)
        approve.add_argument("--profile", required=True)
        approve.add_argument("--endpoint", type=int, action="append", required=True)
        approve.add_argument("--evidence", required=True)
        approve.add_argument("--valid-hours", type=int, default=24)
        export = commands.add_parser("export", help="Write the current reviewed destinations as collector JSON.")
        export.add_argument("profile")
        draft = commands.add_parser("draft", help="Prepare an unsigned relay policy and canary approval.")
        draft.add_argument("profile")
        draft.add_argument("--policy", type=Path, required=True)
        draft.add_argument("--feed-config", type=Path, help="Current collector configuration to preserve.")
        draft.add_argument("--output", type=Path, required=True)
        draft.add_argument("--policy-revision", required=True)
        draft.add_argument("--comparable-target", required=True)
        draft.add_argument("--authorization", required=True)
        draft.add_argument("--network", action="append", default=[], help="Independently verified public IPv4 CIDR.")

    def handle(self, *args, **options):
        try:
            operation = options["operation"]
            if operation == "import":
                path = options["report"]
                if path == "-":
                    raw = sys.stdin.buffer.read(MAX_REPORT_BYTES + 1)
                else:
                    with Path(path).open("rb") as stream:
                        raw = stream.read(MAX_REPORT_BYTES + 1)
                capture, created = import_report(raw)
                output = {
                    "captureId": capture.pk, "created": created,
                    "destinations": list(capture.destinations.order_by("id")
                                         .values("id", "address", "protocol", "port", "shared_service_port")),
                }
            elif operation == "approve":
                review = approve_capture(options["capture"], options["profile"], options["endpoint"],
                                         options["evidence"], options["valid_hours"])
                output = {"revision": review.revision, "validUntil": review.valid_until.isoformat()}
            elif operation == "draft":
                output = write_draft(
                    options["profile"], options["policy"], options["output"], options["comparable_target"],
                    options["authorization"], options["policy_revision"], options["network"], options["feed_config"],
                )
            else:
                output = collector_document(options["profile"])
        except (OSError, ValueError) as error:
            raise CommandError(str(error)) from error
        self.stdout.write(json.dumps(output, indent=2))
