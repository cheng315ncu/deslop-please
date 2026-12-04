interface Mapper<T> {
  map(value: T): T;
}

class Upper {
  map(value: string): string { return value.toUpperCase(); }
}

class Lower {
  map(value: string): string { return value.toLowerCase(); }
}

export function apply(mapper: Mapper<string>): string {
  return mapper.map("a") + new Upper().map("b") + new Lower().map("c");
}
