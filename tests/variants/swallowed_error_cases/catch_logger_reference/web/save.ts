export function save(data: Promise<void>) {
  return data.catch(console.error);
}
