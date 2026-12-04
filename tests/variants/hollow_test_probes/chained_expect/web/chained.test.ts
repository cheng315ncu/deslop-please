import { expect, test } from "vitest";
import { load, total } from "./compute.ts";

test("negated matcher", () => {
  expect(total(1)).not.toBe(3);
});

test("rejected promise", async () => {
  await expect(load(-1)).rejects.toThrow();
});

test("resolved promise", async () => {
  await expect(load(1)).resolves.toBe(1);
});
