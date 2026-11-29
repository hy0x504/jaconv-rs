"""API compatibility with jaconv 0.5.0: names, signatures, defaults, aliases, errors."""

import inspect
import warnings

import pytest

import jaconv_rs

# jaconv 0.5.0 `__all__` and signatures (from inspect.signature on upstream).
UPSTREAM_SIGNATURES = {
    "hira2kata": "(text, ignore='')",
    "hira2hkata": "(text, ignore='')",
    "kata2hira": "(text, ignore='')",
    "h2z": "(text, ignore='', kana=True, ascii=False, digit=False)",
    "z2h": "(text, ignore='', kana=True, ascii=False, digit=False)",
    "hankaku2zenkaku": "(text, ignore='', kana=True, ascii=False, digit=False)",
    "zenkaku2hankaku": "(text, ignore='', kana=True, ascii=False, digit=False)",
    "han2zen": "(text, ignore='', kana=True, ascii=False, digit=False)",
    "zen2han": "(text, ignore='', kana=True, ascii=False, digit=False)",
    "normalize": "(text, mode='NFKC')",
    "kana2alphabet": "(text)",
    "alphabet2kana": "(text)",
    "kata2alphabet": "(text)",
    "alphabet2kata": "(text)",
    "hiragana2julius": "(text)",
    "enlarge_smallkana": "(text, ignore='')",
    "enlargesmallkana": "(text, ignore='')",
}


def test_all_matches_upstream():
    assert jaconv_rs.__all__ == list(UPSTREAM_SIGNATURES)


@pytest.mark.parametrize("name", list(UPSTREAM_SIGNATURES))
def test_signature_matches_upstream(name):
    fn = getattr(jaconv_rs, name)
    assert str(inspect.signature(fn)) == UPSTREAM_SIGNATURES[name]
    assert fn.__name__ == name


def test_keyword_arguments():
    assert jaconv_rs.h2z(text="ｱabc1", ignore="", kana=True, ascii=True, digit=True) == "アａｂｃ１"
    assert jaconv_rs.z2h("アａ１", ascii=True) == "ｱa１"
    assert jaconv_rs.normalize("ﾃｨﾛ･フィナ〜レ", mode="NFKC") == "ティロ・フィナーレ"


@pytest.mark.parametrize(
    "alias, target",
    [("han2zen", "h2z"), ("hankaku2zenkaku", "h2z"), ("zen2han", "z2h"), ("zenkaku2hankaku", "z2h")],
)
def test_aliases(alias, target):
    for text in ["ｱｲｳabc123", "アイウＡＢＣ１２３"]:
        for kw in [{}, {"ascii": True}, {"digit": True, "kana": False}]:
            assert getattr(jaconv_rs, alias)(text, **kw) == getattr(jaconv_rs, target)(text, **kw)


def test_flags_are_truthy_like_upstream():
    # jaconv uses `if kana:` / `if ascii:`, so any object works.
    assert jaconv_rs.h2z("ｱa", kana=0, ascii=1) == jaconv_rs.h2z("ｱa", kana=False, ascii=True)
    assert jaconv_rs.z2h("アａ", kana=None, ascii="yes") == "アa"


def test_ignore_accepts_iterables_and_none_like_upstream():
    assert jaconv_rs.hira2kata("あい", ignore=["い"]) == "アい"
    assert jaconv_rs.hira2kata("あい", ignore=("あ", "い")) == "あい"
    assert jaconv_rs.hira2kata("あい", ignore=None) == "アイ"


def test_ignore_unknown_char_is_skipped_not_keyerror():
    # Intentional difference: jaconv raises KeyError here.
    assert jaconv_rs.hira2kata("あ", ignore="ン") == "ア"
    assert jaconv_rs.z2h("Ａア", ignore="Ａ") == "Ａｱ"


def test_enlargesmallkana_warns_like_upstream():
    with warnings.catch_warnings(record=True) as w:
        warnings.simplefilter("always")
        assert jaconv_rs.enlargesmallkana("ぁ") == "あ"
    assert [(x.category, str(x.message)) for x in w] == [
        (
            UserWarning,
            "`enlargesmallkana` is deprecated and will be removed in future versions. "
            "Use `enlarge_smallkana` instead.",
        )
    ]


@pytest.mark.parametrize("mode", ["nfkc", "XYZ", ""])
def test_normalize_invalid_mode(mode):
    with pytest.raises(ValueError, match="invalid normalization form"):
        jaconv_rs.normalize("a", mode)


def test_version_is_exposed():
    import importlib.metadata

    assert jaconv_rs.__version__ == importlib.metadata.version("jaconv-rs")
