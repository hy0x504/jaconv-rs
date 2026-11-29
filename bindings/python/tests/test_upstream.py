"""Run upstream jaconv's own test_jaconv.py against jaconv_rs.

The file is read from a jaconv checkout (not copied into this repository), its
`import jaconv` line is replaced with `import jaconv_rs as jaconv`, and every
`test_*` function in it is run. `text_kata2alphabet` is not a `test_` function
upstream, so it is not run here either.

Set JACONV_UPSTREAM to the checkout path (default: ../jaconv next to this repo).
"""

import os
import types
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[3]
UPSTREAM = Path(os.environ.get("JACONV_UPSTREAM", REPO.parent / "jaconv"))
TEST_FILE = UPSTREAM / "test_jaconv.py"


def _load():
    if not TEST_FILE.is_file():
        return None
    src = TEST_FILE.read_text(encoding="utf-8")
    lines = src.splitlines(keepends=True)
    hits = [i for i, line in enumerate(lines) if line.rstrip("\r\n") == "import jaconv"]
    assert len(hits) == 1, f"expected exactly one 'import jaconv' line in {TEST_FILE}"
    lines[hits[0]] = "import jaconv_rs as jaconv\n"
    module = types.ModuleType("upstream_test_jaconv")
    module.__file__ = str(TEST_FILE)
    exec(compile("".join(lines), str(TEST_FILE), "exec"), module.__dict__)
    return module


MODULE = _load()
TESTS = sorted(n for n in dir(MODULE) if n.startswith("test_")) if MODULE else []


@pytest.mark.skipif(MODULE is None, reason=f"upstream jaconv not found at {UPSTREAM}")
def test_upstream_found():
    assert TESTS


@pytest.mark.parametrize("name", TESTS)
def test_upstream(name):
    getattr(MODULE, name)()
