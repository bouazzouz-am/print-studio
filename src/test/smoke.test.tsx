import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

describe("frontend test setup", () => {
  it("merges class names through the generated cn utility", () => {
    expect(cn("px-2", undefined, "py-1")).toBe("px-2 py-1");
  });

  it("renders a shadcn button into jsdom", () => {
    render(<Button>Enregistrer</Button>);

    expect(
      screen.getByRole("button", { name: "Enregistrer" }),
    ).toBeInTheDocument();
  });
});
