type RateSource = {
  rate(): number;
};

class Local {
  rate(): number { return 1; }
}

export function total(source: RateSource): number {
  return source.rate() + new Local().rate();
}
