interface Handler {
  (request: string): number;
}

const measure: Handler = (request) => request.length;
const double: Handler = (request) => request.length * 2;

export function total(): number {
  return measure("a") + double("b");
}
