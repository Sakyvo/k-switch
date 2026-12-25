import { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";

import { FullScreenPanel } from "@/components/common/FullScreenPanel";
import ApiKeyInput from "@/components/providers/forms/ApiKeyInput";
import { EndpointField } from "@/components/providers/forms/shared/EndpointField";
import EndpointSpeedTest from "@/components/providers/forms/EndpointSpeedTest";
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
import { Switch } from "@/components/ui/switch";
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from "@/components/ui/tooltip";
import { PiModelsEditor } from "@/components/pi/PiModelsEditor";
import { PiHeadersEditor } from "@/components/pi/PiHeadersEditor";
import {
  headerError,
  headerMap,
  headersToRows,
  type PiHeaderRow,
} from "@/utils/piHeaders";

export const PI_API_TYPES = [
  "openai-completions",
  "openai-responses",
  "azure-openai-responses",
  "anthropic-messages",
  "google-generative-ai",
] as const;

/** 结构化编辑的 compat 常用子集 */
const COMPAT_KEYS = [
  "supportsDeveloperRole",
  "supportsUsageInStreaming",
  "supportsReasoningEffort",
  "supportsStore",
  "supportsFinishReason",
  "maxTokensField",
] as const;

function newProviderCompat(api: string): Record<string, unknown> {
  if (api === "openai-completions")
    return {
      supportsDeveloperRole: false,
      supportsStore: false,
      supportsUsageInStreaming: false,
      maxTokensField: "max_tokens",
    };
  if (api === "openai-responses" || api === "azure-openai-responses") {
    return { supportsDeveloperRole: false };
  }
  return {};
}

export interface PiProviderFormValue {
  key: string;
  config: Record<string, unknown>;
}

interface PiProviderFormPanelProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** 表单初始值（含复制预填充）。null = 全新新增 */
  initial?: PiProviderFormValue | null;
  /**
   * 被编辑的原始键。null = 新增（或复制）；非 null = 编辑既有键。
   * 不与 initial 二合一，解决「复制的 initial.key 不是原键」的改名单歧义。
   */
  originalKey?: string | null;
  existingKeys: string[];
  onSave: (
    value: PiProviderFormValue,
    originalKey: string | null,
  ) => Promise<void>;
}

export function PiProviderFormPanel({
  open,
  onOpenChange,
  initial,
  originalKey = null,
  existingKeys,
  onSave,
}: PiProviderFormPanelProps) {
  const { t } = useTranslation();
  /** add/edit 由 originalKey 决定，不看 initial */
  const isEdit = originalKey !== null && originalKey !== undefined;

  const [key, setKey] = useState("");
  const [baseUrl, setBaseUrl] = useState("");
  const [apiKey, setApiKey] = useState("");
  const [api, setApi] = useState<string>("openai-completions");
  const [headers, setHeaders] = useState<PiHeaderRow[]>([]);
  const [authHeader, setAuthHeader] = useState(false);
  const [compat, setCompat] = useState<Record<string, unknown>>({});
  const compatEdited = useRef(false);
  const editedCompatKeys = useRef(new Set<string>());
  const compatKeys =
    api === "openai-completions"
      ? COMPAT_KEYS
      : api === "openai-responses" || api === "azure-openai-responses"
        ? (["supportsDeveloperRole"] as const)
        : [];
  const [models, setModels] = useState<Record<string, unknown>[]>([]);
  const extraRestRef = useRef<Record<string, unknown>>({});
  const [saving, setSaving] = useState(false);
  const [saveFailed, setSaveFailed] = useState(false);
  const [isEndpointModalOpen, setIsEndpointModalOpen] = useState(false);

  useEffect(() => {
    if (!open) return;
    const config = (initial?.config ?? {}) as Record<string, unknown>;
    setSaveFailed(false);
    setKey(initial?.key ?? "");
    setBaseUrl(typeof config.baseUrl === "string" ? config.baseUrl : "");
    setApiKey(typeof config.apiKey === "string" ? config.apiKey : "");
    const initialApi =
      typeof config.api === "string" ? config.api : "openai-completions";
    setApi(initialApi);
    setHeaders(headersToRows(config.headers));
    setAuthHeader(config.authHeader === true);
    compatEdited.current = false;
    editedCompatKeys.current.clear();
    setCompat(
      !initial && !isEdit
        ? newProviderCompat(initialApi)
        : config.compat &&
            typeof config.compat === "object" &&
            !Array.isArray(config.compat)
          ? { ...(config.compat as Record<string, unknown>) }
          : {},
    );
    setModels(
      Array.isArray(config.models)
        ? (config.models as Record<string, unknown>[])
        : [],
    );
    const known = new Set([
      "baseUrl",
      "apiKey",
      "api",
      "headers",
      "authHeader",
      "compat",
      "models",
      "name",
    ]);
    const rest: Record<string, unknown> = {};
    for (const [k, v] of Object.entries(config)) {
      if (!known.has(k)) rest[k] = v;
    }
    extraRestRef.current = rest;
  }, [open, initial, isEdit]);

  const changeApi = (nextApi: string) => {
    setApi(nextApi);
    if (initial || isEdit) return;
    setCompat((current) => {
      const next = { ...current };
      const defaults = newProviderCompat(nextApi);
      for (const key of COMPAT_KEYS) {
        if (editedCompatKeys.current.has(key)) continue;
        if (Object.prototype.hasOwnProperty.call(defaults, key))
          next[key] = defaults[key];
        else delete next[key];
      }
      return next;
    });
  };

  const headersIssue = useMemo(() => headerError(headers), [headers]);

  const keyError = useMemo(() => {
    const trimmed = key.trim();
    if (!trimmed) return t("pi.form.keyRequired");
    if (
      isEdit &&
      originalKey &&
      trimmed !== originalKey &&
      existingKeys.includes(trimmed)
    )
      return t("pi.form.keyExists");
    if (!isEdit && existingKeys.includes(trimmed))
      return t("pi.form.keyExists");
    return null;
  }, [key, existingKeys, isEdit, originalKey, t]);

  const buildConfig = (): Record<string, unknown> | null => {
    // 132: 扩展 JSON 编辑器已移除;未知字段原样透传,不丢用户已有数据。
    const config: Record<string, unknown> = { ...extraRestRef.current };
    if (initial && typeof initial.config.name === "string") {
      config.name = initial.config.name;
    }
    const hadModels = !initial || Array.isArray(initial.config.models);
    if (hadModels) config.models = models;
    config.baseUrl = baseUrl.trim();
    config.apiKey = apiKey.trim() ? apiKey : "";
    config.api = api;
    const headerValues = headerMap(headers);
    if (Object.keys(headerValues).length > 0) config.headers = headerValues;
    else delete config.headers;
    if (authHeader) config.authHeader = true;
    else delete config.authHeader;
    if (
      !compatEdited.current &&
      initial &&
      Object.prototype.hasOwnProperty.call(initial.config, "compat")
    ) {
      config.compat = initial.config.compat;
    } else if (Object.keys(compat).length > 0) config.compat = compat;
    else delete config.compat;
    return config;
  };

  const submit = async () => {
    if (keyError || headersIssue) return;
    const config = buildConfig();
    if (!config) return;
    setSaveFailed(false);
    setSaving(true);
    try {
      await onSave({ key: key.trim(), config }, originalKey ?? null);
      onOpenChange(false);
    } catch {
      setSaveFailed(true);
    } finally {
      setSaving(false);
    }
  };

  return (
    <FullScreenPanel
      isOpen={open}
      title={isEdit ? t("pi.form.editTitle") : t("pi.form.addTitle")}
      onClose={() => onOpenChange(false)}
      showCloseButton
      footer={
        <div className="flex justify-end gap-2">
          <Button variant="ghost" onClick={() => onOpenChange(false)}>
            {t("common.cancel")}
          </Button>
          <Button
            onClick={() => void submit()}
            disabled={saving || Boolean(keyError) || Boolean(headersIssue)}
          >
            {t("common.save")}
          </Button>
        </div>
      }
    >
      <div className="w-full space-y-6">
        {saveFailed && (
          <p role="alert" className="text-sm text-destructive">
            {t("pi.saveFailed")}
          </p>
        )}
        {/* 上段:基础字段 + 模型配置 */}
        {/* 供应商名称整行（105） */}
        <div className="space-y-1.5">
          <Label htmlFor="pi-key">{t("pi.form.key")}</Label>
          <Input
            id="pi-key"
            value={key}
            onChange={(e) => setKey(e.target.value)}
          />
          {keyError && <p className="text-xs text-destructive">{keyError}</p>}
        </div>

        <div className="grid grid-cols-1 gap-6 min-[1000px]:grid-cols-2 min-[1000px]:items-start">
          {/* 左栏:供应商基础字段 */}
          <div className="space-y-4">
            <EndpointField
              id="pi-baseurl"
              label={t("pi.form.baseUrl")}
              value={baseUrl}
              onChange={setBaseUrl}
              placeholder="https://api.example.com/v1"
              showManageButton
              onManageClick={() => setIsEndpointModalOpen(true)}
            />

            <div className="space-y-1.5">
              <ApiKeyInput
                id="pi-apikey"
                label={t("pi.form.apiKey")}
                value={apiKey}
                onChange={setApiKey}
                placeholder={t("pi.form.apiKeyPlaceholder")}
              />
            </div>

            <div className="space-y-1.5">
              <Label htmlFor="pi-api">{t("pi.form.api")}</Label>
              <Select value={api} onValueChange={changeApi}>
                <SelectTrigger id="pi-api" className="w-full">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {PI_API_TYPES.map((v) => (
                    <SelectItem key={v} value={v}>
                      {v}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
          </div>

          {/* 右栏:模型管理(行内编辑 + 拉取) */}
          <div className="space-y-2">
            <EndpointSpeedTest
              appId="pi"
              providerId={originalKey ?? undefined}
              value={baseUrl}
              onChange={setBaseUrl}
              initialEndpoints={[]}
              visible={isEndpointModalOpen}
              onClose={() => setIsEndpointModalOpen(false)}
              autoSelect={false}
              onAutoSelectChange={() => {}}
              onCustomEndpointsChange={() => {}}
            />

            <PiModelsEditor
              models={models}
              onChange={setModels}
              providerBaseUrl={baseUrl.trim()}
              providerApiKey={apiKey}
              providerApi={api}
              providerHeaders={headerMap(headers)}
            />
          </div>
        </div>

        {/* 下段:高级配置(模型配置下方) */}
        <div className="grid grid-cols-1 gap-6 min-[1000px]:grid-cols-2 min-[1000px]:items-start">
          <div className="space-y-4">
            <div className="space-y-2">
              <PiHeadersEditor rows={headers} onChange={setHeaders} />
              {headersIssue && (
                <p role="alert" className="text-xs text-destructive">
                  {t(
                    `pi.headerTemplates.errors.${
                      headersIssue.code === "invalidName"
                        ? "headerNameInvalid"
                        : headersIssue.code === "invalidValue"
                          ? "headerValueInvalid"
                          : "headerDuplicate"
                    }`,
                    { row: headersIssue.row },
                  )}
                </p>
              )}
            </div>

            <div className="flex items-center justify-between">
              <Label htmlFor="pi-authheader">{t("pi.form.authHeader")}</Label>
              <Switch
                id="pi-authheader"
                checked={authHeader}
                onCheckedChange={setAuthHeader}
              />
            </div>
          </div>

          {compatKeys.length > 0 && (
            <TooltipProvider>
              <div className="space-y-1.5">
                <Label>{t("pi.form.compat")}</Label>
                <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                  {compatKeys.map((k) => {
                    const present = Object.prototype.hasOwnProperty.call(
                      compat,
                      k,
                    );
                    const tokenField = k === "maxTokensField";
                    const supported = tokenField
                      ? compat[k] === "max_tokens" ||
                        compat[k] === "max_completion_tokens"
                      : typeof compat[k] === "boolean";
                    const value = !present
                      ? "auto"
                      : supported
                        ? String(compat[k])
                        : "preserved";
                    return (
                      <div key={k} className="space-y-1.5 min-w-0">
                        <Tooltip>
                          <TooltipTrigger asChild>
                            <Label
                              htmlFor={`pi-compat-${k}`}
                              tabIndex={0}
                              className="block break-all cursor-help"
                            >
                              {k}
                            </Label>
                          </TooltipTrigger>
                          <TooltipContent className="z-[100] max-w-sm text-sm">
                            {t(`pi.form.compatHints.${k}`)}
                          </TooltipContent>
                        </Tooltip>
                        <Select
                          value={value}
                          onValueChange={(nextValue) => {
                            compatEdited.current = true;
                            editedCompatKeys.current.add(k);
                            const next = { ...compat };
                            if (nextValue === "auto") delete next[k];
                            else
                              next[k] = tokenField
                                ? nextValue
                                : nextValue === "true";
                            setCompat(next);
                          }}
                        >
                          <SelectTrigger id={`pi-compat-${k}`}>
                            <SelectValue />
                          </SelectTrigger>
                          <SelectContent>
                            <SelectItem value="auto">
                              {t("pi.form.compatAuto")}
                            </SelectItem>
                            {tokenField ? (
                              <>
                                <SelectItem value="max_tokens">
                                  max_tokens
                                </SelectItem>
                                <SelectItem value="max_completion_tokens">
                                  max_completion_tokens
                                </SelectItem>
                              </>
                            ) : (
                              <>
                                <SelectItem value="true">
                                  {t("pi.form.compatSupported")}
                                </SelectItem>
                                <SelectItem value="false">
                                  {t("pi.form.compatUnsupported")}
                                </SelectItem>
                              </>
                            )}
                            {value === "preserved" && (
                              <SelectItem value="preserved" disabled>
                                {t("pi.form.compatPreserved")}
                              </SelectItem>
                            )}
                          </SelectContent>
                        </Select>
                      </div>
                    );
                  })}
                </div>
              </div>
            </TooltipProvider>
          )}
        </div>
      </div>
    </FullScreenPanel>
  );
}
