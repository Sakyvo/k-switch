import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { ProviderIcon } from "@/components/ProviderIcon";

describe("ProviderIcon fallback initials (upstream 3.15.0 rule)", () => {
  it("multi-word names take per-word initials, max 2, uppercased", () => {
    render(<ProviderIcon name="Any Akane" />);
    expect(screen.getByText("AA")).toBeInTheDocument();
  });

  it("three-word names truncate to two initials", () => {
    render(<ProviderIcon name="Any Akane Copy" />);
    expect(screen.getByText("AA")).toBeInTheDocument();
  });

  it("single latin word yields one uppercase character", () => {
    render(<ProviderIcon name="Elysiver" />);
    expect(screen.getByText("E")).toBeInTheDocument();
  });

  it("uppercase ascii name yields one character", () => {
    render(<ProviderIcon name="WONG" />);
    expect(screen.getByText("W")).toBeInTheDocument();
  });

  it("single CJK word yields one character", () => {
    render(<ProviderIcon name="胖猫" />);
    expect(screen.getByText("胖")).toBeInTheDocument();
  });

  it("CJK with whitespace-separated latin still takes initials", () => {
    render(<ProviderIcon name="肥猫 Store" />);
    expect(screen.getByText("肥S")).toBeInTheDocument();
  });
});
