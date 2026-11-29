"""Parity tests: call jaconv_rs from Python on every case in tests/fixtures/*.json.

The fixtures were produced by running upstream jaconv 0.5.0, and their `args`
use jaconv's keyword argument names, so each case is passed through as-is.
Cases where upstream raised (KeyError on an unknown `ignore` char) are skipped.
"""

import json
from pathlib import Path

import pytest

import jaconv_rs

FIXTURES = Path(__file__).resolve().parents[3] / "tests" / "fixtures"
NAMES = sorted(p.stem for p in FIXTURES.glob("*.json"))


def test_fixtures_found():
    assert len(NAMES) == 12, FIXTURES


@pytest.mark.parametrize("name", NAMES)
def test_parity(name, record_property):
    cases = json.loads((FIXTURES / f"{name}.json").read_text(encoding="utf-8"))
    fn = getattr(jaconv_rs, name)
    ran = 0
    fails = []
    for c in cases:
        if c.get("error"):
            continue
        ran += 1
        got = fn(c["input"], **c["args"])
        if got != c["expected"]:
            fails.append((c["input"], c["args"], c["expected"], got))
    record_property("cases", ran)
    print(f"{name}: {ran - len(fails)}/{ran} match")
    assert not fails, f"{len(fails)}/{ran} mismatches, first 10: {fails[:10]}"
