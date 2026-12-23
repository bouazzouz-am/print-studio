import { DEFAULT_LOCALE, isLocale, type Locale } from "./types";

export const LOCALE_STORAGE_KEY = "print-studio.locale";

let memoryLocale: Locale = DEFAULT_LOCALE;
const listeners = new Set<() => void>();

function notifyListeners(): void {
  listeners.forEach((notify) => notify());
}

export function getLocaleSnapshot(): Locale {
  if (typeof window === "undefined") {
    return DEFAULT_LOCALE;
  }

  try {
    const stored = window.localStorage.getItem(LOCALE_STORAGE_KEY);
    if (isLocale(stored)) {
      return stored;
    }
  } catch {
    return memoryLocale;
  }

  return memoryLocale;
}

export function getServerLocaleSnapshot(): Locale {
  return DEFAULT_LOCALE;
}

export function subscribeLocale(listener: () => void): () => void {
  listeners.add(listener);

  if (typeof window === "undefined") {
    return () => {
      listeners.delete(listener);
    };
  }

  const handleStorage = (event: StorageEvent) => {
    if (event.key !== null && event.key !== LOCALE_STORAGE_KEY) {
      return;
    }

    memoryLocale = isLocale(event.newValue) ? event.newValue : DEFAULT_LOCALE;
    notifyListeners();
  };

  window.addEventListener("storage", handleStorage);

  return () => {
    listeners.delete(listener);
    window.removeEventListener("storage", handleStorage);
  };
}

export function persistLocale(locale: Locale): void {
  memoryLocale = locale;

  if (typeof window !== "undefined") {
    try {
      window.localStorage.setItem(LOCALE_STORAGE_KEY, locale);
    } catch {
      // Storage can be unavailable; the in-memory choice still applies for this session.
    }
  }

  notifyListeners();
}
