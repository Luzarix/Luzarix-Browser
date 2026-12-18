"""Prints the input calls the fake engine received for a profile (its `fake:inputs` echo), as JSON: the live view
check reads them. Uses the service the manager's debug build talks to (LB_API_ENDPOINT).

Usage: python tests/ui/fake_inputs.py <profile id>
"""

import asyncio
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[4] / "clients" / "python"))

from luzarix_browser.aio import AsyncClient  # noqa: E402


async def main(profile: str) -> None:
    async with await AsyncClient.connect("live-check") as client:
        answer = await client.call("script.evaluate", {"profile": profile, "expression": "fake:inputs"})
        print(json.dumps(answer.get("value", [])))


if __name__ == "__main__":
    asyncio.run(main(sys.argv[1]))
