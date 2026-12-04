interface RateSource {
  rate: () => number;
}

class Local {
  rate(): number { return 1; }
}

class Remote {
  rate(): number { return 2; }
}

export function total(extra: RateSource): number {
  return extra.rate() + new Local().rate() + new Remote().rate();
}
