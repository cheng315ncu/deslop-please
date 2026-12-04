interface RateSource {
  rate(): number;
}

const fixed: RateSource = { rate() { return 1; } };
const doubled: RateSource = { rate: () => 2 };

export function total(): number {
  return fixed.rate() + doubled.rate();
}
