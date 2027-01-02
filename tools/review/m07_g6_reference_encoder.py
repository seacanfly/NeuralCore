#!/usr/bin/env python3
"""Review-only M07-DIGEST-v1 reference encoder for canonical fixture §38.

This standalone standard-library script reconstructs the G6 initial state from
its semantic fixture values. It is not imported by NeuralCore runtime code,
does not modify production behavior, and covers only the §38 initial-state
vector. Expected hashes are copied as acceptance targets from the provisional
fixture; payload bytes are derived from the field-level schema and G6 values.
"""
from __future__ import annotations

import hashlib
import json
import struct

PREFIX = b"NeuralCore\0M07-DIGEST-v1\0"
FINAL_PREFIX = b"NeuralCore\0M07-FINAL-v1\0"

EXPECTED = {
    "topology": "c7aac3106a8d2203c5c626a83c637457fa7006e2478d82ec1d5b9abc35db7d59",
    "allocator": "be00017b1d9762bb101059d8b0a6eb5eabb86a4eecb35cc55c9343ca53f26030",
    "pending-events": "3fb1b4c91c417b8b1459e653e864b5143028af27eb2260de4ed48c29c9ef7d6e",
    "policy-config": "f780246f8b74b0ac0a04312abe9adee4c9cc0e931670e6d9a17cdea6036230ec",
    "candidate-evidence": "94e0b3bd47a482424d343aa2e0634c7799b373c567a1b73f6116b56e8f5b622b",
    "retention-cooldown": "a33b1c9cc2fed010fdc529a96b9e2a884911c3ee02f7bfc5345b4c7bb5739fdd",
    "structural-audit": "6eb19f745cdce70f892fde53ee1839d40e42b57c3ac231e4e71271038bfdab3f",
    "counters": "681da56f533b024fac83be28f76aa040e0f12b98fa6e59928bb4e3dff18b4086",
    "m06-plasticity": "01d1bda7a5281a37e193c4b02f7f54372057d6dbde9978e9f84ca0833acf3e2a",
}
TAGS = tuple(EXPECTED)


def pack(fmt: str, value: int | float) -> bytes:
    return struct.pack("<" + fmt, value)


def u8(v: int) -> bytes: return pack("B", v)
def u16(v: int) -> bytes: return pack("H", v)
def u32(v: int) -> bytes: return pack("I", v)
def u64(v: int) -> bytes: return pack("Q", v)
def i64(v: int) -> bytes: return pack("q", v)
def f64(v: float) -> bytes: return pack("d", v)


def neuron_id(slot: int, generation: int = 1) -> bytes:
    return u32(slot) + u32(generation)


def option(value, encoder) -> bytes:
    return u8(0) if value is None else u8(1) + encoder(value)


def topology_payload() -> bytes:
    out = u64(0) + u64(6)  # current_step, neuron count
    for slot in range(6):
        out += neuron_id(slot) + option(None, u64)  # last_spike_step
    edges = ((0, 3), (1, 4), (2, 5), (3, 0))
    out += u64(len(edges))
    for slot, (source, target) in enumerate(edges):
        out += (neuron_id(slot) + neuron_id(source) + neuron_id(target)
                + u8(0) + f64(0.5) + u32(10))
    return out


def allocator_payload() -> bytes:
    def one_allocator(slot_count: int) -> bytes:
        out = u64(slot_count)
        for _ in range(slot_count):
            out += u32(1) + u8(1) + u8(0)  # generation, occupied, retired
        return out + u64(0)  # empty LIFO free list
    return one_allocator(6) + one_allocator(4)


def policy_config_payload() -> bytes:
    out = u16(1) + u8(1) + u32(1) + f64(0.0) + f64(1.0)
    # StructuralEvidenceConfig, declaration order.
    out += (u16(3) + u16(1) + u16(5000) + i64(65536)
            + u64(100) + u64(100) + u64(500) + i64(32768)
            + u64(4) + u64(8) + u64(32) + u64(32))
    # StructuralBudgetConfig, including sorted RegionId maps.
    out += u64(6) + u64(2) + u32(1) + u64(3) + u32(2) + u64(3)
    out += u64(2) + u64(2) + u64(8)
    out += u64(2) + u32(1) + u64(4) + u32(2) + u64(4)
    out += u64(4) + u64(0) + u32(1000)
    # StructuralPruningConfig, declaration order.
    out += (i64(16384) + i64(16384) + i64(32768) + i64(32768)
            + i64(16384) + i64(32768) + u64(50) + u16(2)
            + u64(100) + u64(500) + u64(100) + u64(2) + u64(6))
    out += u8(1) + u8(0) + u64(64)  # self-loops, CyclePolicy, audit cap
    out += u64(6)  # sorted RegionMap
    for slot in range(6):
        out += neuron_id(slot) + u32(1 if slot < 3 else 2)
    return out


def retention_payload() -> bytes:
    # Four seeded live-synapse retention records, sorted by SynapseId.
    out = u64(4)
    for slot in range(4):
        out += (u32(slot) + u32(1) + i64(32768) + u16(0)
                + u64(0) + u64(0) + u64(0) + u8(0))
        out += option(None, u64)  # last_positive_feedback_step
        out += option(None, u64)  # last_provider_id
        out += option(None, u64)  # last_episode_id
        out += option(None, lambda value: value)  # last_evidence_digest
    return out + u64(0)  # no cooldown pairs


def build_families() -> dict[str, bytes]:
    return {
        "topology": topology_payload(),
        "allocator": allocator_payload(),
        "pending-events": u64(1) + u64(0),
        "policy-config": policy_config_payload(),
        "candidate-evidence": u64(0),
        "retention-cooldown": retention_payload(),
        "structural-audit": u64(1) + u64(0) + u64(0),
        "counters": u64(0) * 7,
        "m06-plasticity": u8(0),  # explicit absent-state tag
    }



def m06_stdp_only_json() -> bytes:
    """Pinned §39 DTO shape, compact JSON with declaration-order members."""
    snapshot = {
        "schema_version": 1,
        "mode": "stdp_only",
        "stdp": {
            "schema_version": 2,
            "config": {
                "a_plus_na": 0.0,
                "a_minus_na": 0.0,
                "tau_pre_steps": 1.0,
                "tau_post_steps": 1.0,
                "w_min_na": 0.0,
                "w_max_na": 1.0,
            },
            "enabled": True,
            "traces_initialized": False,
            "last_processed_step": None,
            "traces": [],
        },
        "hebbian": None,
        "homeostasis": None,
        "event_log": {
            "capacity": 1,
            "next_sequence": 1,
            "dropped_count": 0,
            "events": [],
        },
    }
    return json.dumps(snapshot, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def main() -> None:
    families = build_families()
    digests: dict[str, bytes] = {}
    for tag in TAGS:
        payload = families[tag]
        digest = hashlib.sha256(PREFIX + tag.encode("ascii") + b"\0" + payload).digest()
        actual = digest.hex()
        assert actual == EXPECTED[tag], (
            f"{tag}: expected {EXPECTED[tag]}, got {actual}; "
            f"payload_length={len(payload)}"
        )
        digests[tag] = digest
        print(f"PASS {tag:20s} {len(payload):4d} bytes  {actual}")

    final_input = FINAL_PREFIX + b"".join(
        tag.encode("ascii") + b"\0" + digests[tag] for tag in TAGS
    )
    final_digest = hashlib.sha256(final_input).hexdigest()
    assert len(final_input) == 439, len(final_input)
    assert final_digest == "b6dee20b94983f8611673ced77083652a98a8b883ae9b9db19f933a8ae7468b7"
    print(f"PASS final digest       {len(final_input):4d} bytes  {final_digest}")

    # §39 M06-present control: same eight families, present-tag + compact DTO JSON.
    m06_json = m06_stdp_only_json()
    assert len(m06_json) == 372, len(m06_json)
    m06_payload = u8(1) + m06_json
    m06_digest = hashlib.sha256(
        PREFIX + b"m06-plasticity\\0" + m06_payload
    ).hexdigest()
    assert m06_digest == "e08a3b76ce0f072a8bc6be5ec82355198101c73d4d75c143542299f82dee9af5"
    present_final_input = FINAL_PREFIX + b"".join(
        tag.encode("ascii") + b"\\0" +
        (bytes.fromhex(m06_digest) if tag == "m06-plasticity" else digests[tag])
        for tag in TAGS
    )
    present_final_digest = hashlib.sha256(present_final_input).hexdigest()
    assert len(present_final_input) == 439, len(present_final_input)
    assert present_final_digest == "dd17c111e8fbd6c32338da49d248af480ef5dbeed9757204fcf382721bb4a17a"
    print(f"PASS M06-present JSON  {len(m06_json):4d} bytes")
    print(f"PASS M06 family        {len(m06_payload):4d} bytes  {m06_digest}")
    print(f"PASS M06 final digest  {len(present_final_input):4d} bytes  {present_final_digest}")


if __name__ == "__main__":
    main()
