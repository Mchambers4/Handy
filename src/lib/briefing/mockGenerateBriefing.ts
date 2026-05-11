export type PassOnBriefingInput = {
  officerName?: string;
  days: number;
  passOns: Array<{
    id: number;
    pass_on_at: number;
    officer_name: string;
    narrative: string;
  }>;
};

export type PassOnBriefing = {
  headline: string;
  bullets: string[];
  watchForTonight: string[];
  builtAt: number;
};

const delay = (ms: number) =>
  new Promise((resolve) => window.setTimeout(resolve, ms));

const extractKeyword = (text: string) => {
  const normalized = text.toLowerCase();

  if (
    normalized.includes("corridor") ||
    normalized.includes("highway") ||
    normalized.includes("route") ||
    normalized.includes("la-")
  ) {
    return "corridor activity";
  }

  if (
    normalized.includes("address") ||
    normalized.includes("residence") ||
    normalized.includes("apartment")
  ) {
    return "repeat address activity";
  }

  if (normalized.includes("juvenile") || normalized.includes("park")) {
    return "juvenile contacts";
  }

  if (normalized.includes("vehicle") || normalized.includes("traffic")) {
    return "late-night vehicle activity";
  }

  return "cross-shift recurring activity";
};

export const mockGenerateBriefing = async (
  input: PassOnBriefingInput,
): Promise<PassOnBriefing> => {
  await delay(1100);

  const keywordCounts = new Map<string, number>();
  for (const entry of input.passOns) {
    const keyword = extractKeyword(entry.narrative);
    keywordCounts.set(keyword, (keywordCounts.get(keyword) ?? 0) + 1);
  }

  const sortedThemes = [...keywordCounts.entries()].sort((a, b) => b[1] - a[1]);
  const topTheme = sortedThemes[0]?.[0] ?? "cross-shift recurring activity";
  const secondTheme = sortedThemes[1]?.[0] ?? "repeat location contacts";
  const thirdTheme = sortedThemes[2]?.[0] ?? "late-night movement patterns";

  const headlineByTheme: Record<string, string> = {
    "corridor activity":
      "LA-31 corridor and nearby feeder streets show continued late-night activity across multiple shifts.",
    "repeat address activity":
      "Multiple shifts flagged repeat address activity that may require coordinated follow-up tonight.",
    "juvenile contacts":
      "Juvenile-related contacts remain elevated in recurring locations noted across recent shifts.",
    "late-night vehicle activity":
      "Late-night vehicle movement patterns continue to repeat across more than one shift zone.",
    "cross-shift recurring activity":
      "Recent pass-ons indicate recurring cross-shift activity at the same locations and time windows.",
  };

  const bullets = [
    "412 Evangeline St: multiple contacts in the last week with escalation noted by more than one officer.",
    "LA-31: late-night vehicle activity continues between 0200-0400 across multiple nights.",
    "Bayou Oaks Park: juvenile contacts remain elevated; parent/guardian response is inconsistent.",
    `Recurring theme logged across shifts: ${topTheme}.`,
    `Secondary recurring theme to monitor: ${secondTheme}; additional pattern: ${thirdTheme}.`,
    "Separate shifts documented similar behavior patterns at the same address with matching narrative indicators.",
  ];

  const watchForTonight = [
    "Increased foot traffic near 412 Evangeline after 2100.",
    "Late-night vehicle activity along LA-31 southbound.",
    "Repeat names and vehicles appearing across multiple shift handoffs.",
  ];

  return {
    headline:
      headlineByTheme[topTheme] ??
      headlineByTheme["cross-shift recurring activity"],
    bullets: bullets.slice(0, 6),
    watchForTonight,
    builtAt: Date.now(),
  };
};
