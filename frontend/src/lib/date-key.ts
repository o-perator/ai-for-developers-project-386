export function dateKey(date: Date) {
  return date.toISOString().slice(0, 10);
}
