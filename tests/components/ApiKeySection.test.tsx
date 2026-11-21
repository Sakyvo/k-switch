import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { ApiKeySection } from "@/components/providers/forms/shared/ApiKeySection";

describe("ApiKeySection", () => {
  it("保留 API Key 链接及推广参数但不显示促销文案", () => {
    const websiteUrl =
      "https://partner.example.com/register?ref=cc-switch&utm_source=lite";

    render(
      <ApiKeySection
        value=""
        onChange={vi.fn()}
        category="third_party"
        shouldShowLink
        websiteUrl={websiteUrl}
        isPartner
        partnerPromotionKey="packycode"
      />,
    );

    expect(screen.getByRole("link")).toHaveAttribute("href", websiteUrl);
    expect(screen.queryByText(/💡/u)).not.toBeInTheDocument();
  });
});
