export const LOCALES = ["fr", "ar"] as const;

export type Locale = (typeof LOCALES)[number];

export type Direction = "ltr" | "rtl";

export const DEFAULT_LOCALE: Locale = "fr";

export const LOCALE_DIRECTION: Record<Locale, Direction> = {
  fr: "ltr",
  ar: "rtl",
};

export const LOCALE_LABELS: Record<Locale, string> = {
  fr: "Français",
  ar: "العربية",
};

export function isLocale(value: unknown): value is Locale {
  return value === "fr" || value === "ar";
}

export interface Messages {
  proofTitle: string;
  proofDescription: string;
  languageLabel: string;
  currentLocaleLabel: string;
  directionLabel: string;
  directionLtrLabel: string;
  directionRtlLabel: string;
  formatsSectionLabel: string;
  amountLabel: string;
  dateLabel: string;
  quantityLabel: string;
  mixedTextLabel: string;
  sampleAmount: string;
  sampleDate: string;
  sampleQuantity: string;
  sampleMixedText: string;
  persistenceNote: string;
  probeSectionLabel: string;
  probeDescription: string;
  probeInputLabel: string;
  probeSubmitLabel: string;
  probeIdleLabel: string;
  probeRunningLabel: string;
  probeResultMessageLabel: string;
  probeResultCharCountLabel: string;
  probeErrorLabel: string;
  probeUnavailableMessage: string;
}
