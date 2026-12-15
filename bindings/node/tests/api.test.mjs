// API tests: names, options, defaults, aliases, errors, and the differences from jaconv.

import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { test } from "node:test";

import * as jaconv from "../index.js";

// jaconv 0.5.0 `__all__`, without the deprecated `enlargesmallkana`.
const FUNCTIONS = [
  "hira2kata",
  "hira2hkata",
  "kata2hira",
  "h2z",
  "z2h",
  "hankaku2zenkaku",
  "zenkaku2hankaku",
  "han2zen",
  "zen2han",
  "normalize",
  "kana2alphabet",
  "alphabet2kana",
  "kata2alphabet",
  "alphabet2kata",
  "hiragana2julius",
  "enlarge_smallkana",
];
const WITH_OPTIONS = [
  "hira2kata",
  "hira2hkata",
  "kata2hira",
  "enlarge_smallkana",
  "h2z",
  "han2zen",
  "hankaku2zenkaku",
  "z2h",
  "zen2han",
  "zenkaku2hankaku",
];

test("exports every jaconv function except the deprecated enlargesmallkana", () => {
  const exported = Object.entries(createRequire(import.meta.url)("../index.js"))
    .filter(([, value]) => typeof value === "function")
    .map(([name]) => name);
  assert.deepEqual(exported.sort(), [...FUNCTIONS].sort());
  assert.equal(jaconv.enlargesmallkana, undefined);
});

test("options and defaults", () => {
  assert.equal(jaconv.hira2kata("ともえまみ"), "トモエマミ");
  assert.equal(jaconv.hira2kata("ともえまみ", { ignore: "み" }), "トモエマみ");
  assert.equal(jaconv.h2z("ｱabc1"), "アabc1");
  assert.equal(jaconv.h2z("ｱabc1", { ascii: true, digit: true }), "アａｂｃ１");
  assert.equal(jaconv.h2z("ｱabc1", { kana: false, digit: true }), "ｱabc１");
  assert.equal(jaconv.z2h("アａ１", { ascii: true }), "ｱa１");
  assert.equal(jaconv.normalize("ﾃｨﾛ･フィナ〜レ"), "ティロ・フィナーレ");
  assert.equal(jaconv.normalize("が", "NFD"), "が");
});

test("undefined and null options mean the defaults", () => {
  for (const options of [undefined, null, {}, { kana: undefined, ignore: undefined }]) {
    assert.equal(jaconv.h2z("ｱa", options), "アa");
  }
  assert.equal(jaconv.normalize("ａ", undefined), "a");
});

test("aliases", () => {
  const aliases = { han2zen: "h2z", hankaku2zenkaku: "h2z", zen2han: "z2h", zenkaku2hankaku: "z2h" };
  for (const [alias, target] of Object.entries(aliases)) {
    for (const text of ["ｱｲｳabc123", "アイウＡＢＣ１２３"]) {
      for (const options of [undefined, { ascii: true }, { digit: true, kana: false }, { ignore: "ｱア" }]) {
        assert.equal(jaconv[alias](text, options), jaconv[target](text, options));
      }
    }
  }
});

test("difference from jaconv: an unknown char in `ignore` is skipped, not a KeyError", () => {
  assert.equal(jaconv.hira2kata("あ", { ignore: "ン" }), "ア");
  assert.equal(jaconv.z2h("Ａア", { ignore: "Ａ" }), "Ａｱ");
});

test("difference from jaconv: options are an object, anything else throws a TypeError", () => {
  for (const name of WITH_OPTIONS) {
    // Python's positional `ignore` and iterables would otherwise be ignored silently.
    for (const options of ["あ", "", ["あ"], 1, true, () => {}]) {
      assert.throws(() => jaconv[name]("あい", options), {
        name: "TypeError",
        message: /`options` must be an object/,
      });
    }
  }
});

test("difference from jaconv: option values are type-checked", () => {
  assert.throws(() => jaconv.hira2kata("あ", { ignore: ["あ"] }), {
    name: "TypeError",
    message: "`ignore` must be a string",
  });
  for (const flag of ["kana", "ascii", "digit"]) {
    for (const value of [0, 1, "yes", null]) {
      assert.throws(() => jaconv.h2z("ｱ", { [flag]: value }), {
        name: "TypeError",
        message: `\`${flag}\` must be a boolean`,
      });
    }
  }
});

test("difference from jaconv: lone surrogates throw a TypeError", () => {
  for (const name of FUNCTIONS) {
    for (const text of ["\ud800", "あ\udc00い", "\udc00\ud800"]) {
      assert.throws(() => jaconv[name](text), {
        name: "TypeError",
        message: /`text` contains a lone surrogate/,
      });
    }
  }
  assert.throws(() => jaconv.hira2kata("あ", { ignore: "\ud800" }), {
    name: "TypeError",
    message: /`ignore` contains a lone surrogate/,
  });
});

test("valid surrogate pairs, U+FFFD, NUL and empty strings are kept", () => {
  for (const text of ["𠮷野家😀", "�", "a\0b", ""]) {
    assert.equal(jaconv.hira2kata(text), text);
  }
});

test("non-string text throws a TypeError", () => {
  for (const name of FUNCTIONS) {
    for (const text of [undefined, null, 1, ["あ"], new String("あ")]) {
      assert.throws(() => jaconv[name](text), { name: "TypeError", message: "`text` must be a string" });
    }
  }
});

test("an invalid normalization form throws a RangeError", () => {
  for (const mode of ["nfkc", "XYZ", ""]) {
    assert.throws(() => jaconv.normalize("a", mode), {
      name: "RangeError",
      message: "invalid normalization form",
    });
  }
  assert.throws(() => jaconv.normalize("a", { mode: "NFC" }), {
    name: "TypeError",
    message: "`mode` must be a string",
  });
});

test("an exception thrown by an option getter is passed on", () => {
  const options = {
    get ignore() {
      throw new SyntaxError("from getter");
    },
  };
  assert.throws(() => jaconv.hira2kata("あ", options), { name: "SyntaxError", message: "from getter" });
});
