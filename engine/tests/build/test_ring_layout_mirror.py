"""The engine's frame ring layout (C++, `luzarix/core/frames/ring_layout.h`) equals the service's
(`lb-formats/src/ring_layout.rs`): a reader of the service must read what the engine writes."""

from __future__ import annotations

import re
from pathlib import Path

REPO = Path(__file__).resolve().parents[3]
RUST = REPO / "service/crates/contracts/lb-formats/src/ring_layout.rs"
CPP = REPO / "engine/src/luzarix/core/frames/ring_layout.h"
# Rust constants the engine has no use for (texture block internals, reader limits, derived sizes).
RUST_ONLY = {"USED_END", "MIN_SLOTS", "TEXTURE_BLOCK", "TEX_ADAPTER_LUID", "TEX_DXGI_FORMAT", "TEX_COUNT", "TEX_WIDTH",
             "TEX_HEIGHT"}


def rust_value(expression: str) -> int:
    bytes_literal = re.fullmatch(r'u32::from_le_bytes\(\*b"(.{4})"\)', expression)
    if bytes_literal:
        return int.from_bytes(bytes_literal.group(1).encode(), "little")
    return int(eval(expression.replace("_", ""), {}))  # plain literals and shifts only


def rust_constants() -> dict[str, int]:
    found = {}
    for name, expression in re.findall(r"pub const (\w+): \w+ = ([^;]+);", RUST.read_text(encoding="utf-8")):
        if name not in RUST_ONLY:
            found[name] = rust_value(expression.strip())
    return found


def cpp_constants() -> dict[str, int]:
    pattern = r"inline constexpr \w+ (k\w+) = (?:uint64_t\{(\d+)\} << (\d+)|(0x[0-9a-f]+|\d+));"
    found = {}
    for name, base, shift, plain in re.findall(pattern, CPP.read_text(encoding="utf-8")):
        found[name] = int(base) << int(shift) if base else int(plain, 0)
    return found


def cpp_name(rust: str) -> str:
    return "k" + "".join(part.capitalize() for part in rust.lower().split("_"))


def test_every_shared_offset_and_value_is_equal():
    rust, cpp = rust_constants(), cpp_constants()
    missing = sorted(name for name in rust if cpp_name(name) not in cpp)
    assert not missing, f"constants of ring_layout.rs missing in ring_layout.h: {missing}"
    different = {name: (value, cpp[cpp_name(name)]) for name, value in rust.items() if cpp[cpp_name(name)] != value}
    assert not different, f"rust vs c++: {different}"
