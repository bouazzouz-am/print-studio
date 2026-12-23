/**
 * Service contract for the M0-P3.20 bindings probe.
 *
 * Features depend on this contract, never on the generated bindings; the only
 * code that imports `@/lib/bindings` is the adapter in `src/lib/adapters/`.
 */
export interface ProbeRequest {
  message: string;
}

export interface ProbeResult {
  message: string;
  charCount: number;
}

/**
 * Error codes surfaced by the probe service.
 *
 * The first two mirror the Rust `ErrorCode` union; `IPC_UNAVAILABLE` is added
 * by the adapter when the Tauri runtime is not reachable (for example in a
 * browser-only preview).
 */
export type ProbeErrorCode =
  | "PROBE_EMPTY_MESSAGE"
  | "INTERNAL"
  | "IPC_UNAVAILABLE";

export class ProbeError extends Error {
  readonly code: ProbeErrorCode;

  constructor(code: ProbeErrorCode, message: string) {
    super(message);
    this.name = "ProbeError";
    this.code = code;
  }
}

export interface ProbeService {
  runProbe(request: ProbeRequest): Promise<ProbeResult>;
}
