"use client";

import { useState, type FormEvent } from "react";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useI18n } from "@/lib/i18n/provider";

import { useProbe, type ProbeState } from "./use-probe";

const DEFAULT_MESSAGE = "Dibond 3mm";

export function ProbeCard() {
  const { messages: t } = useI18n();
  const { state, run } = useProbe();
  const [message, setMessage] = useState(DEFAULT_MESSAGE);

  function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    void run(message);
  }

  return (
    <section
      aria-labelledby="probe-heading"
      className="flex flex-col gap-3 rounded-md border border-border bg-card p-4"
    >
      <div className="flex flex-col gap-1">
        <h2 id="probe-heading" className="text-sm font-semibold">
          {t.probeSectionLabel}
        </h2>
        <p className="text-sm text-muted-foreground">{t.probeDescription}</p>
      </div>

      <form onSubmit={onSubmit} className="flex flex-wrap items-end gap-2">
        <label className="flex flex-1 flex-col gap-1 text-sm">
          <span className="text-muted-foreground">{t.probeInputLabel}</span>
          <Input
            value={message}
            onChange={(event) => setMessage(event.target.value)}
            dir="ltr"
          />
        </label>
        <Button type="submit" disabled={state.status === "running"}>
          {t.probeSubmitLabel}
        </Button>
      </form>

      <div
        aria-live="polite"
        data-testid="probe-status"
        className="text-sm text-muted-foreground"
      >
        <ProbeStatus state={state} />
      </div>
    </section>
  );
}

function ProbeStatus({ state }: { state: ProbeState }) {
  const { messages: t } = useI18n();

  if (state.status === "idle") {
    return <p>{t.probeIdleLabel}</p>;
  }

  if (state.status === "running") {
    return <p>{t.probeRunningLabel}</p>;
  }

  if (state.status === "error") {
    return (
      <p role="alert">
        {state.code === "IPC_UNAVAILABLE"
          ? t.probeUnavailableMessage
          : `${t.probeErrorLabel} ${state.code}: ${state.detail}`}
      </p>
    );
  }

  return (
    <dl className="grid grid-cols-1 gap-x-6 gap-y-2 sm:grid-cols-[max-content_1fr]">
      <dt>{t.probeResultMessageLabel}</dt>
      <dd>
        <bdi dir="ltr">{state.result.message}</bdi>
      </dd>
      <dt>{t.probeResultCharCountLabel}</dt>
      <dd className="tabular-nums">{state.result.charCount}</dd>
    </dl>
  );
}
