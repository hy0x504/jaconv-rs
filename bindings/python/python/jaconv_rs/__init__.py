"""Japanese character converter: Rust port of jaconv 0.5.0.

Drop-in replacement for jaconv (``import jaconv_rs as jaconv``): same function
names, parameter names, keyword arguments, defaults and aliases.

Difference from jaconv: a character in ``ignore`` that is not in the conversion
table is skipped instead of raising KeyError.
"""

from ._jaconv_rs import (
    __all__,
    __version__,
    alphabet2kana,
    alphabet2kata,
    enlarge_smallkana,
    enlargesmallkana,
    h2z,
    han2zen,
    hankaku2zenkaku,
    hira2hkata,
    hira2kata,
    hiragana2julius,
    kana2alphabet,
    kata2alphabet,
    kata2hira,
    normalize,
    z2h,
    zen2han,
    zenkaku2hankaku,
)
