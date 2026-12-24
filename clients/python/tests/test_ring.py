"""The ring reader against rings the test writes itself (no service needed)."""

from __future__ import annotations

import os
import sys
import threading
import time

import pytest

from luzarix_browser import FrameRing

pytestmark = pytest.mark.skipif(sys.platform != "win32", reason="rings are read on Windows only")


@pytest.fixture
def writers():
    from ring_writer import Writer, unused_name  # noqa: PLC0415 (Windows only)

    made = []

    def make(width=8, height=4, name=None):
        made.append(Writer(name or unused_name(), width, height))
        return made[-1]

    yield make
    for writer in made:
        writer.close()


def test_a_frame_carries_its_pixels_and_damage(writers):
    writer = writers()
    with FrameRing(writer.name) as ring:
        assert ring.read(timeout=0) is None
        writer.publish(0x42, damage=[(1, 1, 2, 2), (4, 0, 4, 4)])
        frame = ring.read(timeout=1)
        assert (frame.number, frame.width, frame.height, frame.stride) == (1, 8, 4, 32)
        assert frame.pixels == bytes([0x42]) * 128
        assert frame.damage == ((1, 1, 2, 2), (4, 0, 4, 4)) and frame.content == (0, 0, 8, 4) and frame.dpr == 1.5
        assert ring.read(timeout=0.05) is None


def test_a_frame_being_written_is_skipped(writers):
    writer = writers()
    with FrameRing(writer.name) as ring:
        writer.publish(1, torn=True)
        assert ring.read(timeout=0.1) is None
        writer.publish(2)
        assert ring.read(timeout=1).number == 2


def test_a_reader_takes_an_entry_and_gives_it_back(writers):
    writer = writers()
    with FrameRing(writer.name), FrameRing(writer.name):
        assert writer.consumers()[6:] == [os.getpid(), os.getpid()]
    assert writer.consumers() == [0] * 8


def test_the_writer_wakes_a_waiting_reader(writers):
    writer = writers()
    with FrameRing(writer.name) as ring:
        threading.Timer(0.2, writer.publish, args=(3,)).start()
        begun = time.monotonic()
        assert ring.read(timeout=5).number == 1
        assert time.monotonic() - begun < 2


def test_a_larger_ring_of_the_same_name_is_taken_over(writers):
    first = writers()
    with FrameRing(first.name) as ring:
        first.publish(1)
        assert ring.read(timeout=1).width == 8
        first.close()

        def follow():
            second = writers(64, 32, name=first.name)
            assert not second.existed, "the reader still holds the closed ring"
            second.publish(2)

        timer = threading.Timer(0.2, follow)
        timer.start()
        frame = ring.read(timeout=5)
        timer.join()
        assert (frame.width, frame.height, frame.number) == (64, 32, 1)
