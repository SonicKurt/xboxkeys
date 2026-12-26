/** One color for each player, as on the app icon. Full class names, so that Tailwind finds them. */
export const playerDots = ["bg-blue-500", "bg-red-500", "bg-green-500", "bg-amber-500"] as const;

export const playerNames = (indexes: number[]) => indexes.map((index) => `Player ${index + 1}`);

/** Such as "A, B, and C". */
export const listNames = (names: string[]) => new Intl.ListFormat("en").format(names);

export const playerList = (indexes: number[]) => listNames(playerNames(indexes));
