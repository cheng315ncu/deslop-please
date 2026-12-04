import { expect, test, vi } from "vitest";

test("direct mock invoke", () => {
  const callback = vi.fn();
  callback();
  expect(callback).toHaveBeenCalled();
});
