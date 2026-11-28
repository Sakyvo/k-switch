import { forwardRef, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { Save, Settings2 } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Tabs, TabsList, TabsTrigger, TabsContent } from "@/components/ui/tabs";
import {
  FullScreenPanel,
  FullScreenPanelHeaderActions,
} from "@/components/common/FullScreenPanel";
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from "@/components/ui/tooltip";
import { ConfirmDialog } from "@/components/ConfirmDialog";
import { EffectiveConfigPreview } from "@/components/providers/forms/EffectiveConfigPreview";
import CodexConfigEditor, {
  type CodexEditorHandle,
} from "@/components/providers/forms/CodexConfigEditor";
import {
  ClaudeLayeredConfigEditor,
  type ClaudeEditorHandle,
} from "@/components/providers/forms/ClaudeLayeredConfigEditor";
import GeminiConfigEditor, {
  type GeminiEditorHandle,
} from "@/components/providers/forms/GeminiConfigEditor";
import { splitProviderConfigText } from "@/lib/api/config";

type AppId = "codex" | "claude" | "gemini";

type SectionKind = "routing" | "common" | "effective";

interface ConfigSectionsEntryAreaProps {
  appId: AppId;
  /** 编辑器快照句柄,由父级持有,保存链路与编辑器 ref 保持统一 */
  codexEditorRef: React.MutableRefObject<CodexEditorHandle | null>;
  claudeEditorRef: React.MutableRefObject<ClaudeEditorHandle | null>;
  geminiEditorRef: React.MutableRefObject<GeminiEditorHandle | null>;
  /** 路由层当前内容(受控;即表单 settingsConfig 的拆分产物) */
  routingText: string;
  onRoutingChange: (text: string) => void;
  configError: string;
  /** 凭据(codex auth / gemini env) —— 141/142: 子页不再展示,仅供保存链路透传 */
  authValue: string;
  onAuthChange: (text: string) => void;
  onAuthBlur?: () => void;
  authError: string;
  envValue: string;
  onEnvChange: (text: string) => void;
  envError?: string;
  /** 通用层(来源=所选档案) */
  commonText: string;
  commonReadOnly: boolean;
  onCommonChange?: (value: string) => void;
  /** 磁盘基准路由文本(已保存供应商);null = 新建,走快照对比 */
  diskRoutingText: string | null;
  /** 挂载时路由文本快照(新建场景脏检基准) */
  snapshotRoutingText: string;
  /** 146: 面板内「保存」出口 —— 由父级提交同一张 provider 表单 */
  onSave?: () => void;
  /** 146: 保存进行中(禁用保存按钮,避免重复提交) */
  isSaving?: boolean;
}

/**
 * 142:三条配置入口融合为单一「配置管理」按钮;子页为
 * 顶部 Tabs(供应商配置 / 通用配置 / 有效配置),每个 Tab 只渲染自己的内容。
 *
 * 145:脏检采用文件级进入快照 —— 打开子页后等待编辑器 hydration 完成,
 * 对 {routing, common} 建立规范化快照;Tab 切换不重置;未修改或改回原值
 * 关闭不提示;实际差异才提示;放弃恢复快照。
 */
export const ConfigSectionsEntryArea = forwardRef<
  HTMLDivElement,
  ConfigSectionsEntryAreaProps
>(function ConfigSectionsEntryArea(
  {
    appId,
    codexEditorRef,
    claudeEditorRef,
    geminiEditorRef,
    routingText,
    onRoutingChange,
    configError,
    authValue,
    onAuthChange,
    onAuthBlur,
    authError,
    envValue,
    onEnvChange,
    envError,
    commonText,
    commonReadOnly,
    onCommonChange,
    onSave,
    isSaving = false,
  },
  _ref,
) {
  /** 145: 子页脏检基准规范化 —— 行尾与文件尾噪声不构成「已修改」 */
  function normalizeConfigText(text: string): string {
    const withoutBom = text.charCodeAt(0) === 0xfeff ? text.slice(1) : text;
    return withoutBom.replace(/\r\n?/g, "\n").trimEnd();
  }

  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const [tab, setTab] = useState<SectionKind>("routing");
  const [discardOpen, setDiscardOpen] = useState(false);
  const [routingObject, setRoutingObject] = useState<
    Record<string, unknown> | undefined
  >(undefined);

  /** 145: 进入子页后的文件级快照;关闭时清空 */
  const snapshotRef = useRef<{ routing: string; common: string } | null>(null);

  const editorHandle = () =>
    appId === "codex"
      ? codexEditorRef.current
      : appId === "gemini"
        ? geminiEditorRef.current
        : claudeEditorRef.current;

  // 145: 打开期间轮询等 hydration,就绪即建立快照(只建一次)
  useEffect(() => {
    if (!open) return;
    const timer = setInterval(() => {
      const h = editorHandle();
      if (h && h.hydrated && snapshotRef.current === null) {
        snapshotRef.current = {
          routing: normalizeConfigText(h.routingText),
          common: normalizeConfigText(commonText),
        };
      }
      if (snapshotRef.current !== null) clearInterval(timer);
    }, 100);
    return () => clearInterval(timer);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open]);

  // 144: 有效配置由当前路由文本实时拆分 + 通用片段合并
  useEffect(() => {
    if (!open) return;
    let cancelled = false;
    void splitProviderConfigText(appId, routingText)
      .then((result) => {
        if (!cancelled) setRoutingObject(result.routing);
      })
      .catch(() => {
        if (!cancelled) setRoutingObject(undefined);
      });
    return () => {
      cancelled = true;
    };
  }, [open, appId, routingText]);

  const parseCommon = (text: string): Record<string, unknown> | undefined => {
    if (!text.trim()) return undefined;
    try {
      const parsed = JSON.parse(text);
      return parsed && typeof parsed === "object"
        ? (parsed as Record<string, unknown>)
        : undefined;
    } catch {
      return undefined;
    }
  };

  const requestClose = () => {
    const snapshot = snapshotRef.current;
    const h = editorHandle();
    // 快照未就绪(极端:hydration 一直未完成)时不拦截关闭
    if (!snapshot || !h) {
      setOpen(false);
      return;
    }
    const routingNow = normalizeConfigText(h.routingText);
    const commonNow = normalizeConfigText(commonText);
    if (routingNow !== snapshot.routing || commonNow !== snapshot.common) {
      setDiscardOpen(true);
      return;
    }
    setOpen(false);
  };

  /**
   * 146: 面板内保存。
   *
   * 配置管理是全屏面板,会盖住父级表单底部的保存按钮;此前只能「返回」并
   * 触发放弃更改提示,等于无法保存。这里把保存收敛为与面板外完全相同的
   * 提交出口:`requestSubmit()` 同一张 `#provider-form`。
   *
   * 先关面板再提交 —— 校验失败时错误提示落在表单本体上,否则会被面板遮住
   * 表现为「点了保存没反应」。
   */
  const handleSave = () => {
    snapshotRef.current = null;
    setDiscardOpen(false);
    setOpen(false);
    onSave?.();
  };

  const discardAndClose = () => {
    const snapshot = snapshotRef.current;
    if (snapshot) {
      onRoutingChange(snapshot.routing);
      onCommonChange?.(snapshot.common);
    }
    setDiscardOpen(false);
    setOpen(false);
  };

  const effectiveEmpty = !routingText.trim() && !commonText.trim();

  return (
    <div className="contents" data-testid="config-sections-entry-area">
      <FullScreenPanelHeaderActions>
        <TooltipProvider>
          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                type="button"
                variant="outline"
                size="icon"
                className="rounded-lg select-none"
                aria-label={t("layeredConfig.manageEntry", {
                  defaultValue: "配置管理",
                })}
                style={{ WebkitAppRegion: "no-drag" } as React.CSSProperties}
                data-testid="config-manage-entry"
                onClick={() => {
                  setTab("routing");
                  snapshotRef.current = null;
                  setOpen(true);
                }}
              >
                <Settings2 className="h-4 w-4" />
              </Button>
            </TooltipTrigger>
            <TooltipContent className="z-[100]">
              {t("layeredConfig.manageEntry", { defaultValue: "配置管理" })}
            </TooltipContent>
          </Tooltip>
        </TooltipProvider>
      </FullScreenPanelHeaderActions>

      <FullScreenPanel
        isOpen={open}
        title={t("layeredConfig.manageEntry", { defaultValue: "配置管理" })}
        onClose={requestClose}
        footer={
          <>
            <Button type="button" variant="outline" onClick={requestClose}>
              {t("common.cancel")}
            </Button>
            <Button
              type="button"
              onClick={handleSave}
              disabled={isSaving}
              data-testid="config-manage-save"
            >
              <Save className="h-4 w-4 mr-2" />
              {t("common.save")}
            </Button>
          </>
        }
      >
        <Tabs value={tab} onValueChange={(v) => setTab(v as SectionKind)}>
          <TabsList className="mb-4 w-full">
            <TabsTrigger value="routing" className="flex-1">
              {t("layeredConfig.routingSection")}
            </TabsTrigger>
            <TabsTrigger value="common" className="flex-1">
              {t("layeredConfig.commonSection")}
            </TabsTrigger>
            <TabsTrigger value="effective" className="flex-1">
              {t("layeredConfig.effectiveSection")}
            </TabsTrigger>
          </TabsList>

          {/* 供应商配置:每 Tab 只渲染自己的内容;路由编辑器常驻挂载保持 ref */}
          <TabsContent
            forceMount
            className={tab === "routing" ? "" : "hidden"}
            value="routing"
          >
            {appId === "codex" && (
              <CodexConfigEditor
                ref={codexEditorRef}
                sections={["routing"]}
                authValue={authValue}
                configValue={routingText}
                commonText={commonText}
                commonReadOnly={commonReadOnly}
                onCommonChange={onCommonChange}
                onAuthChange={onAuthChange}
                onRoutingChange={onRoutingChange}
                onAuthBlur={onAuthBlur}
                authError={authError}
                configError={configError}
              />
            )}
            {appId === "claude" && (
              <ClaudeLayeredConfigEditor
                ref={claudeEditorRef}
                sections={["routing"]}
                value={routingText}
                onChange={onRoutingChange}
                commonText={commonText}
                commonReadOnly={commonReadOnly}
                onCommonChange={onCommonChange}
              />
            )}
            {appId === "gemini" && (
              <GeminiConfigEditor
                ref={geminiEditorRef}
                sections={["routing"]}
                envValue={envValue}
                configValue={routingText}
                commonText={commonText}
                commonReadOnly={commonReadOnly}
                onCommonChange={onCommonChange}
                onEnvChange={onEnvChange}
                onConfigChange={onRoutingChange}
                envError={envError ?? ""}
                configError={configError}
              />
            )}
          </TabsContent>

          {/* 通用配置:仅通用片段编辑器,彻底消除与供应商配置的重复 */}
          <TabsContent value="common">
            {appId === "codex" ? (
              <CodexConfigEditor
                sections={["common"]}
                authValue={authValue}
                configValue={routingText}
                commonText={commonText}
                commonReadOnly={commonReadOnly}
                onCommonChange={onCommonChange}
                onAuthChange={onAuthChange}
                onRoutingChange={onRoutingChange}
                onAuthBlur={onAuthBlur}
                authError={authError}
                configError={configError}
              />
            ) : appId === "gemini" ? (
              <GeminiConfigEditor
                sections={["common"]}
                envValue={envValue}
                configValue={routingText}
                commonText={commonText}
                commonReadOnly={commonReadOnly}
                onCommonChange={onCommonChange}
                onEnvChange={onEnvChange}
                onConfigChange={onRoutingChange}
                envError={envError ?? ""}
                configError={configError}
              />
            ) : (
              <ClaudeLayeredConfigEditor
                sections={["common"]}
                value={routingText}
                onChange={onRoutingChange}
                commonText={commonText}
                commonReadOnly={commonReadOnly}
                onCommonChange={onCommonChange}
              />
            )}
          </TabsContent>

          {/* 有效配置:主要配置文件只读合并结果;空输入给出原因说明 */}
          <TabsContent value="effective">
            {effectiveEmpty ? (
              <div className="rounded-lg border border-border-default bg-muted/30 p-4">
                <p className="text-sm text-foreground">
                  {t("layeredConfig.effectiveEmptyTitle", {
                    defaultValue: "当前没有可生成的有效配置",
                  })}
                </p>
                <p className="mt-1 text-xs text-muted-foreground">
                  {t("layeredConfig.effectiveEmptyReason", {
                    defaultValue:
                      "供应商配置与通用配置均为空;填写任一内容后即可生成合并结果。",
                  })}
                </p>
              </div>
            ) : (
              <EffectiveConfigPreview
                app={appId}
                routing={routingObject ?? {}}
                common={parseCommon(commonText)}
              />
            )}
          </TabsContent>
        </Tabs>
      </FullScreenPanel>

      <ConfirmDialog
        isOpen={discardOpen}
        zIndex="top"
        title={t("layeredConfig.exitDirtyTitle")}
        message={t("layeredConfig.exitDirtyMessage", {
          defaultValue: "当前配置尚未保存,放弃这些更改?",
        })}
        confirmText={t("layeredConfig.exitDirtyDiscard")}
        cancelText={t("layeredConfig.exitDirtyKeep")}
        onConfirm={discardAndClose}
        onCancel={() => setDiscardOpen(false)}
      />
    </div>
  );
});

export default ConfigSectionsEntryArea;
