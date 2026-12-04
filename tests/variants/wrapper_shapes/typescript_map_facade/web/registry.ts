export class Registry {
  private inner: Map<string, number> = new Map();
  get(key: string): number | undefined { return this.inner.get(key); }
  set(key: string, value: number): void { this.inner.set(key, value); }
  has(key: string): boolean { return this.inner.has(key); }
  delete(key: string): boolean { return this.inner.delete(key); }
}
