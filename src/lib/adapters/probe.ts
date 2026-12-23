import { commands } from "@/lib/bindings";

import {
  ProbeError,
  type ProbeRequest,
  type ProbeResult,
  type ProbeService,
} from "@/lib/services/probe";

/**
 * Tauri adapter implementing {@link ProbeService} through the generated
 * bindings (ADR-002). This is the only module that imports the bindings.
 */
async function invokeProbe(message: string) {
  try {
    return await commands.probeMessage({ message });
  } catch (error) {
    throw new ProbeError(
      "IPC_UNAVAILABLE",
      error instanceof Error ? error.message : "Tauri IPC unavailable",
    );
  }
}

export const probeService: ProbeService = {
  async runProbe(request: ProbeRequest): Promise<ProbeResult> {
    const response = await invokeProbe(request.message);

    if (response.status === "error") {
      // `response.error.code` is the generated Rust `ErrorCode` union; passing
      // it directly makes the compiler catch drift if Rust adds a code.
      throw new ProbeError(response.error.code, response.error.message);
    }

    return {
      message: response.data.message,
      charCount: response.data.charCount,
    };
  },
};
