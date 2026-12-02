export function bad(data: Promise<number[]>) {
  return data.catch(() => []);
}

export function nearest(stock: Map<string, number>, key: string) {
  return stock.get(key) ?? 0;
}
