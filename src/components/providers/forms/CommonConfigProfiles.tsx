import { useCallback, useEffect, useMemo, useState } from "react";
import { Download, Loader2, Plus, Save, Settings2, Trash2 } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";
import { FullScreenPanel } from "@/components/common/FullScreenPanel";
import { ConfirmDialog } from "@/components/ConfirmDialog";
import JsonEditor from "@/components/JsonEditor";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { configApi, providersApi, type AppId } from "@/lib/api";
import type { CommonConfigProfile } from "@/types";
import { extractErrorMessage } from "@/utils/errorUtils";

export type CommonConfigAppId = Extract<AppId, "claude" | "codex" | "gemini">;

const NO_PROFILE_VALUE = "__none__";

interface CommonConfigProfilesProps {
  appId: CommonConfigAppId;
  profileId: string | null;
  onProfileIdChange: (profileId: string | null) => void;
  settingsConfig: string;
  /** 档案类型过滤：global（默认）或 provider（仅 Codex） */
  kind?: "global" | "provider";
}

export function CommonConfigProfiles({
  appId,
  profileId,
  onProfileIdChange,
  settingsConfig,
  kind = "global",
}: CommonConfigProfilesProps) {
  const { t } = useTranslation();
  const [profiles, setProfiles] = useState<CommonConfigProfile[]>([]);
  const [isLoading, setIsLoading] = useState(true);
  const [isManagerOpen, setIsManagerOpen] = useState(false);
  const [managedProfileId, setManagedProfileId] = useState<string | null>(null);
  const [draftName, setDraftName] = useState("");
  const [draftContent, setDraftContent] = useState(
    appId === "codex" ? "" : "{}",
  );
  const [isSaving, setIsSaving] = useState(false);
  const [isCreating, setIsCreating] = useState(false);
  const [isDeleting, setIsDeleting] = useState(false);
  const [isExtracting, setIsExtracting] = useState(false);
  const [showDiscardWarning, setShowDiscardWarning] = useState(false);
  const [pendingManagedProfileId, setPendingManagedProfileId] = useState<
    string | null
  >(null);
  const [pendingCreate, setPendingCreate] = useState(false);
  const [showDeleteConfirm, setShowDeleteConfirm] = useState(false);
  /** 弹窗内当前查看的档案类别（兼作新建种子类型）；从哪个入口进入就先显示哪类 */
  const [activeKind, setActiveKind] = useState<"global" | "provider">("global");
  /** 脏草稿下切换类别时的挂起目标 */
  const [pendingKind, setPendingKind] = useState<"global" | "provider" | null>(
    null,
  );
  // queryClient 可能不在 Provider 中（如测试环境），此时跳过失效
  let queryClient: ReturnType<typeof useQueryClient> | null = null;
  try {
    queryClient = useQueryClient();
  } catch {
    // 无 QueryClientProvider 时静默跳过
  }

  const loadProfiles = useCallback(async () => {
    setIsLoading(true);
    try {
      // 049-2：加载全部档案，弹窗内两类都可查看；外层下拉用 visibleProfiles 过滤
      setProfiles(await providersApi.getCommonConfigProfiles(appId));
    } catch (error) {
      toast.error(
        t("commonConfigProfiles.loadFailed", {
          error: extractErrorMessage(error),
        }),
      );
    } finally {
      setIsLoading(false);
    }
  }, [appId, t]);

  /** 按类型分组的档案列表（当前组件只显示匹配 kind 的档案） */
  const globalProfiles = useMemo(
    () => profiles.filter((p) => p.kind !== "provider"),
    [profiles],
  );
  const providerProfiles = useMemo(
    () => profiles.filter((p) => p.kind === "provider"),
    [profiles],
  );
  /** 当前组件显示的档案列表（按 kind 过滤） */
  const visibleProfiles = useMemo(
    () => (kind === "provider" ? providerProfiles : globalProfiles),
    [kind, globalProfiles, providerProfiles],
  );

  useEffect(() => {
    void loadProfiles();
  }, [loadProfiles]);

  const managedProfile = useMemo(
    () => profiles.find((profile) => profile.id === managedProfileId) ?? null,
    [managedProfileId, profiles],
  );
  const isDraftDirty =
    managedProfile != null &&
    (draftName !== managedProfile.name ||
      draftContent !== managedProfile.content);

  const selectManagedProfile = useCallback((profile: CommonConfigProfile) => {
    setManagedProfileId(profile.id);
    setDraftName(profile.name);
    setDraftContent(profile.content);
  }, []);

  const openManager = useCallback(() => {
    // 049-2：从哪个入口进入就先显示哪类；选中该类 default（或第一条）
    setActiveKind(kind);
    const list = kind === "provider" ? providerProfiles : globalProfiles;
    const initial =
      list.find((profile) => profile.id === profileId) ??
      list.find((profile) => profile.isDefault) ??
      list[0];
    if (initial) selectManagedProfile(initial);
    setIsManagerOpen(true);
  }, [kind, profileId, providerProfiles, globalProfiles, selectManagedProfile]);

  /** 049-2：切换查看类别；脏草稿时走放弃确认框 */
  const performKindSwitch = useCallback(
    (targetKind: "global" | "provider") => {
      setActiveKind(targetKind);
      const list =
        targetKind === "provider" ? providerProfiles : globalProfiles;
      const next =
        managedProfile && managedProfile.kind === targetKind
          ? managedProfile
          : (list.find((profile) => profile.isDefault) ?? list[0]);
      if (next) selectManagedProfile(next);
    },
    [globalProfiles, managedProfile, providerProfiles, selectManagedProfile],
  );
  const requestKindSwitch = useCallback(
    (targetKind: "global" | "provider") => {
      if (targetKind === activeKind) return;
      if (isDraftDirty) {
        setPendingKind(targetKind);
        setPendingManagedProfileId(null);
        setPendingCreate(false);
        setShowDiscardWarning(true);
        return;
      }
      performKindSwitch(targetKind);
    },
    [activeKind, isDraftDirty, performKindSwitch],
  );

  const saveManagedProfile = useCallback(async () => {
    if (!managedProfile) return;
    setIsSaving(true);
    try {
      const saved = await providersApi.saveCommonConfigProfile(appId, {
        id: managedProfile.id,
        name: draftName,
        content: draftContent,
      });
      setProfiles((current) =>
        current.map((profile) => (profile.id === saved.id ? saved : profile)),
      );
      setDraftName(saved.name);
      setDraftContent(saved.content);
      toast.success(t("commonConfigProfiles.saved"));
      // R3 修复：保存后失效 live 查询，让供应商面板同步最新内容
      queryClient?.invalidateQueries({
        queryKey: ["commonConfigProfilesLive"],
      });
      // 保存成功后自动返回原界面；toast 由 sonner 在面板外渲染，关闭面板不会清除它
      setIsManagerOpen(false);
    } catch (error) {
      toast.error(
        t("commonConfigProfiles.saveFailed", {
          error: extractErrorMessage(error),
        }),
      );
    } finally {
      setIsSaving(false);
    }
  }, [appId, draftContent, draftName, managedProfile, queryClient, t]);

  /** 语法与路由越界必须拒绝；保存直接进行，不再弹凭据确认框 */
  const requestSaveManagedProfile = useCallback(async () => {
    if (!managedProfile) return;
    void saveManagedProfile();
  }, [managedProfile, saveManagedProfile]);

  const createProfile = useCallback(async () => {
    setIsCreating(true);
    try {
      const created = await providersApi.createCommonConfigProfile(
        appId,
        activeKind,
      );
      setProfiles((current) => [...current, created]);
      selectManagedProfile(created);
      toast.success(t("commonConfigProfiles.created"));
    } catch (error) {
      toast.error(
        t("commonConfigProfiles.createFailed", {
          error: extractErrorMessage(error),
        }),
      );
    } finally {
      setIsCreating(false);
    }
  }, [appId, activeKind, selectManagedProfile, t]);

  /** 明确把当前档案应用到磁盘；应用后 `default` 即为该内容 */
  const applyManagedProfile = useCallback(async () => {
    if (!managedProfile || managedProfile.isDefault) return;
    setIsSaving(true);
    try {
      await providersApi.applyCommonConfigProfile(appId, managedProfile.id);
      toast.success(
        t("commonConfigProfiles.applied", {
          defaultValue: "已应用到磁盘",
        }),
      );
    } catch (error) {
      toast.error(
        t("commonConfigProfiles.applyFailed", {
          defaultValue: "应用失败，磁盘保持原样：{{error}}",
          error: extractErrorMessage(error),
        }),
      );
    } finally {
      setIsSaving(false);
    }
  }, [appId, managedProfile, t]);

  const deleteManagedProfile = useCallback(async () => {
    if (!managedProfile || managedProfile.isDefault) return;
    setIsDeleting(true);
    try {
      await providersApi.deleteCommonConfigProfile(appId, managedProfile.id);
      const remaining = profiles.filter(
        (profile) => profile.id !== managedProfile.id,
      );
      setProfiles(remaining);
      if (profileId === managedProfile.id) onProfileIdChange(null);
      const next = remaining[0];
      if (next) selectManagedProfile(next);
      else setManagedProfileId(null);
      setShowDeleteConfirm(false);
      toast.success(t("commonConfigProfiles.deleted"));
    } catch (error) {
      toast.error(
        t("commonConfigProfiles.deleteFailed", {
          error: extractErrorMessage(error),
        }),
      );
    } finally {
      setIsDeleting(false);
    }
  }, [
    appId,
    managedProfile,
    onProfileIdChange,
    profileId,
    profiles,
    selectManagedProfile,
    t,
  ]);

  const extractFromProviderBase = useCallback(async () => {
    setIsExtracting(true);
    try {
      const extracted = await configApi.extractCommonConfigSnippet(appId, {
        settingsConfig,
      });
      setDraftContent(extracted);
    } catch (error) {
      toast.error(
        t("commonConfigProfiles.extractFailed", {
          error: extractErrorMessage(error),
        }),
      );
    } finally {
      setIsExtracting(false);
    }
  }, [appId, settingsConfig, t]);

  const requestManagerClose = useCallback(() => {
    if (isDraftDirty) {
      setPendingManagedProfileId(null);
      setPendingCreate(false);
      setShowDiscardWarning(true);
      return;
    }
    setIsManagerOpen(false);
  }, [isDraftDirty]);

  const requestManagedProfileSelection = useCallback(
    (profile: CommonConfigProfile) => {
      if (profile.id === managedProfileId) return;
      if (isDraftDirty) {
        setPendingManagedProfileId(profile.id);
        setPendingCreate(false);
        setShowDiscardWarning(true);
        return;
      }
      selectManagedProfile(profile);
    },
    [isDraftDirty, managedProfileId, selectManagedProfile],
  );

  const requestCreateProfile = useCallback(() => {
    if (isDraftDirty) {
      setPendingManagedProfileId(null);
      setPendingCreate(true);
      setShowDiscardWarning(true);
      return;
    }
    void createProfile();
  }, [createProfile, isDraftDirty]);

  const editorLanguage = appId === "codex" ? "javascript" : "json";
  const appLabel =
    appId === "claude" ? "Claude" : appId === "codex" ? "Codex" : "Gemini";

  return (
    <>
      {/* 049-1 分割线去重:全局(第一)实例保上下边线(其下边线即两组间唯一分隔线);供应商(第二)实例紧邻上一区块(space-y-0),只保留底部边线收口,pt-2 提供分隔线下的正常呼吸空隙 */}
      <div
        className={`space-y-2 ${
          kind === "provider"
            ? "border-b border-border-default pb-4 pt-2"
            : "border-y border-border-default py-4"
        }`}
      >
        <div className="flex flex-col gap-3 sm:flex-row sm:items-end">
          <div className="min-w-0 flex-1 space-y-2">
            <Label htmlFor={`${appId}-common-config-profile-${kind}`}>
              {kind === "provider"
                ? t("commonConfigProfiles.providerProfileLabel", {
                    defaultValue: "供应商配置档案",
                  })
                : t("commonConfigProfiles.profileLabel")}
            </Label>
            <Select
              value={profileId ?? NO_PROFILE_VALUE}
              disabled={isLoading}
              onValueChange={(value) =>
                onProfileIdChange(value === NO_PROFILE_VALUE ? null : value)
              }
            >
              <SelectTrigger
                id={`${appId}-common-config-profile-${kind}`}
                aria-label={t("commonConfigProfiles.profileLabel")}
                className="w-full"
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value={NO_PROFILE_VALUE}>
                  {t("commonConfigProfiles.none")}
                </SelectItem>
                {visibleProfiles.map((profile) => (
                  <SelectItem key={profile.id} value={profile.id}>
                    {profile.name}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>
          <Button type="button" variant="outline" onClick={openManager}>
            <Settings2 className="mr-2 h-4 w-4" />
            {t("commonConfigProfiles.manage")}
          </Button>
        </div>
        <p className="text-sm text-muted-foreground">
          {profileId
            ? t("commonConfigProfiles.appliedHint")
            : t("commonConfigProfiles.noneHint")}
        </p>
      </div>

      <FullScreenPanel
        isOpen={isManagerOpen}
        title={t("commonConfigProfiles.title", { app: appLabel })}
        onClose={requestManagerClose}
        footer={
          <div className="flex w-full items-center justify-between gap-3">
            <Button
              type="button"
              variant="outline"
              className="text-destructive hover:text-destructive"
              disabled={
                !managedProfile || managedProfile.isDefault || isDeleting
              }
              onClick={() => setShowDeleteConfirm(true)}
            >
              <Trash2 className="mr-2 h-4 w-4" />
              {t("commonConfigProfiles.delete")}
            </Button>
            <div className="flex items-center gap-3">
              <Button
                type="button"
                variant="outline"
                disabled={
                  !managedProfile || managedProfile.isDefault || isSaving
                }
                onClick={() => void applyManagedProfile()}
              >
                {t("commonConfigProfiles.apply", {
                  defaultValue: "应用到磁盘",
                })}
              </Button>
              <Button
                type="button"
                variant="outline"
                onClick={() => void extractFromProviderBase()}
                disabled={!managedProfile || isExtracting}
              >
                {isExtracting ? (
                  <Loader2 className="mr-2 h-4 w-4 animate-spin" />
                ) : (
                  <Download className="mr-2 h-4 w-4" />
                )}
                {t("commonConfigProfiles.extract")}
              </Button>
              <Button
                type="button"
                onClick={() => void requestSaveManagedProfile()}
                disabled={!managedProfile || isSaving}
              >
                <Save className="mr-2 h-4 w-4" />
                {isSaving
                  ? t("common.saving")
                  : t("commonConfigProfiles.saveProfile")}
              </Button>
            </div>
          </div>
        }
      >
        <div className="grid gap-6 md:grid-cols-[14rem_minmax(0,1fr)]">
          <div className="space-y-2 border-b border-border-default pb-4 md:border-b-0 md:border-r md:pb-0 md:pr-5">
            {appId === "codex" && (
              <div className="mb-3 flex gap-1 rounded-lg border border-border-default p-1">
                <button
                  type="button"
                  className={`flex-1 rounded-md px-2 py-1 text-xs transition-colors ${
                    activeKind === "global"
                      ? "bg-muted text-foreground"
                      : "text-muted-foreground hover:text-foreground"
                  }`}
                  onClick={() => requestKindSwitch("global")}
                >
                  {t("commonConfigProfiles.kindGlobal", {
                    defaultValue: "全局",
                  })}
                </button>
                <button
                  type="button"
                  className={`flex-1 rounded-md px-2 py-1 text-xs transition-colors ${
                    activeKind === "provider"
                      ? "bg-muted text-foreground"
                      : "text-muted-foreground hover:text-foreground"
                  }`}
                  onClick={() => requestKindSwitch("provider")}
                >
                  {t("commonConfigProfiles.kindProvider", {
                    defaultValue: "供应商",
                  })}
                </button>
              </div>
            )}
            <Button
              type="button"
              variant="outline"
              size="sm"
              className="mb-3 w-full text-sm"
              disabled={isCreating}
              onClick={requestCreateProfile}
            >
              <Plus className="mr-2 h-4 w-4" />
              {isCreating
                ? t("common.loading")
                : t("commonConfigProfiles.create")}
            </Button>
            {activeKind === "global" && globalProfiles.length > 0 && (
              <>
                <p className="px-1 pt-1 text-xs font-medium text-muted-foreground">
                  {t("commonConfigProfiles.kindGlobal", {
                    defaultValue: "全局",
                  })}
                </p>
                {globalProfiles.map((profile) => (
                  <button
                    key={profile.id}
                    type="button"
                    onClick={() => requestManagedProfileSelection(profile)}
                    className={`w-full rounded-md px-3 py-2 text-left text-sm transition-colors ${
                      managedProfileId === profile.id
                        ? "bg-muted text-foreground"
                        : "text-muted-foreground hover:bg-muted/60 hover:text-foreground"
                    }`}
                  >
                    {profile.name}
                  </button>
                ))}
              </>
            )}
            {activeKind === "provider" && providerProfiles.length > 0 && (
              <>
                <p className="px-1 pt-1 text-xs font-medium text-muted-foreground">
                  {t("commonConfigProfiles.kindProvider", {
                    defaultValue: "供应商",
                  })}
                </p>
                {providerProfiles.map((profile) => (
                  <button
                    key={profile.id}
                    type="button"
                    onClick={() => requestManagedProfileSelection(profile)}
                    className={`w-full rounded-md px-3 py-2 text-left text-sm transition-colors ${
                      managedProfileId === profile.id
                        ? "bg-muted text-foreground"
                        : "text-muted-foreground hover:bg-muted/60 hover:text-foreground"
                    }`}
                  >
                    {profile.name}
                  </button>
                ))}
              </>
            )}
          </div>

          {managedProfile && (
            <div className="min-w-0 space-y-4">
              <div className="space-y-2">
                <Label htmlFor="common-config-profile-name">
                  {t("commonConfigProfiles.name")}
                </Label>
                <Input
                  id="common-config-profile-name"
                  value={draftName}
                  disabled={managedProfile.isDefault}
                  onChange={(event) => setDraftName(event.target.value)}
                />
              </div>
              <div className="space-y-2">
                <Label>{t("commonConfigProfiles.content")}</Label>
                <p className="text-xs text-muted-foreground">
                  {t(`commonConfigProfiles.${appId}FormatHint`)}
                </p>
                <JsonEditor
                  value={draftContent}
                  onChange={setDraftContent}
                  rows={18}
                  showValidation={appId !== "codex"}
                  language={editorLanguage}
                />
              </div>
            </div>
          )}
        </div>
      </FullScreenPanel>

      <ConfirmDialog
        isOpen={showDiscardWarning}
        variant="destructive"
        zIndex="top"
        title={t("commonConfigProfiles.dirtyTitle")}
        message={t("commonConfigProfiles.dirtyMessage")}
        confirmText={t("commonConfigProfiles.discard")}
        cancelText={t("commonConfigProfiles.continueEditing")}
        onConfirm={() => {
          setShowDiscardWarning(false);
          if (pendingCreate) {
            setPendingCreate(false);
            void createProfile();
          } else if (pendingKind) {
            const target = pendingKind;
            setPendingKind(null);
            performKindSwitch(target);
          } else if (pendingManagedProfileId) {
            const profile = profiles.find(
              (candidate) => candidate.id === pendingManagedProfileId,
            );
            if (profile) selectManagedProfile(profile);
            setPendingManagedProfileId(null);
          } else {
            setIsManagerOpen(false);
          }
        }}
        onCancel={() => {
          setShowDiscardWarning(false);
          setPendingManagedProfileId(null);
          setPendingCreate(false);
          setPendingKind(null);
        }}
      />
      <ConfirmDialog
        isOpen={showDeleteConfirm}
        variant="destructive"
        zIndex="top"
        title={t("commonConfigProfiles.deleteTitle")}
        message={t("commonConfigProfiles.deleteMessage", {
          name: managedProfile?.name ?? "",
        })}
        confirmText={t("commonConfigProfiles.delete")}
        onConfirm={() => void deleteManagedProfile()}
        onCancel={() => setShowDeleteConfirm(false)}
      />
    </>
  );
}
