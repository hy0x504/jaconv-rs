// Type tests, checked by `tsc -p tests` and never run. Each `@ts-expect-error` line must
// be a type error.

import { enlarge_smallkana, h2z, hira2kata, kana2alphabet, normalize, zen2han } from "../index.js";
import type { IgnoreOptions, WidthOptions } from "../index.js";

const ignore: IgnoreOptions = { ignore: "あ" };
const width: WidthOptions = { ignore: "ｱ", kana: true, ascii: false, digit: false };

export const results: string[] = [
  hira2kata("あ"),
  hira2kata("あ", ignore),
  enlarge_smallkana("ぁ", {}),
  h2z("ｱ", width),
  zen2han("ア", { digit: true }),
  normalize("ａ"),
  normalize("ａ", "NFD"),
  kana2alphabet("あ"),
];

// @ts-expect-error `ignore` goes in the options object
hira2kata("あ", "あ");
// @ts-expect-error `hira2kata` has no `kana` option
hira2kata("あ", { kana: true });
// @ts-expect-error flags are booleans
h2z("ｱ", { kana: 1 });
// @ts-expect-error unknown normalization form
normalize("a", "nfkc");
// @ts-expect-error text is required
kana2alphabet();
