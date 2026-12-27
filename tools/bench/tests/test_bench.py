"""The arithmetic of the bench, the process tree and the site it measures with."""

from __future__ import annotations

import struct
import urllib.request

import pages
import processes
import summary

GOOD = {name: most / 2 for name, most in summary.TARGETS.items()}


def process(id: int, parent: int, created: int = 0) -> processes.Process:
    return processes.Process(id, parent, "chrome.exe", 10, 2, 0.5, created)


def test_percentiles_take_the_nearest_rank():
    values = list(range(1, 101))
    assert (summary.percentile(values, 95), summary.percentile(values, 50)) == (95, 50)
    assert summary.percentile([7], 95) == 7


def test_growth_compares_the_ends_without_their_peaks():
    assert summary.growth([100.0] * 50 + [110.0] * 50) == 10
    assert summary.growth([100.0] * 9 + [900.0] + [100.0] * 90) == 0


def test_a_missed_an_unmeasured_and_a_worse_figure_are_named():
    assert summary.misses(GOOD) == []
    assert summary.misses(GOOD | {"start_ms": 1300.0}) == ["start_ms: 1300.0, at most 1200"]
    assert summary.misses({k: v for k, v in GOOD.items() if k != "frame_ms"}) == ["frame_ms: not measured"]
    worse = GOOD | {"input_p95_ms": GOOD["input_p95_ms"] * 1.06, "frame_ms": GOOD["frame_ms"] * 1.04}
    assert [fault.split(":")[0] for fault in summary.regressions(worse, GOOD)] == ["input_p95_ms"]


def samples(last: int) -> list[dict]:
    return [{"service_bytes": 100 if n < 50 else last, "service_handles": 10, "engine_bytes": 5, "engine_handles": 5}
            for n in range(100)]


def test_a_long_run_fails_on_growth_crashes_and_orphans():
    assert summary.long_run([samples(104)], 0, 0, 0)["faults"] == []
    assert len(summary.long_run([samples(100), samples(107)], 2, 1, 1)["faults"]) == 4
    assert summary.long_run([], 0, 0, 0)["faults"] == ["no samples"]


def test_a_long_run_says_how_long_profiles_took_to_stop_and_start():
    legs = [[{"stop_seconds": 0.0, "start_seconds": 0.0}, {"stop_seconds": 0.3, "start_seconds": 1.2}],
            [{"stop_seconds": 0.5, "start_seconds": 1.4}, {"stop_seconds": 9.0, "start_seconds": 1.3}, {}]]
    assert summary.took(legs) == {"stop_seconds": {"median": 0.5, "worst": 9.0},
                                  "start_seconds": {"median": 1.3, "worst": 1.4}}
    assert summary.took([[{}]]) == {}


def test_a_process_that_goes_late_is_not_one_that_stays():
    late, stays, reused = process(2, 1, 11), process(3, 1, 12), process(2, 1, 99)
    looks = iter([[late, stays], [stays, reused], [reused]])
    assert processes.outlasting([late, stays], 60, lambda: next(looks), pause=0)[0] == []
    assert processes.outlasting([late, stays], 0, lambda: [stays, reused], pause=0)[0] == [stays]


def test_only_younger_processes_below_the_service_count():
    # 5 was started by an older process that had the id of the service before it.
    tree = [process(1, 0, 10), process(2, 1, 11), process(3, 2, 12), process(4, 9, 13), process(5, 1, 3)]
    assert sorted(p.id for p in processes.descendants(1, tree)) == [2, 3]
    assert processes.Usage.of(tree[:2]) == processes.Usage(2, 20, 4, 1.0)


def test_a_system_snapshot_is_read_entry_by_entry():
    def entry(following: int, id: int, name: int) -> bytes:
        data = bytearray(256)
        struct.pack_into("<I", data, 0, following)
        struct.pack_into("<QQQQ", data, processes.PRIVATE_WORKING_SET, 4096, 0, 0, 77)
        struct.pack_into("<QQ", data, processes.USER_TIME, 10_000_000, 5_000_000)
        struct.pack_into("<H", data, processes.NAME_LENGTH, name)
        struct.pack_into("<QQI", data, processes.PROCESS_ID, id, 1, 33)
        return bytes(data)

    found = processes.parse(entry(256, 0, 0) + entry(0, 8, 14), lambda _address, length: "x" * (length // 2))
    assert [(p.id, p.name) for p in found] == [(0, ""), (8, "xxxxxxx")]
    assert (found[1].private_bytes, found[1].handles, found[1].cpu_seconds, found[1].created) == (4096, 33, 1.5, 77)


def test_the_site_serves_its_pages():
    with pages.Site() as site:
        with urllib.request.urlopen(site.url("/shop/3?x=1")) as shop:
            assert shop.read().count(b"<article>") == 60
        with urllib.request.urlopen(site.url("/picture/4.png")) as image:
            assert image.read(8) == b"\x89PNG\r\n\x1a\n"
