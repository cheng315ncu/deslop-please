export class Account {
  balance: number = 0;
  static create(): Account { return new Account(); }
  getBalance(): number { return this.balance; }
  value(): number { return this.balance; }
  total(): number { return this.balance; }
}
