import {
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
  forwardRef,
} from "react";
import { useTranslation } from "react-i18next";
import { CommonConfigEditor } from "./CommonConfigEditor";
import { EffectiveConfigPreview } from "./EffectiveConfigPreview";
import { useLayeredConfig, useLiveConfigWatch } from "@/hooks/useLayeredConfig";
import { useQueryClient } from "@tanstack/react-query";
import { splitProviderConfigText } from "@/lib/api/config";

/** 142: 子页 Tab 按需渲染的区块;默认全部 */
export type LayeredSectionKind = "routing" | "common" | "effective";

interface ClaudeLayeredConfigEditorProps {
  sections?: LayeredSectionKind[];
  value: string;
  onChange: (value: string) => void;
  /** 通用面板数据源:当前所选档案的内容(default=磁盘实时,自建=档案 content) */
  commonText: string;
  /** default 档案只读,自建档案可编辑 */
  commonReadOnly?: boolean;
  /** 自建档案内容变更时上提(写回档案) */
  onCommonChange?: (value: string) => void;
}

/**
 * 编辑器向保存端暴露的当前拆分结构(所见即所存)。
 * 拆分尚未就绪时 `routingCache` 为 null,保存端回退到缓存值即可。
 */
export interface ClaudeEditorHandle {
  routingText: string;
  commonText: string;
  routingCache: string | null;
  /** 首次拆分是否已完成;未就绪时保存端应回退到缓存值 */
  hydrated: boolean;
}

interface SplitState {
  routingText: string;
  routing: Record<string, unknown>;
}

/**
 * Claude 的三层配置编辑器
 *
 * 与 Codex、Gemini 同一结构:路由、通用、只读合并预览。
 * Claude 的端点与凭据混在 `env` 表里,拆层由后端按嵌套路由路径完成。
 */
export const ClaudeLayeredConfigEditor = forwardRef<
  ClaudeEditorHandle,
  ClaudeLayeredConfigEditorProps
>(
  (
    {
      value,
      onChange,
      commonText,
      commonReadOnly = false,
      onCommonChange,
      sections = ["routing", "common", "effective"],
    },
    ref,
  ) => {
    const { t } = useTranslation();
    const queryClient = useQueryClient();
    const [split, setSplit] = useState<SplitState | null>(null);
    const [stale, setStale] = useState(false);
    const selfEmitted = useRef<string | null>(null);
    const routingCacheRef = useRef<string | null>(null);

    useImperativeHandle(ref, () => ({
      get routingText() {
        return split?.routingText ?? "";
      },
      get commonText() {
        return commonText;
      },
      get routingCache() {
        return routingCacheRef.current;
      },
      get hydrated() {
        return split !== null;
      },
    }));

    useEffect(() => {
      if (selfEmitted.current === value) return;
      let cancelled = false;
      void splitProviderConfigText("claude", value)
        .then((result) => {
          if (cancelled) return;
          setSplit({
            routingText: result.routingText,
            routing: result.routing,
          });
          routingCacheRef.current = result.routingText;
          setStale(false);
        })
        .catch(() => {
          // 输入过程中暂时无法解析时保留上一次的拆分结果
        });
      return () => {
        cancelled = true;
      };
    }, [value]);

    const commonEditorReadOnly = commonReadOnly || !onCommonChange;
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

    const layered = useLayeredConfig({
      app: "claude",
      routing: split?.routing ?? {},
      common: parseCommon(commonText),
      enabled: Boolean(split),
    });

    useLiveConfigWatch("claude", () => {
      void layered.refetch();
      void queryClient.invalidateQueries({
        queryKey: ["commonConfigProfilesLive", "claude"],
      });
    });

    const handleRoutingChange = (text: string) => {
      setSplit((current) =>
        current ? { ...current, routingText: text } : current,
      );
      selfEmitted.current = null;
      routingCacheRef.current = text;
      onChange(text);
    };

    return (
      <div className="space-y-6">
        {stale && sections.includes("routing") && (
          <p
            role="alert"
            className="text-xs text-kaiser-600 dark:text-kaiser-400"
          >
            {t("layeredConfig.draftStale", {
              defaultValue: "当前内容尚未成功同步到预览,请检查配置语法",
            })}
          </p>
        )}
        {sections.includes("routing") && (
          <div className="space-y-2">
            <h3 className="text-sm font-medium text-foreground">
              {t("layeredConfig.routingSection", {
                defaultValue: "供应商配置",
              })}
            </h3>
            <CommonConfigEditor
              value={split?.routingText ?? ""}
              onChange={handleRoutingChange}
            />
          </div>
        )}

        {sections.includes("common") && (
          <div className="space-y-2">
            <CommonConfigEditor
              value={commonText}
              onChange={
                commonEditorReadOnly
                  ? () => {}
                  : (text) => onCommonChange?.(text)
              }
            />
            {commonEditorReadOnly && (
              <p className="text-xs text-muted-foreground">
                {t("layeredConfig.defaultReadOnly", {
                  defaultValue: "default 通用配置只读,请到管理档案中编辑",
                })}
              </p>
            )}
          </div>
        )}

        {sections.includes("effective") && (
          <EffectiveConfigPreview
            app="claude"
            routing={split?.routing ?? {}}
            common={parseCommon(commonText)}
          />
        )}
      </div>
    );
  },
);
