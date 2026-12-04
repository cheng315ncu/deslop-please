import assert from "node:assert/strict";
import { mock, test } from "node:test";
import { total } from "./compute.ts";

test("asserts a canned response", () => {
  assert.equal(total(3), 4);
});

test("checks the production result", () => {
  assert.equal(total(3), 4);
});
