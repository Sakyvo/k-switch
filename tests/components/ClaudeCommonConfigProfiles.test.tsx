import type { ReactNode } from "react";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ClaudeCommonConfigProfiles } from "@/components/providers/forms/ClaudeCommonConfigProfiles";
import { CommonConfigProfiles } from "@/components/providers/forms/CommonConfigProfiles";
import type { CommonConfigProfile } from "@/types";

const getProfilesMock = vi.fn();
const createProfileMock = vi.fn();
const saveProfileMock = vi.fn();
const deleteProfileMock = vi.fn();
const extractProfileMock = vi.fn();

vi.mock("@/lib/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/lib/api")>();
  return {
    ...actual,
    providersApi: {
      ...actual.providersApi,
      getCommonConfigProfiles: (...args: unknown[]) => getProfilesMock(...args),
      createCommonConfigProfile: (...args: unknown[]) =>
        createProfileMock(...args),
      saveCommonConfigProfile: (...args: unknown[]) => saveProfileMock(...args),
      deleteCommonConfigProfile: (...args: unknown[]) =>
        deleteProfileMock(...args),
    },
    configApi: {
      ...actual.configApi,
      extractCommonConfigSnippet: (...args: unknown[]) =>
        extractProfileMock(...args),
    },
  };
});

vi.mock("@/components/common/FullScreenPanel", () => ({
  FullScreenPanel: ({
    isOpen,
    title,
    onClose,
    children,
    footer,
  }: {
    isOpen: boolean;
    title: string;
    onClose: () => void;
    children: ReactNode;
    footer?: ReactNode;
  }) =>
    isOpen ? (
      <div data-testid="profile-manager">
        <button type="button" onClick={onClose}>
          panel-close
        </button>
        <h2>{title}</h2>
        {children}
        {footer}
      </div>
    ) : null,
}));

vi.mock("@/components/ui/select", async () => {
  const React = await import("react");
  const RefCtx =
    React.createContext<React.RefObject<HTMLSelectElement | null> | null>(null);
  return {
    Select: ({ value, onValueChange, children }: any) => {
      const ref = React.useRef<HTMLSelectElement>(null);
      return (
        <RefCtx.Provider value={ref}>
          <select
            ref={ref}
            value={value}
            onChange={(event) => onValueChange?.(event.target.value)}
          >
            {children}
          </select>
        </RefCtx.Provider>
      );
    },
    SelectTrigger: ({ children, ...props }: any) => {
      const ref = React.useContext(RefCtx);
      React.useLayoutEffect(() => {
        if (ref?.current) {
          for (const [k, v] of Object.entries(props)) {
            if (v == null) continue;
            ref.current.setAttribute(k, String(v));
          }
        }
      });
      return <>{children}</>;
    },
    SelectValue: () => null,
    SelectContent: ({ children }: any) => <>{children}</>,
    SelectItem: ({ value, children }: any) => (
      <option value={value}>{children}</option>
    ),
  };
});

vi.mock("@/components/JsonEditor", () => ({
  default: ({
    value,
    onChange,
  }: {
    value: string;
    onChange: (value: string) => void;
  }) => (
    <textarea
      aria-label="profile-content-editor"
      value={value}
      onChange={(event) => onChange(event.target.value)}
    />
  ),
}));

vi.mock("@/components/ConfirmDialog", () => ({
  ConfirmDialog: ({
    isOpen,
    onConfirm,
    onCancel,
  }: {
    isOpen: boolean;
    onConfirm: () => void;
    onCancel: () => void;
  }) =>
    isOpen ? (
      <div data-testid="discard-warning">
        <button type="button" onClick={onConfirm}>
          discard-draft
        </button>
        <button type="button" onClick={onCancel}>
          continue-editing
        </button>
      </div>
    ) : null,
}));

const profiles: CommonConfigProfile[] = [
  {
    id: "claude-default",
    appType: "claude",
    name: "default",
    content: '{"includeCoAuthoredBy":false}',
    isDefault: true,
    kind: "global",
    createdAt: 0,
    updatedAt: 0,
  },
  {
    id: "profile-a",
    appType: "claude",
    name: "shared-a",
    content: '{"feature":"A"}',
    isDefault: false,
    kind: "global",
    createdAt: 1,
    updatedAt: 1,
  },
];

describe("Claude common-config profile workflow", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("saves the profile draft without changing the outer provider reference", async () => {
    getProfilesMock.mockResolvedValue(profiles);
    saveProfileMock.mockResolvedValue({
      ...profiles[1],
      content: '{"feature":"edited"}',
    });
    const onProfileIdChange = vi.fn();

    render(
      <ClaudeCommonConfigProfiles
        profileId="profile-a"
        onProfileIdChange={onProfileIdChange}
        settingsConfig="{}"
      />,
    );

    const selector = await screen.findByRole("combobox", {
      name: /通用配置档案|commonConfigProfiles\.profileLabel/,
    });
    expect(selector).toHaveValue("profile-a");
    fireEvent.click(
      screen.getByRole("button", {
        name: /管理档案|commonConfigProfiles\.manage/,
      }),
    );
    fireEvent.change(screen.getByLabelText("profile-content-editor"), {
      target: { value: '{"feature":"edited"}' },
    });
    fireEvent.click(
      screen.getByRole("button", {
        name: /保存档案|commonConfigProfiles\.saveProfile/,
      }),
    );

    await waitFor(() =>
      expect(saveProfileMock).toHaveBeenCalledWith("claude", {
        id: "profile-a",
        name: "shared-a",
        content: '{"feature":"edited"}',
      }),
    );
    expect(onProfileIdChange).not.toHaveBeenCalled();
    // 保存成功后管理面板自动关闭，返回供应商表单
    await waitFor(() =>
      expect(screen.queryByTestId("profile-manager")).not.toBeInTheDocument(),
    );
  });

  it("keeps a failed profile save as a dirty draft", async () => {
    getProfilesMock.mockResolvedValue(profiles);
    saveProfileMock.mockRejectedValue(new Error("injected save failure"));
    render(
      <ClaudeCommonConfigProfiles
        profileId="profile-a"
        onProfileIdChange={vi.fn()}
        settingsConfig="{}"
      />,
    );

    await screen.findByRole("combobox");
    fireEvent.click(
      screen.getByRole("button", {
        name: /管理档案|commonConfigProfiles\.manage/,
      }),
    );
    fireEvent.change(screen.getByLabelText("profile-content-editor"), {
      target: { value: '{"feature":"unsaved"}' },
    });
    fireEvent.click(
      screen.getByRole("button", {
        name: /保存档案|commonConfigProfiles\.saveProfile/,
      }),
    );

    await waitFor(() => expect(saveProfileMock).toHaveBeenCalledOnce());
    expect(screen.getByLabelText("profile-content-editor")).toHaveValue(
      '{"feature":"unsaved"}',
    );
    fireEvent.click(screen.getByRole("button", { name: "panel-close" }));
    expect(screen.getByTestId("discard-warning")).toBeInTheDocument();
  });

  it("warns before closing an unsaved profile draft", async () => {
    getProfilesMock.mockResolvedValue(profiles);
    render(
      <ClaudeCommonConfigProfiles
        profileId="profile-a"
        onProfileIdChange={vi.fn()}
        settingsConfig="{}"
      />,
    );

    await screen.findByRole("combobox");
    fireEvent.click(
      screen.getByRole("button", {
        name: /管理档案|commonConfigProfiles\.manage/,
      }),
    );
    fireEvent.change(screen.getByLabelText("profile-content-editor"), {
      target: { value: '{"feature":"unsaved"}' },
    });
    fireEvent.click(screen.getByRole("button", { name: "panel-close" }));

    expect(screen.getByTestId("discard-warning")).toBeInTheDocument();
    expect(screen.getByTestId("profile-manager")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "continue-editing" }));
    expect(screen.getByTestId("profile-manager")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "panel-close" }));
    fireEvent.click(screen.getByRole("button", { name: "discard-draft" }));
    expect(screen.queryByTestId("profile-manager")).not.toBeInTheDocument();
  });

  it("warns before switching away from an unsaved profile draft", async () => {
    getProfilesMock.mockResolvedValue(profiles);
    render(
      <ClaudeCommonConfigProfiles
        profileId="profile-a"
        onProfileIdChange={vi.fn()}
        settingsConfig="{}"
      />,
    );

    await screen.findByRole("combobox");
    fireEvent.click(
      screen.getByRole("button", {
        name: /管理档案|commonConfigProfiles\.manage/,
      }),
    );
    fireEvent.change(screen.getByLabelText("profile-content-editor"), {
      target: { value: '{"feature":"unsaved"}' },
    });
    fireEvent.click(screen.getByRole("button", { name: "default" }));

    expect(screen.getByTestId("discard-warning")).toBeInTheDocument();
    expect(screen.getByLabelText("profile-content-editor")).toHaveValue(
      '{"feature":"unsaved"}',
    );
    fireEvent.click(screen.getByRole("button", { name: "continue-editing" }));
    expect(screen.getByLabelText("profile-content-editor")).toHaveValue(
      '{"feature":"unsaved"}',
    );

    fireEvent.click(screen.getByRole("button", { name: "default" }));
    fireEvent.click(screen.getByRole("button", { name: "discard-draft" }));
    expect(screen.getByLabelText("profile-content-editor")).toHaveValue(
      '{"includeCoAuthoredBy":false}',
    );
  });

  it("creates a profile without changing the outer provider reference", async () => {
    getProfilesMock.mockResolvedValue(profiles);
    createProfileMock.mockResolvedValue({
      id: "profile-new",
      appType: "claude",
      name: "new-config",
      content: "{}",
      isDefault: false,
      kind: "global",
      createdAt: 2,
      updatedAt: 2,
    } satisfies CommonConfigProfile);
    const onProfileIdChange = vi.fn();
    render(
      <ClaudeCommonConfigProfiles
        profileId="profile-a"
        onProfileIdChange={onProfileIdChange}
        settingsConfig="{}"
      />,
    );

    await screen.findByRole("combobox");
    fireEvent.click(
      screen.getByRole("button", {
        name: /管理档案|commonConfigProfiles\.manage/,
      }),
    );
    fireEvent.click(
      screen.getByRole("button", {
        name: /新建档案|commonConfigProfiles\.create/,
      }),
    );

    await waitFor(() =>
      expect(createProfileMock).toHaveBeenCalledWith("claude", "global"),
    );
    expect(await screen.findByDisplayValue("new-config")).toBeInTheDocument();
    expect(onProfileIdChange).not.toHaveBeenCalled();
    expect(screen.getByRole("combobox")).toHaveValue("profile-a");
  });

  it("warns before creating a profile over an unsaved draft", async () => {
    getProfilesMock.mockResolvedValue(profiles);
    createProfileMock.mockResolvedValue({
      id: "profile-new",
      appType: "claude",
      name: "new-config",
      content: "{}",
      isDefault: false,
      kind: "global",
      createdAt: 2,
      updatedAt: 2,
    } satisfies CommonConfigProfile);
    render(
      <ClaudeCommonConfigProfiles
        profileId="profile-a"
        onProfileIdChange={vi.fn()}
        settingsConfig="{}"
      />,
    );

    await screen.findByRole("combobox");
    fireEvent.click(
      screen.getByRole("button", {
        name: /管理档案|commonConfigProfiles\.manage/,
      }),
    );
    fireEvent.change(screen.getByLabelText("profile-content-editor"), {
      target: { value: '{"feature":"unsaved"}' },
    });
    const createButton = screen.getByRole("button", {
      name: /新建档案|commonConfigProfiles\.create/,
    });
    fireEvent.click(createButton);

    expect(screen.getByTestId("discard-warning")).toBeInTheDocument();
    expect(createProfileMock).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: "continue-editing" }));
    expect(screen.getByLabelText("profile-content-editor")).toHaveValue(
      '{"feature":"unsaved"}',
    );

    fireEvent.click(createButton);
    fireEvent.click(screen.getByRole("button", { name: "discard-draft" }));
    await waitFor(() =>
      expect(createProfileMock).toHaveBeenCalledWith("claude", "global"),
    );
    expect(await screen.findByDisplayValue("new-config")).toBeInTheDocument();
  });

  it("keeps default undeletable and deletes an ordinary unreferenced profile", async () => {
    getProfilesMock.mockResolvedValue(profiles);
    deleteProfileMock.mockResolvedValue(true);
    const onProfileIdChange = vi.fn();
    render(
      <ClaudeCommonConfigProfiles
        profileId="claude-default"
        onProfileIdChange={onProfileIdChange}
        settingsConfig="{}"
      />,
    );

    await screen.findByRole("combobox");
    fireEvent.click(
      screen.getByRole("button", {
        name: /管理档案|commonConfigProfiles\.manage/,
      }),
    );
    const deleteButton = screen.getByRole("button", {
      name: /删除档案|commonConfigProfiles\.delete/,
    });
    expect(deleteButton).toBeDisabled();
    fireEvent.click(screen.getByRole("button", { name: "shared-a" }));
    expect(deleteButton).toBeEnabled();
    fireEvent.click(deleteButton);
    fireEvent.click(screen.getByRole("button", { name: "discard-draft" }));

    await waitFor(() =>
      expect(deleteProfileMock).toHaveBeenCalledWith("claude", "profile-a"),
    );
    expect(screen.queryByRole("button", { name: "shared-a" })).toBeNull();
    expect(onProfileIdChange).not.toHaveBeenCalled();
  });

  it("extracts into the profile draft without saving it", async () => {
    getProfilesMock.mockResolvedValue(profiles);
    extractProfileMock.mockResolvedValue('{"safeSetting":true}');
    render(
      <ClaudeCommonConfigProfiles
        profileId="profile-a"
        onProfileIdChange={vi.fn()}
        settingsConfig='{"env":{"ANTHROPIC_MODEL":"base-model"},"safeSetting":true}'
      />,
    );

    await screen.findByRole("combobox");
    fireEvent.click(
      screen.getByRole("button", {
        name: /管理档案|commonConfigProfiles\.manage/,
      }),
    );
    fireEvent.click(
      screen.getByRole("button", {
        name: /从基础配置提取|commonConfigProfiles\.extract/,
      }),
    );

    await waitFor(() =>
      expect(extractProfileMock).toHaveBeenCalledWith("claude", {
        settingsConfig:
          '{"env":{"ANTHROPIC_MODEL":"base-model"},"safeSetting":true}',
      }),
    );
    expect(screen.getByLabelText("profile-content-editor")).toHaveValue(
      '{"safeSetting":true}',
    );
    expect(saveProfileMock).not.toHaveBeenCalled();
  });

  it("uses the Codex profile collection and preserves TOML drafts", async () => {
    const codexProfiles: CommonConfigProfile[] = [
      {
        id: "codex-default",
        appType: "codex",
        name: "default",
        content: "",
        isDefault: true,
        kind: "global",
        createdAt: 0,
        updatedAt: 0,
      },
      {
        id: "codex-a",
        appType: "codex",
        name: "codex-a",
        content: 'model = "gpt-5.6-sol"',
        isDefault: false,
        kind: "global",
        createdAt: 1,
        updatedAt: 1,
      },
    ];
    getProfilesMock.mockResolvedValue(codexProfiles);
    saveProfileMock.mockResolvedValue({
      ...codexProfiles[1],
      content: 'model = "gpt-5.5"',
    });

    render(
      <CommonConfigProfiles
        appId="codex"
        profileId="codex-a"
        onProfileIdChange={vi.fn()}
        settingsConfig='{"auth":{},"config":"model = \\"gpt-5.6-sol\\""}'
      />,
    );
    await screen.findByRole("combobox");
    fireEvent.click(
      screen.getByRole("button", {
        name: /管理档案|commonConfigProfiles\.manage/,
      }),
    );
    expect(screen.getByLabelText("profile-content-editor")).toHaveValue(
      'model = "gpt-5.6-sol"',
    );
    fireEvent.change(screen.getByLabelText("profile-content-editor"), {
      target: { value: 'model = "gpt-5.5"' },
    });
    fireEvent.click(
      screen.getByRole("button", {
        name: /保存档案|commonConfigProfiles\.saveProfile/,
      }),
    );
    await waitFor(() =>
      expect(saveProfileMock).toHaveBeenCalledWith("codex", {
        id: "codex-a",
        name: "codex-a",
        content: 'model = "gpt-5.5"',
      }),
    );
  });

  it("uses the Gemini profile collection and clears a deleted selected reference", async () => {
    const geminiProfiles: CommonConfigProfile[] = [
      {
        id: "gemini-default",
        appType: "gemini",
        name: "default",
        content: "{}",
        isDefault: true,
        kind: "global",
        createdAt: 0,
        updatedAt: 0,
      },
      {
        id: "gemini-a",
        appType: "gemini",
        name: "gemini-a",
        content: '{"GEMINI_MODEL":"gemini-3-pro"}',
        isDefault: false,
        kind: "global",
        createdAt: 1,
        updatedAt: 1,
      },
    ];
    getProfilesMock.mockResolvedValue(geminiProfiles);
    deleteProfileMock.mockResolvedValue(true);
    const onProfileIdChange = vi.fn();

    render(
      <CommonConfigProfiles
        appId="gemini"
        profileId="gemini-a"
        onProfileIdChange={onProfileIdChange}
        settingsConfig='{"env":{"GEMINI_MODEL":"base"}}'
      />,
    );
    await screen.findByRole("combobox");
    fireEvent.click(
      screen.getByRole("button", {
        name: /管理档案|commonConfigProfiles\.manage/,
      }),
    );
    fireEvent.click(screen.getByRole("button", { name: "gemini-a" }));
    fireEvent.click(
      screen.getByRole("button", {
        name: /删除档案|commonConfigProfiles\.delete/,
      }),
    );
    fireEvent.click(screen.getByRole("button", { name: "discard-draft" }));
    await waitFor(() =>
      expect(deleteProfileMock).toHaveBeenCalledWith("gemini", "gemini-a"),
    );
    expect(onProfileIdChange).toHaveBeenCalledWith(null);
  });
});
