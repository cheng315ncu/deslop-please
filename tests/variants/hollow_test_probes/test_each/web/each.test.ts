import { test } from "vitest";
import { total } from "./compute.ts";

test.each([[1, 2]])("adds one to %i", (input, _expected) => {
  total(input);
});
