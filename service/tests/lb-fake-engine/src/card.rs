//! The answer to the service's question about the computer's graphics card (`tools/collector/gpu.js`, ADR 0017): a card of
//! laptops the catalogue does not know.

use serde_json::Value;

/// What only that script says.
pub(crate) const SCRIPT_MARK: &str = "webgpu: await webgpu()";

/// What a real engine answered, under another card's name.
const ANSWER: &str =
    include_str!("../../../crates/logic/lb-catalog/tests/fixtures/reading-gtx-1660.json");

/// The answer.
pub(crate) fn reading() -> Value {
    let text = ANSWER.replace("(NVIDIA", "(AMD").replace(
        "NVIDIA GeForce GTX 1660 (0x00002184)",
        "AMD Radeon(TM) R3 Graphics (0x000098E4)",
    );
    serde_json::from_str(&text).expect("the recorded answer")
}
