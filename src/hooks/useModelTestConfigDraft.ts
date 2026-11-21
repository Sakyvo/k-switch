import { useCallback, useEffect, useMemo, useState } from "react";
import {
  getStreamCheckConfig,
  saveStreamCheckConfig,
  type StreamCheckConfig,
} from "@/lib/api/model-test";

/** 以字符串保存，支持数字输入框被完全清空 */
export interface ModelTestConfigDraft {
  timeoutSecs: string;
  maxRetries: string;
  degradedThresholdMs: string;
  claudeModel: string;
  codexModel: string;
  geminiModel: string;
  testPrompt: string;
}

const DEFAULT_DRAFT: ModelTestConfigDraft = {
  timeoutSecs: "45",
  maxRetries: "2",
  degradedThresholdMs: "6000",
  claudeModel: "claude-opus-5.5",
  codexModel: "gpt-6-astra@low",
  geminiModel: "gemini-3.8-flash-preview",
  testPrompt: "Who are you?",
};

const toDraft = (data: StreamCheckConfig): ModelTestConfigDraft => ({
  timeoutSecs: String(data.timeoutSecs),
  maxRetries: String(data.maxRetries),
  degradedThresholdMs: String(data.degradedThresholdMs),
  claudeModel: data.claudeModel,
  codexModel: data.codexModel,
  geminiModel: data.geminiModel,
  testPrompt: data.testPrompt || "Who are you?",
});

const parseNum = (value: string, fallback: number) => {
  const parsed = parseInt(value, 10);
  return Number.isNaN(parsed) ? fallback : parsed;
};

const toConfig = (draft: ModelTestConfigDraft): StreamCheckConfig => ({
  timeoutSecs: parseNum(draft.timeoutSecs, 45),
  maxRetries: parseNum(draft.maxRetries, 2),
  degradedThresholdMs: parseNum(draft.degradedThresholdMs, 6000),
  claudeModel: draft.claudeModel,
  codexModel: draft.codexModel,
  geminiModel: draft.geminiModel,
  testPrompt: draft.testPrompt || "Who are you?",
});

export interface UseModelTestConfigDraftResult {
  draft: ModelTestConfigDraft;
  isLoading: boolean;
  error: string | null;
  isDirty: boolean;
  updateDraft: (updates: Partial<ModelTestConfigDraft>) => void;
  saveDraft: () => Promise<boolean>;
  discardDraft: () => void;
}

/**
 * 模型测试配置草稿
 *
 * 状态由设置页持有，因此切换页签或折叠区块不会丢失草稿；
 * 只有页面底部的保存按钮才会真正写入。
 */
export function useModelTestConfigDraft(
  enabled: boolean,
): UseModelTestConfigDraftResult {
  const [draft, setDraft] = useState<ModelTestConfigDraft>(DEFAULT_DRAFT);
  const [saved, setSaved] = useState<ModelTestConfigDraft>(DEFAULT_DRAFT);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!enabled) return;
    let cancelled = false;

    const load = async () => {
      try {
        setIsLoading(true);
        setError(null);
        const data = await getStreamCheckConfig();
        if (cancelled) return;
        const next = toDraft(data);
        setDraft(next);
        setSaved(next);
      } catch (e) {
        if (!cancelled) setError(String(e));
      } finally {
        if (!cancelled) setIsLoading(false);
      }
    };

    void load();
    return () => {
      cancelled = true;
    };
  }, [enabled]);

  const updateDraft = useCallback((updates: Partial<ModelTestConfigDraft>) => {
    setDraft((prev) => ({ ...prev, ...updates }));
  }, []);

  const isDirty = useMemo(
    () =>
      (Object.keys(draft) as (keyof ModelTestConfigDraft)[]).some(
        (key) => draft[key] !== saved[key],
      ),
    [draft, saved],
  );

  const saveDraft = useCallback(async () => {
    if (!isDirty) return true;
    try {
      await saveStreamCheckConfig(toConfig(draft));
      setSaved(draft);
      return true;
    } catch (e) {
      setError(String(e));
      return false;
    }
  }, [draft, isDirty]);

  const discardDraft = useCallback(() => {
    setDraft(saved);
  }, [saved]);

  return {
    draft,
    isLoading,
    error,
    isDirty,
    updateDraft,
    saveDraft,
    discardDraft,
  };
}
