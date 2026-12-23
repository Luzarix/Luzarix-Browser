import mmap
import os
import struct
import sys

import pytest
import ring_picture


@pytest.mark.skipif(sys.platform != "win32", reason="named file mappings are Windows'")
def test_the_newest_complete_frame_is_read():
    name, size = f"Local\\luzarix-ring-picture-{os.getpid()}", 3 * 4096
    with mmap.mmap(-1, size, tagname=name) as ring:
        with pytest.raises(TimeoutError):
            ring_picture.newest(name, size, seconds=0.1)
        struct.pack_into("<QQ", ring, ring_picture.AT_SLOT_SIZE, 4096, 4096)
        struct.pack_into("<QQQIII", ring, ring_picture.AT_SLOTS + ring_picture.SLOT_ENTRY, 2, 1, 0, 2, 2, 8)
        struct.pack_into("<QI", ring, ring_picture.AT_PUBLISHED, 1, 0)
        struct.pack_into("<I", ring, ring_picture.AT_LATEST, 1)
        ring[2 * 4096:2 * 4096 + 16] = bytes([3, 2, 1, 0] * 3 + [30, 20, 10, 0])
        picture = ring_picture.newest(name, size)
        assert (picture.width, picture.height) == (2, 2)
        assert (picture.pixel(0, 0), picture.pixel(1, 1)) == ([1, 2, 3], [10, 20, 30])
        struct.pack_into("<Q", ring, ring_picture.AT_SLOTS + ring_picture.SLOT_ENTRY, 3)
        with pytest.raises(TimeoutError):
            ring_picture.newest(name, size, seconds=0.1)


def test_a_popup_passes_only_with_its_picture_and_its_event():
    import offscreen_popups

    good = {"page_saw_it": True, "windows_on_screen": [], "looks": {"before": False, "open": True, "closed": False}}
    assert offscreen_popups.passed(good)
    assert not offscreen_popups.passed({**good, "looks": {**good["looks"], "open": False}})
    assert not offscreen_popups.passed({**good, "page_saw_it": False})
