import { createRef } from "react";
import {
  render,
  screen,
  waitFor,
  act,
  fireEvent,
} from "@testing-library/react";
import { describe, expect, it, vi, beforeEach, afterEach } from "vitest";

import UnifiedSkillsPanel, {
  type UnifiedSkillsPanelHandle,
} from "@/components/skills/UnifiedSkillsPanel";

const scanUnmanagedMock = vi.fn();
const toggleSkillAppMock = vi.fn();
const uninstallSkillMock = vi.fn();
const importSkillsMock = vi.fn();
const installFromZipMock = vi.fn();
const deleteSkillBackupMock = vi.fn();
const restoreSkillBackupMock = vi.fn();

let discoveredVariants: unknown[] = [];
const distributeSkillMock = vi.fn();
const removeInstanceMock = vi.fn();
const retryRetargetMock = vi.fn();
let retargetStatus: unknown = {
  retargeted: [],
  conflicts: [],
  failed: [],
  alreadyCompleted: true,
};

vi.mock("sonner", () => ({
  toast: {
    success: vi.fn(),
    error: vi.fn(),
    info: vi.fn(),
  },
}));

vi.mock("@/hooks/useSkills", () => ({
  useInstalledSkills: () => ({
    data: [],
    isLoading: false,
  }),
  useDiscoveredSkillVariants: () => ({
    data: discoveredVariants,
    isLoading: false,
  }),
  useSkillBackups: () => ({
    data: [],
    refetch: vi.fn(),
    isFetching: false,
  }),
  useDeleteSkillBackup: () => ({
    mutateAsync: deleteSkillBackupMock,
    isPending: false,
  }),
  useToggleSkillApp: () => ({
    mutateAsync: toggleSkillAppMock,
  }),
  useRestoreSkillBackup: () => ({
    mutateAsync: restoreSkillBackupMock,
    isPending: false,
  }),
  useUninstallSkill: () => ({
    mutateAsync: uninstallSkillMock,
  }),
  useDeleteSkillVariant: () => ({
    mutateAsync: uninstallSkillMock,
  }),
  useSkillRetargetStatus: () => ({
    data: retargetStatus,
    refetch: retryRetargetMock,
  }),
  useDistributeSkillVariant: () => ({
    mutateAsync: distributeSkillMock,
  }),
  useRemoveSkillInstance: () => ({
    mutateAsync: removeInstanceMock,
  }),
  useScanUnmanagedSkills: () => ({
    data: [
      {
        directory: "shared-skill",
        name: "Shared Skill",
        description: "Imported from Claude",
        foundIn: ["claude"],
        path: "/tmp/shared-skill",
      },
    ],
    refetch: scanUnmanagedMock,
  }),
  useImportSkillsFromApps: () => ({
    mutateAsync: importSkillsMock,
  }),
  useInstallSkillsFromZip: () => ({
    mutateAsync: installFromZipMock,
  }),
  useCheckSkillUpdates: () => ({
    data: [],
    refetch: vi.fn(),
    isFetching: false,
  }),
  useUpdateSkill: () => ({
    mutateAsync: vi.fn(),
    isPending: false,
  }),
}));

describe("UnifiedSkillsPanel", () => {
  beforeEach(() => {
    discoveredVariants = [];
    scanUnmanagedMock.mockResolvedValue({
      data: [
        {
          directory: "shared-skill",
          name: "Shared Skill",
          description: "Imported from Claude",
          foundIn: ["claude"],
          path: "/tmp/shared-skill",
        },
      ],
    });
    toggleSkillAppMock.mockReset();
    uninstallSkillMock.mockReset();
    importSkillsMock.mockReset();
    installFromZipMock.mockReset();
    deleteSkillBackupMock.mockReset();
    restoreSkillBackupMock.mockReset();
  });

  it("opens the import dialog without crashing when app toggles render", async () => {
    const ref = createRef<UnifiedSkillsPanelHandle>();

    render(
      <UnifiedSkillsPanel
        ref={ref}
        onOpenDiscovery={() => {}}
        currentApp="claude"
      />,
    );

    await act(async () => {
      await ref.current?.openImport();
    });

    await waitFor(() => {
      expect(screen.getByText("skills.import")).toBeInTheDocument();
      expect(screen.getByText("Shared Skill")).toBeInTheDocument();
      expect(screen.getByText("/tmp/shared-skill")).toBeInTheDocument();
    });
  });
});

describe("UnifiedSkillsPanel disk discovery", () => {
  beforeEach(() => {
    discoveredVariants = [];
  });

  it("lists a skill that exists only on disk", async () => {
    discoveredVariants = [
      {
        contentHash: "hash-disk-only",
        name: "Disk Only",
        description: "authored outside Lite",
        directories: ["disk-only"],
        hasDirectoryDifference: false,
        instances: [
          {
            location: "codex",
            directory: "disk-only",
            path: "/home/mock/.codex/skills/disk-only",
            isSymlink: false,
            contentHash: "hash-disk-only",
            name: "Disk Only",
          },
        ],
      },
    ];

    render(
      <UnifiedSkillsPanel onOpenDiscovery={vi.fn()} currentApp="claude" />,
    );

    expect(await screen.findByText("Disk Only")).toBeInTheDocument();
  });

  it("marks an aggregated variant whose directories differ", async () => {
    discoveredVariants = [
      {
        contentHash: "hash-shared",
        name: "Aggregated Skill",
        directories: ["aggregated", "aggregated-renamed"],
        hasDirectoryDifference: true,
        instances: [
          {
            location: "claude",
            directory: "aggregated",
            path: "/home/mock/.claude/skills/aggregated",
            isSymlink: false,
            contentHash: "hash-shared",
            name: "Aggregated Skill",
          },
          {
            location: "codex",
            directory: "aggregated-renamed",
            path: "/home/mock/.codex/skills/aggregated-renamed",
            isSymlink: false,
            contentHash: "hash-shared",
            name: "Aggregated Skill",
          },
        ],
      },
    ];

    render(
      <UnifiedSkillsPanel onOpenDiscovery={vi.fn()} currentApp="claude" />,
    );

    await waitFor(() =>
      expect(screen.getByText("Aggregated Skill")).toBeInTheDocument(),
    );
    expect(screen.getByText("目录不同")).toHaveAttribute(
      "title",
      "/home/mock/.claude/skills/aggregated\n/home/mock/.codex/skills/aggregated-renamed",
    );
  });
});

describe("UnifiedSkillsPanel explicit distribution", () => {
  const claudeOnly = [
    {
      contentHash: "hash-source",
      name: "Portable",
      directories: ["portable"],
      hasDirectoryDifference: false,
      instances: [
        {
          location: "claude",
          directory: "portable",
          path: "/home/mock/.claude/skills/portable",
          isSymlink: false,
          contentHash: "hash-source",
          name: "Portable",
        },
      ],
    },
  ];

  beforeEach(() => {
    discoveredVariants = [];
    distributeSkillMock.mockReset();
    removeInstanceMock.mockReset();
  });

  it("distributes to a target that has no conflicting item", async () => {
    discoveredVariants = claudeOnly;
    render(
      <UnifiedSkillsPanel onOpenDiscovery={vi.fn()} currentApp="claude" />,
    );

    fireEvent.click((await screen.findAllByLabelText("Codex"))[0]);

    await waitFor(() => expect(distributeSkillMock).toHaveBeenCalledTimes(1));
    expect(distributeSkillMock.mock.calls[0][0]).toMatchObject({
      contentHash: "hash-source",
      source: "/home/mock/.claude/skills/portable",
      mode: "copy",
      targets: [{ location: "codex", resolution: "keepDestination" }],
    });
  });

  it("asks before overwriting a same-name item with different content", async () => {
    discoveredVariants = [
      ...claudeOnly,
      {
        contentHash: "hash-other",
        name: "Portable",
        directories: ["portable"],
        hasDirectoryDifference: false,
        instances: [
          {
            location: "codex",
            directory: "portable",
            path: "/home/mock/.codex/skills/portable",
            isSymlink: false,
            contentHash: "hash-other",
            name: "Portable",
          },
        ],
      },
    ];
    render(
      <UnifiedSkillsPanel onOpenDiscovery={vi.fn()} currentApp="claude" />,
    );

    fireEvent.click((await screen.findAllByLabelText("Codex"))[0]);

    expect(distributeSkillMock).not.toHaveBeenCalled();
    expect(
      screen.getByText("目标已存在同名但内容不同的 Skill"),
    ).toBeInTheDocument();

    fireEvent.click(screen.getByText("用来源覆盖"));

    await waitFor(() => expect(distributeSkillMock).toHaveBeenCalledTimes(1));
    expect(distributeSkillMock.mock.calls[0][0].targets[0].resolution).toBe(
      "overwriteWithSource",
    );
  });

  it("removes only the instance of the switched-off application", async () => {
    discoveredVariants = claudeOnly;
    render(
      <UnifiedSkillsPanel onOpenDiscovery={vi.fn()} currentApp="claude" />,
    );

    fireEvent.click((await screen.findAllByLabelText("Claude"))[0]);

    await waitFor(() => expect(removeInstanceMock).toHaveBeenCalledTimes(1));
    expect(removeInstanceMock).toHaveBeenCalledWith(
      "/home/mock/.claude/skills/portable",
    );
    expect(distributeSkillMock).not.toHaveBeenCalled();
  });
});

describe("UnifiedSkillsPanel external master dependency", () => {
  beforeEach(() => {
    discoveredVariants = [];
    retryRetargetMock.mockReset();
  });

  afterEach(() => {
    retargetStatus = {
      retargeted: [],
      conflicts: [],
      failed: [],
      alreadyCompleted: true,
    };
  });

  it("marks items that still depend on an external master and offers a retry", async () => {
    retargetStatus = {
      retargeted: [],
      conflicts: [],
      failed: ["/home/mock/.claude/skills/stuck"],
      alreadyCompleted: false,
    };

    render(
      <UnifiedSkillsPanel onOpenDiscovery={vi.fn()} currentApp="claude" />,
    );

    const marker = await screen.findByText("有 1 项仍依赖外部母本");
    expect(marker).toHaveAttribute("title", "/home/mock/.claude/skills/stuck");

    fireEvent.click(screen.getByText("重试接管"));
    expect(retryRetargetMock).toHaveBeenCalledTimes(1);
  });
});
