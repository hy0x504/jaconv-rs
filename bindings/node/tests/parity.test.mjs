// Parity tests: call the bindings on every case in tests/fixtures/*.json.
//
// The fixtures were produced by running upstream jaconv 0.5.0. Their `args` use jaconv's
// keyword argument names, which are also the option names here, so they are passed as-is
// (`normalize` takes `mode` as its second argument). Cases where upstream raised (KeyError
// on an unknown `ignore` char) are skipped.

import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

import * as jaconv from "../index.js";

const FIXTURES = new URL("../../../tests/fixtures/", import.meta.url);
const NAMES = readdirSync(FIXTURES)
  .filter((file) => file.endsWith(".json"))
  .map((file) => file.slice(0, -".json".length))
  .sort();

let total = 0;

test("fixtures are found", () => {
  assert.equal(NAMES.length, 12);
});

for (const name of NAMES) {
  test(`parity: ${name}`, (t) => {
    const cases = JSON.parse(readFileSync(new URL(`${name}.json`, FIXTURES), "utf8"));
    const call =
      name === "normalize"
        ? (c) => jaconv.normalize(c.input, c.args.mode)
        : (c) => jaconv[name](c.input, c.args);
    let ran = 0;
    const fails = [];
    for (const c of cases) {
      if (c.error) continue;
      ran += 1;
      const got = call(c);
      if (got !== c.expected) fails.push({ ...c, got });
    }
    total += ran;
    t.diagnostic(`${ran - fails.length}/${ran} match`);
    assert.deepEqual(fails.slice(0, 10), [], `${fails.length}/${ran} mismatches`);
  });
}

test("every non-error case ran", () => {
  assert.equal(total, 26141); // update when the fixtures are regenerated
});
