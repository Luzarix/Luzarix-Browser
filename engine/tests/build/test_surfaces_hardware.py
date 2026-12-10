"""Row 3 expectations: Chrome's device memory approximation, header numbers, the scaling plateau."""

from __future__ import annotations

import surfaces_hardware as hardware


class Checks:
    def __init__(self):
        self.items = []

    def expect(self, name, ok, detail=None):
        self.items.append((name, bool(ok)))


def test_device_memory_is_the_nearest_power_of_two_within_chrome_desktop_limits():
    assert [hardware.navigator_device_memory(gb) for gb in (1, 4, 6, 8, 12, 16, 24, 64)] == [
        2.0, 4.0, 4.0, 8.0, 8.0, 16.0, 16.0, 32.0]


def test_header_numbers_have_no_trailing_zero():
    assert (hardware.header_text(8.0), hardware.header_text(0.5)) == ("8", "0.5")


def scaling(*pairs):
    return {"reports": {"scaling": {"results": [{"workers": w, "throughput": t} for w, t in pairs]}}}


def test_scaling_must_stop_at_the_model_cores():
    model = {"device": {"cpu": {"cores": 4}}}
    checks = Checks()
    hardware.check_scaling(checks, "flat", scaling((1, 1.0), (4, 3.9), (6, 4.1), (8, 4.0)), model)
    hardware.check_scaling(checks, "grows", scaling((1, 1.0), (4, 3.9), (6, 5.6), (8, 5.7)), model)
    assert [ok for _, ok in checks.items] == [True, False]
