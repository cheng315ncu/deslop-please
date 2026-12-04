interface Shape {
  width(): number;
  height(): number;
  depth(): number;
  label(): number;
}

export class Square implements Shape {
  private side: number = 1;
  width(): number { return this.side; }
  height(): number { return this.side; }
  depth(): number { return this.side; }
  label(): number { return this.side; }
}
