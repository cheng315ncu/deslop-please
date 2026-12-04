export function a(cfg: { v: number }): number {
  return b(cfg);
}

function b(cfg: { v: number }): number {
  return c(cfg);
}

function c(cfg: { v: number }): number {
  return d(cfg);
}

function d({ v }: { v: number }): number {
  return v * 2;
}
