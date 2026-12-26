/** One color for each player, as on the app icon. Full class names, so that Tailwind finds them. */
export const playerDots = ["bg-blue-500", "bg-red-500", "bg-green-500", "bg-amber-500"] as const;

export function playerList(indexes: number[]): string {
  const names = indexes.map((index) => `Player ${index + 1}`);
  return new Intl.ListFormat("en").format(names);
}
