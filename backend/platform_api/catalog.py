import json
from pathlib import Path

CONTRACT = json.loads(Path(__file__).with_name("product-contract.json").read_text(encoding="utf-8"))
PLANS = {plan["id"]: plan for plan in CONTRACT["plans"]}
