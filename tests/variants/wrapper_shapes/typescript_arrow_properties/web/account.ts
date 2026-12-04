export class Account {
  private balance: number = 0;
  getBalance = (): number => this.balance;
  value = (): number => this.balance;
  total = (): number => this.balance;
  more = (): number => this.balance;
}
