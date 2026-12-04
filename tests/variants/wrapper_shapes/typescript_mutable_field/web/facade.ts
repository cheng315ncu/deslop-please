class Store {
  private count = 0;
  get(key: number): number { return this.count + key; }
  put(key: number): void { this.count = this.count * key; }
  size(): number { return this.count * 2; }
  clear(): void { this.count = this.count * 0; }
}

export class Facade {
  private store = new Store();
  get(key: number): number { return this.store.get(key); }
  put(key: number): void { this.store.put(key); }
  size(): number { return this.store.size(); }
  clear(): void { this.store.clear(); }
}
