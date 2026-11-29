import json
from collections import Counter
from statistics import median
from uuid import UUID

from django.core.management.base import BaseCommand
from django.utils import timezone

from ...models import RouteTelemetry
from ...route_telemetry import RETENTION


class Command(BaseCommand):
    help = "Summarize measurements for a player or game, or purge expired reliability telemetry."

    def add_arguments(self, parser):
        parser.add_argument("--account", type=UUID)
        parser.add_argument("--game")
        parser.add_argument("--prune", action="store_true")

    def handle(self, **options):
        cutoff = timezone.now() - RETENTION
        if options["prune"]:
            deleted, _ = RouteTelemetry.objects.filter(received_at__lt=cutoff).delete()
            self.stdout.write(json.dumps({"deleted": deleted}))
            return

        records = RouteTelemetry.objects.filter(received_at__gte=cutoff)
        if options["account"]:
            records = records.filter(device__account_id=options["account"])
        if options["game"]:
            records = records.filter(game_id=options["game"])
        outcomes, checks = Counter(), Counter()
        changes, service_times = [], []
        for kind, row in records.values_list("kind", "payload").iterator(chunk_size=1000):
            if kind == "route_check":
                checks[row["outcome"]] += 1
                if "medianImprovementMs" in row:
                    changes.append(row["medianImprovementMs"])
            else:
                outcomes[row["status"]] += 1
                if kind == "sample" and row["serviceRttMs"] is not None:
                    service_times.append(row["serviceRttMs"])
        self.stdout.write(json.dumps({
            "connectionOutcomes": outcomes, "routeCheckOutcomes": checks,
            "pairedChecks": len(changes), "positivePairedChecks": sum(change > 0 for change in changes),
            "medianProbeImprovementMs": median(changes) if changes else None,
            "serviceSamples": len(service_times), "medianServiceResponseMs": median(service_times) if service_times else None,
        }, indent=2))
