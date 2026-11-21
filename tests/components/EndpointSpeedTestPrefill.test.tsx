import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import EndpointSpeedTest from "@/components/providers/forms/EndpointSpeedTest";

vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (k: string) => k,
    i18n: { language: "zh", changeLanguage: vi.fn() },
  }),
}));

vi.mock("@/lib/api", () => ({
  endpointApi: {
    testEndpoint: vi.fn().mockResolvedValue({ latency: 42 }),
    saveProviderEndpoints: vi.fn().mockResolvedValue(undefined),
  },
  settingsApi: {
    getAppConfigPath: vi.fn().mockResolvedValue("/tmp/config.json"),
  },
}));

describe("EndpointSpeedTest 预填（111）", () => {
  beforeEach(() => vi.clearAllMocks());

  it("打开时才挂载也把当前 value 作为第一候选", () => {
    const { rerender } = render(
      <EndpointSpeedTest
        appId="pi"
        value="https://my.example/v1"
        onChange={() => {}}
        initialEndpoints={[]}
        autoSelect={false}
        onAutoSelectChange={() => {}}
        visible={false}
        onClose={() => {}}
      />,
    );
    rerender(
      <EndpointSpeedTest
        appId="pi"
        value="https://my.example/v1"
        onChange={() => {}}
        initialEndpoints={[]}
        autoSelect={false}
        onAutoSelectChange={() => {}}
        visible
        onClose={() => {}}
      />,
    );

    expect(screen.getByText("https://my.example/v1")).toBeInTheDocument();
  });

  it("先挂载后填 value，打开时也预填为第一候选", () => {
    const { rerender } = render(
      <EndpointSpeedTest
        appId="pi"
        value=""
        onChange={() => {}}
        initialEndpoints={[]}
        autoSelect={false}
        onAutoSelectChange={() => {}}
        visible={false}
        onClose={() => {}}
      />,
    );
    rerender(
      <EndpointSpeedTest
        appId="pi"
        value="https://later.example/v1"
        onChange={() => {}}
        initialEndpoints={[]}
        autoSelect={false}
        onAutoSelectChange={() => {}}
        visible={false}
        onClose={() => {}}
      />,
    );
    rerender(
      <EndpointSpeedTest
        appId="pi"
        value="https://later.example/v1"
        onChange={() => {}}
        initialEndpoints={[]}
        autoSelect={false}
        onAutoSelectChange={() => {}}
        visible
        onClose={() => {}}
      />,
    );

    expect(screen.getByText("https://later.example/v1")).toBeInTheDocument();
  });
});
