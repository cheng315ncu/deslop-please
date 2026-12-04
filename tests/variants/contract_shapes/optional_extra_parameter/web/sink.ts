interface Sink {
  write(line: string): void;
}

class Console {
  write(line: string): void { console.log(line); }
}

class Tagged {
  write(line: string, tag?: number): void { console.log(line, tag); }
}

export function emit(sink: Sink): void {
  sink.write("x");
  new Console().write("a");
  new Tagged().write("b");
}
