import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { FileText, Loader2, Save } from "lucide-react";
import { toast } from "sonner";
import MarkdownEditor from "@/components/MarkdownEditor";
import { Button } from "@/components/ui/button";
import { promptsApi } from "@/lib/api";

/** pi 全局提示词的三个文件(与后端 pi_prompts::PI_PROMPT_FILES 一致) */
const PI_PROMPT_FILES = ["AGENTS.md", "SYSTEM.md", "APPEND_SYSTEM.md"] as const;
type PiPromptFileName = (typeof PI_PROMPT_FILES)[number];

interface PromptSnapshot {
  path: string;
  content: string;
  exists: boolean;
}

/**
 * pi 全局提示词面板:三个独立文件,磁盘真相(ADR 0004)。
 * 不存在时显示「无」并提示创建;不做多档案、不臆造内容。
 */
export function PiPromptPanel() {
  const { t } = useTranslation();
  const [active, setActive] = useState<PiPromptFileName>("AGENTS.md");
  const [snapshot, setSnapshot] = useState<PromptSnapshot | null>(null);
  const [diskContent, setDiskContent] = useState("");
  const [content, setContent] = useState("");
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const operationRef = useRef(0);

  const apply = useCallback((incoming: PromptSnapshot) => {
    setSnapshot(incoming);
    setDiskContent(incoming.content);
    setContent(incoming.content);
  }, []);

  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    let watchId: number | undefined;

    const setup = async () => {
      setLoading(true);
      try {
        const stop = await promptsApi.onPiPromptChanged(async (event) => {
          if (disposed || event.name !== active) return;
          const readId = ++operationRef.current;
          try {
            const next = await promptsApi.readPiPrompt(active);
            if (!disposed && readId === operationRef.current) apply(next);
          } catch {
            if (!disposed) toast.error(t("prompts.diskReadFailed"));
          }
        });
        if (disposed) {
          stop();
          return;
        }
        unlisten = stop;

        const registration = await promptsApi.watchPiPrompt(active);
        if (disposed) {
          void promptsApi.unwatchPiPrompt(registration.watchId).catch(() => {});
          return;
        }
        watchId = registration.watchId;
        apply(registration.snapshot);
      } catch {
        if (!disposed) toast.error(t("prompts.diskReadFailed"));
      } finally {
        if (!disposed) setLoading(false);
      }
    };

    void setup();
    return () => {
      disposed = true;
      unlisten?.();
      if (watchId !== undefined) {
        void promptsApi.unwatchPiPrompt(watchId).catch(() => {});
      }
    };
  }, [active, apply, t]);

  const dirty = content !== diskContent;

  const handleSave = async () => {
    const saveId = ++operationRef.current;
    setSaving(true);
    try {
      const saved = await promptsApi.savePiPrompt(active, content);
      if (saveId === operationRef.current) apply(saved);
      toast.success(t("prompts.saveSuccess"), { closeButton: true });
    } catch {
      toast.error(t("prompts.saveFailed"));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-4 px-6 pb-6">
      {/* 文件切换 */}
      <div className="flex flex-wrap gap-2">
        {PI_PROMPT_FILES.map((name) => (
          <Button
            key={name}
            variant={name === active ? "default" : "outline"}
            size="sm"
            onClick={() => setActive(name)}
          >
            {name}
          </Button>
        ))}
      </div>

      <div className="flex items-start gap-3 rounded-xl border border-border bg-card/50 p-4">
        <FileText className="mt-0.5 h-5 w-5 text-primary" />
        <div className="min-w-0 space-y-1">
          {/* 114：来源标题堆头已移除，直接显示路径；缺失时才提示 */}
          {!snapshot?.exists && (
            <p className="text-sm font-medium">{t("pi.prompt.missing")}</p>
          )}
          <p className="break-all font-mono text-xs text-muted-foreground">
            {snapshot?.path ?? ""}
          </p>
          {snapshot && !snapshot.exists ? (
            <p className="text-xs text-muted-foreground">
              {t("pi.prompt.createHint", { name: active })}
            </p>
          ) : null}
        </div>
      </div>

      {loading ? (
        <div className="flex-1 py-12 text-center text-muted-foreground">
          {t("prompts.loading")}
        </div>
      ) : (
        <>
          <MarkdownEditor
            value={content}
            onChange={setContent}
            placeholder={t("prompts.diskEditorPlaceholder")}
            className="min-h-0 flex-1"
            minHeight="420px"
          />
          <div className="flex items-center justify-between gap-3">
            <span className="text-xs text-muted-foreground" aria-live="polite">
              {dirty ? t("prompts.unsaved") : t("prompts.saved")}
            </span>
            <Button onClick={handleSave} disabled={!dirty || saving}>
              {saving ? (
                <Loader2 className="mr-2 h-4 w-4 animate-spin" />
              ) : (
                <Save className="mr-2 h-4 w-4" />
              )}
              {t("prompts.save")}
            </Button>
          </div>
        </>
      )}
    </div>
  );
}

export default PiPromptPanel;
