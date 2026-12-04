export function run(a: boolean, b: boolean, c: boolean) {
  return a && b && c;
}

export abstract class Job {
  run(a: boolean, b: boolean, c: boolean) {
    return a || b || c;
  }
}

export const first = {
  run(a: boolean, b: boolean, c: boolean) {
    return a && b && !c;
  },
};

export const second = {
  run(a: boolean, b: boolean, c: boolean) {
    return a || b || !c;
  },
};

export class Panel {
  toggle = (a: boolean, b: boolean, c: boolean) => a && b && c;
  pair = (a: boolean, b: boolean) => a && b;
}
