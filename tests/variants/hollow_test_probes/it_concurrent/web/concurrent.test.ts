import { it } from "vitest";
import { total } from "./compute.ts";

it.concurrent("adds one", () => {
  total(1);
});
