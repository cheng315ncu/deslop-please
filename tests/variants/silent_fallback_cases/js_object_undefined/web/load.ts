export function settings(data: Promise<object>) {
  return data.catch(() => ({}));
}

export function profile(data: Promise<object>) {
  return data.catch(() => undefined);
}
