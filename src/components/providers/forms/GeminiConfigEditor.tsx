import {
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
  forwardRef,
} from "react";
import { useTranslation } from "react-i18next";
import { GeminiEnvSection, GeminiConfigSection } from "./GeminiConfigSections";
import { EffectiveConfigPreview } from "./EffectiveConfigPreview";
import { useLayeredConfig, useLiveConfigWatch } from "@/hooks/useLayeredConfig";
import { useQueryClient } from "@tanstack/react-query";
import { splitProviderConfigText } from "@/lib/api/config";

interface GeminiConfigEditorProps {
  envValue: string;

  /** 142: 子页 Tab 按需渲染的区块;默认全部 */
  sections?: ("routing" | "common" | "effective" | "env")[];
  configValue: string;
  /** 通用面板数据源:当前所选档案的内容(default=磁盘实时,自建=档案 content) */
  commonText: string;
  /** default 档案只读,自建档案可编辑 */
  commonReadOnly?: boolean;
  /** 自建档案内容变更时上提(写回档案) */
  onCommonChange?: (value: string) => void;
  onEnvChange: (value: string) => void;
  onConfigChange: (value: string) => void;
  onEnvBlur?: () => void;
  envError: string;
  configError: string;
}

/**
 * 编辑器向保存端暴露的当前拆分结构(所见即所存)。
 * 拆分尚未就绪时 `routingCache` 为 null,保存端回退到缓存值即可。
 */
export interface GeminiEditorHandle {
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

const GeminiConfigEditor = forwardRef<
  GeminiEditorHandle,
  GeminiConfigEditorProps
>(
  (
    {
      envValue,
      sections = ["routing", "common", "effective", "env"],
      configValue,
      commonText,
      commonReadOnly = false,
      onCommonChange,
      onEnvChange,
      onConfigChange,
      onEnvBlur,
      envError,
      configError,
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
      if (selfEmitted.current === configValue) return;
      let cancelled = false;
      void splitProviderConfigText("gemini", configValue)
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
    }, [configValue]);

    // 通用面板只读(选 default 时)。自建档案可编辑:onCommonChange 上提。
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
      app: "gemini",
      routing: split?.routing ?? {},
      common: parseCommon(commonText),
      enabled: Boolean(split),
    });

    useLiveConfigWatch("gemini", () => {
      void layered.refetch();
      void queryClient.invalidateQueries({
        queryKey: ["commonConfigProfilesLive", "gemini"],
      });
    });

    const handleRoutingChange = (text: string) => {
      setSplit((current) =>
        current ? { ...current, routingText: text } : current,
      );
      selfEmitted.current = null;
      routingCacheRef.current = text;
      onConfigChange(text);
    };

    return (
      <div className="space-y-6">
        {stale && (
          <p
            role="alert"
            className="text-xs text-kaiser-600 dark:text-kaiser-400"
          >
            {t("layeredConfig.draftStale", {
              defaultValue: "当前内容尚未成功同步到预览,请检查配置语法",
            })}
          </p>
        )}
        {/* 一层:供应商路由配置 */}
        {sections.includes("routing") && (
          <GeminiConfigSection
            value={split?.routingText ?? ""}
            onChange={handleRoutingChange}
            configError={configError}
            titleOverride={t("layeredConfig.routingSection", {
              defaultValue: "供应商配置",
            })}
          />
        )}

        {/* 二层:通用配置(来源=所选档案;default 只读) */}
        {sections.includes("common") && (
          <GeminiConfigSection
            value={commonText}
            onChange={
              commonEditorReadOnly ? () => {} : (text) => onCommonChange?.(text)
            }
            configError=""
            titleOverride={t("layeredConfig.commonSection", {
              defaultValue: "通用配置",
            })}
          />
        )}
        {commonEditorReadOnly && (
          <p className="text-xs text-muted-foreground">
            {t("layeredConfig.defaultReadOnly", {
              defaultValue: "default 通用配置只读,请到管理档案中编辑",
            })}
          </p>
        )}

        {/* 三层:只读有效配置预览 */}
        {sections.includes("effective") && (
          <EffectiveConfigPreview
            app="gemini"
            routing={split?.routing ?? {}}
            common={parseCommon(commonText)}
          />
        )}

        {/* 凭据环境变量 */}
        {sections.includes("env") && (
          <GeminiEnvSection
            value={envValue}
            onChange={onEnvChange}
            onBlur={onEnvBlur}
            error={envError}
          />
        )}
      </div>
    );
  },
);

export default GeminiConfigEditor;
