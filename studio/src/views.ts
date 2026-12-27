import type { View } from "./viewer";

export const VIEWS: View[] = ["threeQuarter", "front", "back", "left", "right", "top", "bottom"];
export const KEYS: Record<string, View> = { "1": "front", "2": "back", "3": "left", "4": "right", "5": "top", "6": "bottom", "0": "threeQuarter" };
