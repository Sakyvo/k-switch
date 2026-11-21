import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { toast } from "sonner";
import {
  ArrowDown,
  ArrowUp,
  ChevronDown,
  Download,
  Loader2,
  Plus,
  Trash2,
} from "lucide-react";
import EndpointSpeedTest from "./EndpointSpeedTest";
import { ApiKeySection, EndpointField } from "./shared";
import { ModelSelectDialog } from "@/components/common/ModelSelectDialog";
import {
  fetchModelsForConfig,
  showFetchModelsError,
  type FetchedModel,
} from "@/lib/api/model-fetch";
import type { CodexMenuMapping, ProviderCategory } from "@/types";

interface EndpointCandidate {
  url: string;
}

interface CodexFormFieldsProps {
  providerId?: string;
  // API Key
  codexApiKey: string;
  onApiKeyChange: (key: string) => void;
  category?: ProviderCategory;
  shouldShowApiKeyLink: boolean;
  websiteUrl: string;
  isPartner?: boolean;
  partnerPromotionKey?: string;

  // Base URL
  shouldShowSpeedTest: boolean;
  codexBaseUrl: string;
  onBaseUrlChange: (url: string) => void;
  isFullUrl: boolean;
  onFullUrlChange: (value: boolean) => void;
  isEndpointModalOpen: boolean;
  onEndpointModalToggle: (open: boolean) => void;
  onCustomEndpointsChange?: (endpoints: string[]) => void;
  autoSelect: boolean;
  onAutoSelectChange: (checked: boolean) => void;

  // Model Name
  shouldShowModelField?: boolean;
  modelName?: string;
  onModelNameChange?: (model: string) => void;
  globalDefaultModel?: string;
  onGlobalDefaultModelChange?: (model: string) => Promise<string>;

  // Provider-scoped /model menu mappings
  modelMappings?: CodexMenuMapping[];
  onModelMappingsChange?: (mappings: CodexMenuMapping[]) => void;

  // Speed Test Endpoints
  speedTestEndpoints: EndpointCandidate[];
}

export function CodexFormFields({
  providerId,
  codexApiKey,
  onApiKeyChange,
  category,
  shouldShowApiKeyLink,
  websiteUrl,
  isPartner,
  partnerPromotionKey,
  shouldShowSpeedTest,
  codexBaseUrl,
  onBaseUrlChange,
  isFullUrl,
  onFullUrlChange,
  isEndpointModalOpen,
  onEndpointModalToggle,
  onCustomEndpointsChange,
  autoSelect,
  onAutoSelectChange,
  shouldShowModelField = true,
  modelName = "",
  onModelNameChange,
  globalDefaultModel = "gpt-6-astra",
  onGlobalDefaultModelChange,
  modelMappings = [],
  onModelMappingsChange,
  speedTestEndpoints,
}: CodexFormFieldsProps) {
  const { t } = useTranslation();

  const [fetchedModels, setFetchedModels] = useState<FetchedModel[]>([]);
  const [isFetchingModels, setIsFetchingModels] = useState(false);
  // 352：「获取模型列表」点击即直出选择弹窗（加载中态随拉取进度）
  const [modelPickerOpen, setModelPickerOpen] = useState(false);
  const [globalModelDraft, setGlobalModelDraft] = useState(globalDefaultModel);
  const [isSavingGlobalModel, setIsSavingGlobalModel] = useState(false);
  const [isModelListOpen, setIsModelListOpen] = useState(false);
  const globalModelMenuRef = useRef<HTMLDivElement>(null);

  // 351：候选菜单打开时，点击菜单外任意处即收起
  useEffect(() => {
    if (!isModelListOpen) return;
    const handleOutsideDown = (event: MouseEvent) => {
      if (!globalModelMenuRef.current?.contains(event.target as Node)) {
        setIsModelListOpen(false);
      }
    };
    document.addEventListener("mousedown", handleOutsideDown);
    return () => document.removeEventListener("mousedown", handleOutsideDown);
  }, [isModelListOpen]);
  const globalModelCandidates = [
    "gpt-6-astra",
    "gpt-6.1-sol",
    "gpt-6-sol",
    "gpt-6-luna",
    "gpt-5.6-sol",
  ];

  useEffect(() => {
    setGlobalModelDraft(globalDefaultModel);
  }, [globalDefaultModel]);

  const commitGlobalModel = useCallback(
    async (draft: string) => {
      const model = draft.trim();
      if (!model) {
        setGlobalModelDraft(globalDefaultModel);
        toast.error(
          t("codexConfig.globalDefaultModelRequired", {
            defaultValue: "全局默认模型不能为空",
          }),
        );
        return;
      }
      if (!onGlobalDefaultModelChange || model === globalDefaultModel) {
        setGlobalModelDraft(model);
        return;
      }
      setIsSavingGlobalModel(true);
      try {
        const saved = await onGlobalDefaultModelChange(model);
        setGlobalModelDraft(saved);
      } catch {
        setGlobalModelDraft(globalDefaultModel);
        toast.error(
          t("codexConfig.globalDefaultModelSaveFailed", {
            defaultValue: "保存全局默认模型失败",
          }),
        );
      } finally {
        setIsSavingGlobalModel(false);
      }
    },
    [globalDefaultModel, onGlobalDefaultModelChange, t],
  );

  const handleFetchModels = useCallback(() => {
    if (!codexBaseUrl || !codexApiKey) {
      showFetchModelsError(null, t, {
        hasApiKey: !!codexApiKey,
        hasBaseUrl: !!codexBaseUrl,
      });
      return;
    }
    setIsFetchingModels(true);
    setModelPickerOpen(true);
    fetchModelsForConfig(codexBaseUrl, codexApiKey, isFullUrl)
      .then((models) => {
        setFetchedModels(models);
        if (models.length === 0) {
          setModelPickerOpen(false);
          toast.info(t("providerForm.fetchModelsEmpty"));
        } else {
          toast.success(
            t("providerForm.fetchModelsSuccess", { count: models.length }),
          );
        }
      })
      .catch((err) => {
        console.warn("[ModelFetch] Failed:", err);
        setModelPickerOpen(false);
        showFetchModelsError(err, t);
      })
      .finally(() => setIsFetchingModels(false));
  }, [codexBaseUrl, codexApiKey, isFullUrl, t]);

  const updateMapping = useCallback(
    (index: number, patch: Partial<CodexMenuMapping>) => {
      onModelMappingsChange?.(
        modelMappings.map((mapping, mappingIndex) =>
          mappingIndex === index ? { ...mapping, ...patch } : mapping,
        ),
      );
    },
    [modelMappings, onModelMappingsChange],
  );

  const moveMapping = useCallback(
    (index: number, offset: -1 | 1) => {
      const target = index + offset;
      if (target < 0 || target >= modelMappings.length) return;
      const next = [...modelMappings];
      [next[index], next[target]] = [next[target], next[index]];
      onModelMappingsChange?.(next);
    },
    [modelMappings, onModelMappingsChange],
  );

  const commitMappingBlur = useCallback(
    (index: number) => {
      const mapping = modelMappings[index];
      if (!mapping) return;
      const isEmpty = !mapping.displayName.trim() && !mapping.model.trim();
      if (!isEmpty) return;
      // 失焦时若该映射两个输入框都为空，自动删除，避免写入空映射导致 Codex 故障
      onModelMappingsChange?.(
        modelMappings.filter((_, mappingIndex) => mappingIndex !== index),
      );
    },
    [modelMappings, onModelMappingsChange],
  );

  const moveUpLabel = t("codexConfig.mappingMoveUp", {
    defaultValue: "上移",
  });
  const moveDownLabel = t("codexConfig.mappingMoveDown", {
    defaultValue: "下移",
  });
  const deleteLabel = t("common.delete", { defaultValue: "删除" });

  return (
    <div className="grid grid-cols-1 gap-6 min-[1000px]:grid-cols-2 min-[1000px]:items-start">
      <div className="min-w-0 space-y-4">
        {/* Codex Base URL 输入框(076:排在 API Key 之前) */}
        {shouldShowSpeedTest && (
          <EndpointField
            id="codexBaseUrl"
            label={t("codexConfig.apiUrlLabel")}
            value={codexBaseUrl}
            onChange={onBaseUrlChange}
            placeholder={t("providerForm.codexApiEndpointPlaceholder")}
            inlineHint={false}
            hintInTooltip
            hint={t("providerForm.codexApiHint")}
            fullUrlHint={t("providerForm.fullUrlHint", {
              defaultValue:
                "💡 请填写完整请求 URL，并且必须开启代理后使用；代理将直接使用此 URL，不拼接路径",
            })}
            showFullUrlToggle
            isFullUrl={isFullUrl}
            onFullUrlChange={onFullUrlChange}
            onManageClick={() => onEndpointModalToggle(true)}
          />
        )}

        {/* Codex API Key 输入框 */}
        <ApiKeySection
          id="codexApiKey"
          label="API Key"
          value={codexApiKey}
          onChange={onApiKeyChange}
          category={category}
          shouldShowLink={shouldShowApiKeyLink}
          websiteUrl={websiteUrl}
          isPartner={isPartner}
          partnerPromotionKey={partnerPromotionKey}
          placeholder={{
            official: t("providerForm.codexOfficialNoApiKey", {
              defaultValue: "官方供应商无需 API Key",
            }),
            thirdParty: t("providerForm.codexApiKeyAutoFill", {
              defaultValue: "输入 API Key,将自动填充到配置",
            }),
          }}
        />
      </div>
      <div className="min-w-0 space-y-4">
        {category !== "official" && onModelMappingsChange && (
          <div className="space-y-3">
            <div className="flex items-center justify-between gap-3">
              <div className="space-y-1">
                <h3 className="text-sm font-medium text-foreground">
                  {t("codexConfig.menuMappingsTitle", {
                    defaultValue: "Codex 模型菜单映射",
                  })}
                </h3>
                <p className="text-xs text-muted-foreground">
                  {t("codexConfig.menuMappingsHint", {
                    defaultValue:
                      "左侧名称显示在 /model 菜单中，右侧模型用于实际请求。保存后需重启 Codex 才会刷新；不会改写 codex -m <显示名>。",
                  })}
                </p>
              </div>
              <Button
                type="button"
                variant="outline"
                size="sm"
                className="h-8 gap-1"
                onClick={() =>
                  onModelMappingsChange([
                    ...modelMappings,
                    { displayName: "", model: "" },
                  ])
                }
              >
                <Plus className="h-3.5 w-3.5" />
                {t("codexConfig.addMenuMapping", {
                  defaultValue: "添加映射",
                })}
              </Button>
            </div>

            {modelMappings.length > 0 && (
              <div className="space-y-2">
                {modelMappings.map((mapping, index) => {
                  const rowName =
                    mapping.displayName.trim() || String(index + 1);
                  return (
                    <div
                      key={index}
                      className="grid grid-cols-1 gap-2 sm:grid-cols-[1fr_1fr_auto]"
                    >
                      <Input
                        value={mapping.displayName}
                        onChange={(event) =>
                          updateMapping(index, {
                            displayName: event.target.value,
                          })
                        }
                        onBlur={() => commitMappingBlur(index)}
                        aria-label={t("codexConfig.mappingDisplayName", {
                          defaultValue: "显示模型",
                        })}
                        placeholder={t("codexConfig.mappingDisplayName", {
                          defaultValue: "显示模型",
                        })}
                      />
                      <Input
                        value={mapping.model}
                        onChange={(event) =>
                          updateMapping(index, { model: event.target.value })
                        }
                        onBlur={() => commitMappingBlur(index)}
                        aria-label={t("codexConfig.mappingActualModel", {
                          defaultValue: "实际模型",
                        })}
                        placeholder={t("codexConfig.mappingActualModel", {
                          defaultValue: "实际模型",
                        })}
                      />
                      <div className="flex items-center justify-end gap-1">
                        <Button
                          type="button"
                          variant="ghost"
                          size="icon"
                          disabled={index === 0}
                          aria-label={`${moveUpLabel} ${rowName}`}
                          onClick={() => moveMapping(index, -1)}
                        >
                          <ArrowUp className="h-4 w-4" />
                        </Button>
                        <Button
                          type="button"
                          variant="ghost"
                          size="icon"
                          disabled={index === modelMappings.length - 1}
                          aria-label={`${moveDownLabel} ${rowName}`}
                          onClick={() => moveMapping(index, 1)}
                        >
                          <ArrowDown className="h-4 w-4" />
                        </Button>
                        <Button
                          type="button"
                          variant="ghost"
                          size="icon"
                          aria-label={`${deleteLabel} ${rowName}`}
                          onClick={() =>
                            onModelMappingsChange(
                              modelMappings.filter(
                                (_, mappingIndex) => mappingIndex !== index,
                              ),
                            )
                          }
                        >
                          <Trash2 className="h-4 w-4" />
                        </Button>
                      </div>
                    </div>
                  );
                })}
              </div>
            )}
          </div>
        )}

        {/* Codex Model Name 输入框 */}
        {shouldShowModelField && onModelNameChange && (
          <div className="space-y-2">
            <div className="flex items-center justify-between">
              <label
                htmlFor="codexModelName"
                className="block text-sm font-medium text-foreground"
              >
                {t("codexConfig.modelName", { defaultValue: "默认兜底模型" })}
              </label>
              <Button
                type="button"
                variant="outline"
                size="sm"
                onClick={handleFetchModels}
                disabled={isFetchingModels}
                className="h-7 gap-1"
              >
                {isFetchingModels ? (
                  <Loader2 className="h-3.5 w-3.5 animate-spin" />
                ) : (
                  <Download className="h-3.5 w-3.5" />
                )}
                {t("providerForm.fetchModels")}
              </Button>
            </div>
            <Input
              id="codexModelName"
              type="text"
              value={modelName}
              onChange={(event) => onModelNameChange?.(event.target.value)}
              autoComplete="off"
            />
            <ModelSelectDialog
              open={modelPickerOpen}
              mode="single"
              models={fetchedModels.map((m) => m.id)}
              loading={isFetchingModels}
              onOpenChange={setModelPickerOpen}
              onSelect={(ids) => {
                if (ids[0] !== undefined) onModelNameChange?.(ids[0]);
              }}
            />
            <div className="flex flex-wrap items-center gap-2 text-sm text-muted-foreground">
              <span>
                {t("codexConfig.globalDefaultModelHint", {
                  defaultValue: "留空则使用全局默认模型:",
                })}
              </span>
              <div className="relative" ref={globalModelMenuRef}>
                <Input
                  aria-label={t("codexConfig.globalDefaultModel", {
                    defaultValue: "全局默认模型",
                  })}
                  value={globalModelDraft}
                  disabled={isSavingGlobalModel}
                  onChange={(event) => {
                    const value = event.target.value;
                    setGlobalModelDraft(value);
                    if (globalModelCandidates.includes(value)) {
                      void commitGlobalModel(value);
                    }
                  }}
                  onBlur={() => void commitGlobalModel(globalModelDraft)}
                  onKeyDown={(event) => {
                    if (event.key === "Enter") {
                      event.preventDefault();
                      setIsModelListOpen(false);
                      void commitGlobalModel(globalModelDraft);
                    } else if (event.key === "Escape") {
                      event.preventDefault();
                      setIsModelListOpen(false);
                      setGlobalModelDraft(globalDefaultModel);
                    }
                  }}
                  className="h-8 w-44 pr-8 text-sm"
                  autoComplete="off"
                />
                {isSavingGlobalModel ? (
                  <Loader2
                    className="absolute right-2 top-2 h-4 w-4 animate-spin"
                    aria-hidden
                  />
                ) : (
                  <button
                    type="button"
                    aria-label={t("codexConfig.globalDefaultModelOptions", {
                      defaultValue: "显示候选模型",
                    })}
                    aria-expanded={isModelListOpen}
                    className="absolute right-1 top-1 flex h-6 w-6 items-center justify-center rounded-md text-muted-foreground hover:bg-accent hover:text-accent-foreground"
                    onMouseDown={(event) => event.preventDefault()}
                    onClick={() => setIsModelListOpen((open) => !open)}
                  >
                    <ChevronDown className="h-3.5 w-3.5" aria-hidden />
                  </button>
                )}
                {isModelListOpen && (
                  <ul
                    role="listbox"
                    className="absolute left-0 top-full z-50 mt-1 w-44 overflow-hidden rounded-md border bg-popover p-1 text-popover-foreground shadow-md"
                  >
                    {globalModelCandidates.map((candidate) => (
                      <li
                        key={candidate}
                        role="option"
                        aria-selected={candidate === globalModelDraft}
                        className="cursor-pointer rounded-sm px-2 py-1.5 text-sm hover:bg-accent hover:text-accent-foreground"
                        onMouseDown={(event) => event.preventDefault()}
                        onClick={() => {
                          setGlobalModelDraft(candidate);
                          setIsModelListOpen(false);
                          void commitGlobalModel(candidate);
                        }}
                      >
                        {candidate}
                      </li>
                    ))}
                  </ul>
                )}
              </div>
            </div>
          </div>
        )}
      </div>

      {/* 端点测速弹窗 - Codex */}
      {shouldShowSpeedTest && isEndpointModalOpen && (
        <EndpointSpeedTest
          appId="codex"
          providerId={providerId}
          value={codexBaseUrl}
          onChange={onBaseUrlChange}
          initialEndpoints={speedTestEndpoints}
          visible={isEndpointModalOpen}
          onClose={() => onEndpointModalToggle(false)}
          autoSelect={autoSelect}
          onAutoSelectChange={onAutoSelectChange}
          onCustomEndpointsChange={onCustomEndpointsChange}
        />
      )}
    </div>
  );
}
