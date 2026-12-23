"use client";

import { useCallback, useState } from "react";

import { probeService as defaultProbeService } from "@/lib/adapters/probe";
import {
  ProbeError,
  type ProbeResult,
  type ProbeService,
} from "@/lib/services/probe";

export type ProbeState =
  | { status: "idle" }
  | { status: "running" }
  | { status: "success"; result: ProbeResult }
  | { status: "error"; code: string; detail: string };

/**
 * Hook owning the probe call state. Accepts a service implementation so tests
 * can inject a fake; components only see this hook.
 */
export function useProbe(service: ProbeService = defaultProbeService) {
  const [state, setState] = useState<ProbeState>({ status: "idle" });

  const run = useCallback(
    async (message: string) => {
      setState({ status: "running" });
      try {
        const result = await service.runProbe({ message });
        setState({ status: "success", result });
      } catch (error) {
        if (error instanceof ProbeError) {
          setState({ status: "error", code: error.code, detail: error.message });
        } else {
          setState({
            status: "error",
            code: "UNEXPECTED",
            detail: error instanceof Error ? error.message : "",
          });
        }
      }
    },
    [service],
  );

  return { state, run };
}
