export function bad(data: Promise<number>) {
  return data.catch(() => {});
}

export function nearest(data: Promise<number>) {
  return data.catch((cause) => { throw new Error("could not read", { cause }); });
}
