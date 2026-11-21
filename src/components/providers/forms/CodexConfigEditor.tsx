import {
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
  forwardRef,
} from "react";
import { useTranslation } from "react-i18next";
import { CodexAuthSection, CodexConfigSection } from "./CodexConfigSections";
import { EffectiveConfigPreview } from "./EffectiveConfigPreview";
import { useLayeredConfig, useLiveConfigWatch } from "@/hooks/useLayeredConfig";
import { useQueryClient } from "@tanstack/react-query";
import { parse as parseToml } from "smol-toml";
import { normalizeTomlText } from "@/utils/textNormalization";
import { splitProviderConfigText } from "@/lib/api/config";

interface CodexConfigEditorProps {
  authValue: string;

  configValue: string;

  /** 142: 子页 Tab 按需渲染的区块;默认全部 */
  sections?: ("routing" | "common" | "effective" | "auth")[];

  /** 通用面板数据源:当前所选档案的内容(default=磁盘实时,自建=档案 content) */
  commonText: string;

  /** default 档案只读,自建档案可编辑 */
  commonReadOnly?: boolean;

  /** 自建档案内容变更时上提(写回档案) */
  onCommonChange?: (value: string) => void;

  onAuthChange: (value: string) => void;

  onRoutingChange: (value: string) => void;

  onAuthBlur?: () => void;

  authError: string;

  configError: string; // config.toml 错误提示
}

/**
 * 编辑器向保存端暴露的当前拆分结构。
 *
 * `routingText` 是用户正在编辑的真相来源(所见);保存供应商时只存路由。
 */
export interface CodexEditorHandle {
  routingText: string;
  commonText: string;
  /** 路由文本;保存端读取它作为供应商存储配置 */
  routingCache: string | null;
  /** 首次拆分是否已完成;未就绪时保存端应回退到缓存值 */
  hydrated: boolean;
}

interface SplitState {
  routingText: string;
  routing: Record<string, unknown>;
}

const CodexConfigEditor = forwardRef<CodexEditorHandle, CodexConfigEditorProps>(
  (
    {
      authValue,
      configValue,
      sections = ["routing", "common", "effective", "auth"],
      commonText,
      commonReadOnly = false,
      onCommonChange,
      onAuthChange,
      onRoutingChange,
      onAuthBlur,
      authError,
      configError,
    },
    ref,
  ) => {
    const { t } = useTranslation();
    const queryClient = useQueryClient();
    const [split, setSplit] = useState<SplitState | null>(null);
    const [stale, setStale] = useState(false);
    const selfEmitted = useRef<string | null>(null);
    /** 最近一次成功拆出的路由文本;供保存端读取 */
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
      void splitProviderConfigText("codex", configValue)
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
          // 文本暂时无法解析(用户正在输入)时保留上一次的拆分结果
        });
      return () => {
        cancelled = true;
      };
    }, [configValue]);

    // 通用面板只读(选 default 时)。自建档案可编辑:onCommonChange 上提。
    const commonEditorReadOnly = commonReadOnly || !onCommonChange;

    // 解析通用内容用于预览(TOML → 对象;前端只渲染,合成在后端)
    const parseCommon = (text: string): Record<string, unknown> | undefined => {
      if (!text.trim()) return undefined;
      try {
        const parsed = parseToml(normalizeTomlText(text)) as unknown;
        return parsed && typeof parsed === "object"
          ? (parsed as Record<string, unknown>)
          : undefined;
      } catch {
        return undefined;
      }
    };

    const layered = useLayeredConfig({
      app: "codex",
      routing: split?.routing ?? {},
      common: parseCommon(commonText),
      enabled: Boolean(split),
    });

    // 外部修改 Harness 配置时,磁盘版本立即取代未保存草稿并明确提示
    useLiveConfigWatch("codex", () => {
      void layered.refetch();
      void queryClient.invalidateQueries({
        queryKey: ["commonConfigProfilesLive", "codex"],
      });
    });

    const handleRoutingChange = (text: string) => {
      setSplit((current) =>
        current ? { ...current, routingText: text } : current,
      );
      selfEmitted.current = null;
      routingCacheRef.current = text;
      onRoutingChange(text);
    };

    return (
      <div className="space-y-6">
        {stale && (
          <p
            role="alert"
            className="text-xs text-kaiser-600 dark:text-kaiser-400"
          >
            {t("layeredConfig.draftStale", {
              defaultValue: "当前内容尚未成功同步到预览,请检查 TOML 语法",
            })}
          </p>
        )}
        {/* 一层:供应商路由配置 */}
        {sections.includes("routing") && (
          <CodexConfigSection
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
          <CodexConfigSection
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
            app="codex"
            routing={split?.routing ?? {}}
            common={parseCommon(commonText)}
          />
        )}

        {/* 凭据文件 */}
        {sections.includes("auth") && (
          <CodexAuthSection
            value={authValue}
            onChange={onAuthChange}
            onBlur={onAuthBlur}
            error={authError}
          />
        )}
      </div>
    );
  },
);

export default CodexConfigEditor;
