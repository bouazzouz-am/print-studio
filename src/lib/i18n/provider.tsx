"use client";

import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useSyncExternalStore,
  type ReactNode,
} from "react";

import { DirectionProvider } from "@/components/ui/direction";

import { catalogs } from "./catalogs";
import {
  getLocaleSnapshot,
  getServerLocaleSnapshot,
  persistLocale,
  subscribeLocale,
} from "./locale-store";
import {
  LOCALE_DIRECTION,
  type Direction,
  type Locale,
  type Messages,
} from "./types";

interface I18nContextValue {
  locale: Locale;
  direction: Direction;
  messages: Messages;
  setLocale: (locale: Locale) => void;
}

const I18nContext = createContext<I18nContextValue | null>(null);

export function I18nProvider({ children }: { children: ReactNode }) {
  const locale = useSyncExternalStore(
    subscribeLocale,
    getLocaleSnapshot,
    getServerLocaleSnapshot,
  );
  const direction = LOCALE_DIRECTION[locale];
  const messages = catalogs[locale];

  useEffect(() => {
    document.documentElement.lang = locale;
    document.documentElement.dir = direction;
  }, [locale, direction]);

  const setLocale = useCallback((nextLocale: Locale) => {
    persistLocale(nextLocale);
  }, []);

  const value = useMemo<I18nContextValue>(
    () => ({ locale, direction, messages, setLocale }),
    [locale, direction, messages, setLocale],
  );

  return (
    <I18nContext.Provider value={value}>
      <DirectionProvider direction={direction}>{children}</DirectionProvider>
    </I18nContext.Provider>
  );
}

export function useI18n(): I18nContextValue {
  const context = useContext(I18nContext);

  if (context === null) {
    throw new Error("useI18n must be used within I18nProvider");
  }

  return context;
}
