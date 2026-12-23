import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";

import Home from "@/app/page";
import { useDirection } from "@/components/ui/direction";

import { ar } from "./catalogs/ar";
import { fr } from "./catalogs/fr";
import { LOCALE_STORAGE_KEY, persistLocale } from "./locale-store";
import { I18nProvider, useI18n } from "./provider";

const WESTERN_DIGITS = /[0-9]/;
const ARABIC_INDIC_DIGITS = /[\u0660-\u0669\u06f0-\u06f9]/;

function ProviderProbe() {
  const { locale, direction, messages, setLocale } = useI18n();
  const baseUiDirection = useDirection();

  return (
    <div>
      <p data-testid="title">{messages.proofTitle}</p>
      <p data-testid="locale">{locale}</p>
      <p data-testid="direction">{direction}</p>
      <p data-testid="base-ui-direction">{baseUiDirection}</p>
      <button type="button" onClick={() => setLocale("ar")}>
        AR
      </button>
      <button type="button" onClick={() => setLocale("fr")}>
        FR
      </button>
    </div>
  );
}

beforeEach(() => {
  window.localStorage.clear();
  persistLocale("fr");
  document.documentElement.lang = "fr";
  document.documentElement.dir = "ltr";
});

describe("client-side i18n proof", () => {
  it("restores the per-user locale and applies RTL through DirectionProvider", () => {
    window.localStorage.setItem(LOCALE_STORAGE_KEY, "ar");

    render(
      <I18nProvider>
        <ProviderProbe />
      </I18nProvider>,
    );

    expect(screen.getByTestId("title")).toHaveTextContent(ar.proofTitle);
    expect(screen.getByTestId("locale")).toHaveTextContent("ar");
    expect(screen.getByTestId("direction")).toHaveTextContent("rtl");
    expect(screen.getByTestId("base-ui-direction")).toHaveTextContent("rtl");
    expect(document.documentElement.lang).toBe("ar");
    expect(document.documentElement.dir).toBe("rtl");
  });

  it("switches language and direction on the proof page without route prefixes", () => {
    render(
      <I18nProvider>
        <Home />
      </I18nProvider>,
    );

    expect(
      screen.getByRole("heading", { name: fr.proofTitle }),
    ).toBeInTheDocument();
    expect(document.documentElement.lang).toBe("fr");
    expect(document.documentElement.dir).toBe("ltr");
    expect(screen.getByText("12 500 DA")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "العربية" }));

    expect(
      screen.getByRole("heading", { name: ar.proofTitle }),
    ).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "العربية" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    expect(screen.getByRole("button", { name: "Français" })).toHaveAttribute(
      "aria-pressed",
      "false",
    );
    expect(document.documentElement.lang).toBe("ar");
    expect(document.documentElement.dir).toBe("rtl");
    expect(window.localStorage.getItem(LOCALE_STORAGE_KEY)).toBe("ar");
    expect(window.location.pathname).toBe("/");

    fireEvent.click(screen.getByRole("button", { name: "Français" }));

    expect(
      screen.getByRole("heading", { name: fr.proofTitle }),
    ).toBeInTheDocument();
    expect(document.documentElement.lang).toBe("fr");
    expect(document.documentElement.dir).toBe("ltr");
    expect(window.localStorage.getItem(LOCALE_STORAGE_KEY)).toBe("fr");
  });

  it("keeps Western digits in both bundled catalogs", () => {
    for (const catalog of [fr, ar]) {
      const text = Object.values(catalog).join(" ");

      expect(text).toMatch(WESTERN_DIGITS);
      expect(text).not.toMatch(ARABIC_INDIC_DIGITS);
    }
  });
});
