import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ProxyPanel } from "@/components/proxy/ProxyPanel";

const mocks = vi.hoisted(() => ({
  setTakeover: vi.fn(),
  toastError: vi.fn(),
}));

vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (key: string, options?: { detail?: string }) =>
      options?.detail ? `${key}: ${options.detail}` : key,
  }),
}));

vi.mock("sonner", () => ({
  toast: {
    success: vi.fn(),
    error: mocks.toastError,
  },
}));

vi.mock("@/hooks/useProxyStatus", () => ({
  useProxyStatus: () => ({
    isRunning: true,
    status: {
      running: true,
      address: "127.0.0.1",
      port: 15731,
      active_connections: 0,
      total_requests: 0,
      success_requests: 0,
      failed_requests: 0,
      success_rate: 0,
      uptime_seconds: 0,
      current_provider: null,
      current_provider_id: null,
      last_request_at: null,
      last_error: null,
      failover_count: 0,
      active_targets: [],
    },
  }),
}));

vi.mock("@/lib/query/proxy", () => ({
  useProxyTakeoverStatus: () => ({
    data: {
      claude: false,
      codex: false,
      gemini: false,
      opencode: false,
      openclaw: false,
      hermes: false,
      claudeOwnership: "foreign",
      codexOwnership: "none",
      geminiOwnership: "none",
    },
  }),
  useSetProxyTakeoverForApp: () => ({
    mutateAsync: mocks.setTakeover,
    isPending: false,
  }),
  useGlobalProxyConfig: () => ({
    data: {
      proxyEnabled: true,
      listenAddress: "127.0.0.1",
      listenPort: 15731,
      enableLogging: false,
    },
  }),
  useUpdateGlobalProxyConfig: () => ({ mutateAsync: vi.fn() }),
}));

vi.mock("@/lib/query/failover", () => ({
  useFailoverQueue: () => ({ data: [] }),
  useProviderHealth: () => ({ data: null }),
}));

vi.mock("@/components/providers/ProviderHealthBadge", () => ({
  ProviderHealthBadge: () => null,
}));

describe("ProxyPanel takeover ownership", () => {
  beforeEach(() => {
    mocks.setTakeover.mockReset();
    mocks.toastError.mockReset();
  });

  it("shows the required action when another local proxy owns Claude", () => {
    render(
      <ProxyPanel
        enableLocalProxy
        onEnableLocalProxyChange={vi.fn()}
        onToggleProxy={vi.fn()}
        isProxyPending={false}
      />,
    );

    expect(
      screen.getByText("proxy.takeover.foreignOwnership"),
    ).toBeInTheDocument();
  });

  it("shows the safe backend detail when takeover is refused", async () => {
    mocks.setTakeover.mockRejectedValueOnce(
      new Error("Remove the other local proxy before retrying"),
    );
    render(
      <ProxyPanel
        enableLocalProxy
        onEnableLocalProxyChange={vi.fn()}
        onToggleProxy={vi.fn()}
        isProxyPending={false}
      />,
    );

    const switches = screen.getAllByRole("switch");
    fireEvent.click(switches[2]);

    await waitFor(() =>
      expect(mocks.toastError).toHaveBeenCalledWith(
        "proxy.takeover.failed: Remove the other local proxy before retrying",
      ),
    );
  });
});
