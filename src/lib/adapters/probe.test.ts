import { beforeEach, describe, expect, it, vi } from "vitest";

const { probeMessageMock } = vi.hoisted(() => ({
  probeMessageMock: vi.fn(),
}));

vi.mock("@/lib/bindings", () => ({
  commands: {
    probeMessage: probeMessageMock,
  },
}));

import { ProbeError } from "@/lib/services/probe";

import { probeService } from "./probe";

beforeEach(() => {
  probeMessageMock.mockReset();
});

describe("tauri probe adapter", () => {
  it("forwards the request and maps a typed success response", async () => {
    probeMessageMock.mockResolvedValue({
      status: "ok",
      data: { message: "Dibond 3mm", charCount: 10 },
    });

    await expect(
      probeService.runProbe({ message: "  Dibond 3mm  " }),
    ).resolves.toEqual({ message: "Dibond 3mm", charCount: 10 });
    expect(probeMessageMock).toHaveBeenCalledWith({
      message: "  Dibond 3mm  ",
    });
  });

  it("maps a typed error envelope to ProbeError", async () => {
    probeMessageMock.mockResolvedValue({
      status: "error",
      error: {
        code: "PROBE_EMPTY_MESSAGE",
        message: "Message must not be empty.",
      },
    });

    await expect(probeService.runProbe({ message: " " })).rejects.toMatchObject(
      {
        name: "ProbeError",
        code: "PROBE_EMPTY_MESSAGE",
        message: "Message must not be empty.",
      },
    );
    await expect(probeService.runProbe({ message: " " })).rejects.toBeInstanceOf(
      ProbeError,
    );
  });

  it("maps an unreachable Tauri runtime to IPC_UNAVAILABLE", async () => {
    probeMessageMock.mockRejectedValue(new Error("window is not defined"));

    await expect(probeService.runProbe({ message: "x" })).rejects.toMatchObject(
      {
        name: "ProbeError",
        code: "IPC_UNAVAILABLE",
        message: "window is not defined",
      },
    );
  });
});
