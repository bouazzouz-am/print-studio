"use client";

import { Button } from "@/components/ui/button";
import { ProbeCard } from "@/features/bindings-proof/probe-card";
import { useI18n } from "@/lib/i18n/provider";
import { LOCALE_LABELS, LOCALES } from "@/lib/i18n/types";

export default function Home() {
  const { locale, direction, messages: t, setLocale } = useI18n();
  const directionLabel =
    direction === "rtl" ? t.directionRtlLabel : t.directionLtrLabel;

  return (
    <main
      lang={locale}
      dir={direction}
      className="mx-auto flex w-full max-w-2xl flex-1 flex-col gap-6 px-6 py-10 text-start"
    >
      <header className="flex flex-col gap-2 border-b border-border pb-4">
        <p className="text-xs font-medium uppercase tracking-wide text-muted-foreground">
          Print Studio
        </p>
        <h1 className="text-2xl font-semibold tracking-tight">
          {t.proofTitle}
        </h1>
        <p className="text-sm leading-6 text-muted-foreground">
          {t.proofDescription}
        </p>
      </header>

      <section
        aria-labelledby="language-heading"
        className="flex flex-col gap-3"
      >
        <h2 id="language-heading" className="text-sm font-semibold">
          {t.languageLabel}
        </h2>
        <div
          role="group"
          aria-label={t.languageLabel}
          className="flex flex-wrap gap-2"
        >
          {LOCALES.map((option) => (
            <Button
              key={option}
              type="button"
              variant={locale === option ? "default" : "outline"}
              aria-pressed={locale === option}
              onClick={() => setLocale(option)}
            >
              <span lang={option}>{LOCALE_LABELS[option]}</span>
            </Button>
          ))}
        </div>
      </section>

      <section
        aria-live="polite"
        className="rounded-md border border-border bg-card p-4"
      >
        <dl className="grid grid-cols-1 gap-x-6 gap-y-2 text-sm sm:grid-cols-[max-content_1fr]">
          <dt className="text-muted-foreground">{t.currentLocaleLabel}</dt>
          <dd lang={locale}>{LOCALE_LABELS[locale]}</dd>
          <dt className="text-muted-foreground">{t.directionLabel}</dt>
          <dd>{directionLabel}</dd>
        </dl>
      </section>

      <section aria-labelledby="formats-heading" className="flex flex-col gap-3">
        <h2 id="formats-heading" className="text-sm font-semibold">
          {t.formatsSectionLabel}
        </h2>
        <dl className="grid grid-cols-1 gap-x-6 gap-y-2 rounded-md border border-border bg-card p-4 text-sm sm:grid-cols-[max-content_1fr]">
          <dt className="text-muted-foreground">{t.amountLabel}</dt>
          <dd>
            <bdi dir="ltr" className="tabular-nums">
              {t.sampleAmount}
            </bdi>
          </dd>
          <dt className="text-muted-foreground">{t.dateLabel}</dt>
          <dd>
            <bdi dir="ltr" className="tabular-nums">
              {t.sampleDate}
            </bdi>
          </dd>
          <dt className="text-muted-foreground">{t.quantityLabel}</dt>
          <dd>
            <bdi dir="ltr" className="tabular-nums">
              {t.sampleQuantity}
            </bdi>
          </dd>
          <dt className="text-muted-foreground">{t.mixedTextLabel}</dt>
          <dd>
            <bdi dir="ltr">{t.sampleMixedText}</bdi>
          </dd>
        </dl>
      </section>

      <ProbeCard />

      <p className="text-sm text-muted-foreground">{t.persistenceNote}</p>
    </main>
  );
}
