"""What a long run keeps in its folder, so that one that broke off goes on: the power went, or somebody needed the
computer. The site's port (its storage belongs to it), what every profile looked like, and the samples."""

from __future__ import annotations

import json
import os
from pathlib import Path

COUNTED = ("visits", "restarts", "errors", "crashes", "changed")


class Record:
    """`go_on`: the run in this folder is continued; else a new one takes its place."""

    def __init__(self, folder: Path, go_on: bool):
        self.file, self.samples_file, self.stop_file = folder / "run.json", folder / "samples.jsonl", folder / "stop"
        self.port, self.faces, self.samples = 0, {}, []
        self.stop_file.unlink(missing_ok=True)
        if go_on and not self.file.exists():
            raise SystemExit(f"{folder}: there is no run to go on with")
        if go_on:
            kept = json.loads(self.file.read_text(encoding="utf-8"))
            self.port, self.faces = kept["port"], kept["faces"]
            self.samples = self.whole_samples()
        else:
            self.samples_file.unlink(missing_ok=True)
        self.leg = self.samples[-1]["leg"] + 1 if self.samples else 0
        self.done = self.samples[-1]["seconds"] if self.samples else 0

    def whole_samples(self) -> list[dict]:
        """The samples on disk; a line the power cut in two is taken out, so that the next one gets a line of its own."""
        if not self.samples_file.exists():
            return []
        lines = self.samples_file.read_bytes().splitlines()
        samples = [sample for line in lines if (sample := whole(line))]
        if len(samples) < len(lines):
            self.samples_file.write_text("".join(json.dumps(sample) + "\n" for sample in samples), encoding="utf-8",
                                         newline="\n")
        return samples

    def counted(self) -> dict[str, int]:
        """What the legs before this one counted."""
        return {name: self.samples[-1][name] if self.samples else 0 for name in COUNTED}

    def keep(self) -> None:
        """Writes the port and the looks: the whole file or the one before it, whenever the power goes."""
        beside = self.file.with_suffix(".part")
        with open(beside, "w", encoding="utf-8", newline="\n") as out:
            json.dump({"port": self.port, "faces": self.faces}, out)
            out.flush()
            os.fsync(out.fileno())
        os.replace(beside, self.file)

    def add(self, sample: dict) -> None:
        self.samples.append(sample)
        with open(self.samples_file, "a", encoding="utf-8", newline="\n") as out:
            out.write(json.dumps(sample) + "\n")

    def asked_to_stop(self) -> bool:
        return self.stop_file.exists()


def whole(line: bytes) -> dict | None:
    """A sample; None for a line the power cut in two."""
    try:
        sample = json.loads(line)
    except ValueError:
        return None
    return sample if isinstance(sample, dict) else None
