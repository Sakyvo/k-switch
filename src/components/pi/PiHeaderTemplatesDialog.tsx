import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import * as piApiModule from "@/lib/api/pi";
import type { PiHeaderTemplateEntry } from "@/lib/api/pi";

const templatesApi = (
  piApiModule as {
    piHeaderTemplatesApi?: typeof import("@/lib/api/pi").piHeaderTemplatesApi;
  }
).piHeaderTemplatesApi;
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";
import { ConfirmDialog } from "@/components/ConfirmDialog";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Copy, Layers, Pencil, Trash2 } from "lucide-react";
import {
  headerMap,
  headersToRows,
  newHeaderRow,
  nonEmptyRows,
  sameHeaders,
  type PiHeaderRow,
} from "@/utils/piHeaders";
import { PI_HEADER_PRESETS } from "@/utils/piHeaders";

/** 已知错误码种类（未知一律退回通用提示，不回显后端原文） */
const TEMPLATE_ISSUE_KINDS = new Set([
  "nameEmpty",
  "nameDuplicate",
  "headerNameInvalid",
  "headerValueInvalid",
  "headerDuplicate",
  "headerForbidden",
]);

/** 后端错误码 → i18n 键；只带行号，不含值 */
export function templateIssueMessage(
  code: string,
  t: (key: string, options?: Record<string, unknown>) => string,
): string {
  // 后端/测试桥可能带 "Error: " 等前缀，只取末尾的 错误码[:行号]
  const match = /([A-Za-z]+)(?::(\d+))?\s*$/.exec(code.trim());
  const kind = match?.[1] ?? "";
  const row = Number(match?.[2] ?? 0);
  if (!TEMPLATE_ISSUE_KINDS.has(kind)) {
    return t("pi.headerTemplates.errors.generic");
  }
  return t(`pi.headerTemplates.errors.${kind}`, { row });
}

interface Props {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** 当前供应商草稿请求头，用于「从当前另存」 */
  currentHeaders: Record<string, string>;
  onTemplatesChanged: (templates: PiHeaderTemplateEntry[]) => void;
  initialTemplates?: PiHeaderTemplateEntry[];
}

type Draft = {
  originalName: string | null;
  name: string;
  rows: PiHeaderRow[];
};

const emptyDraft = (): Draft => ({
  originalName: null,
  name: "",
  rows: [newHeaderRow()],
});

export function PiHeaderTemplatesDialog({
  open,
  onOpenChange,
  currentHeaders,
  onTemplatesChanged,
  initialTemplates,
}: Props) {
  const { t } = useTranslation();
  const [templates, setTemplates] = useState<PiHeaderTemplateEntry[]>(
    initialTemplates ?? [],
  );
  const [broken, setBroken] = useState<string | null>(null);
  const [draft, setDraft] = useState<Draft | null>(null);
  const [paste, setPaste] = useState("");
  const [pasteError, setPasteError] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [pendingDelete, setPendingDelete] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const errorRef = useRef<HTMLParagraphElement | null>(null);

  // 183：错误位于滚动区顶部，内容较长时需滚到可见处，否则看似无反馈
  useEffect(() => {
    if (error) errorRef.current?.scrollIntoView({ block: "nearest" });
  }, [error]);

  const publish = (
    list: PiHeaderTemplateEntry[],
    brokenReason?: string | null,
  ) => {
    setTemplates(list);
    setBroken(brokenReason ?? null);
    onTemplatesChanged(list);
  };

  useEffect(() => {
    if (!open) return;
    let active = true;
    void Promise.resolve(templatesApi?.list())
      .then((snapshot) => {
        if (!active || !snapshot) return;
        publish(snapshot.templates, snapshot.broken ?? null);
      })
      .catch((cause) => {
        if (!active) return;
        setBroken(String(cause));
      });
    return () => {
      active = false;
    };
    // publish 只依赖 setter 与 props 回调
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open]);

  const startNew = () => {
    setError(null);
    setPaste("");
    setPasteError(null);
    setDraft(emptyDraft());
  };

  const startEdit = (entry: PiHeaderTemplateEntry) => {
    setError(null);
    setPaste("");
    setPasteError(null);
    setDraft({
      originalName: entry.name,
      name: entry.name,
      rows: headersToRows(entry.headers),
    });
  };

  const startCopy = (entry: PiHeaderTemplateEntry) => {
    const taken = [
      ...PI_HEADER_PRESETS.map((preset) => preset.name),
      ...templates.map((item) => item.name),
    ];
    let candidate = `${entry.name} (copy)`;
    let index = 2;
    while (
      taken.some((name) => name.toLowerCase() === candidate.toLowerCase())
    ) {
      candidate = `${entry.name} (copy ${index})`;
      index += 1;
    }
    setError(null);
    setPaste("");
    setPasteError(null);
    setDraft({
      originalName: null,
      name: candidate,
      rows: headersToRows(entry.headers),
    });
  };

  const saveDraft = async () => {
    if (!draft) return;
    setBusy(true);
    setError(null);
    try {
      const snapshot = await templatesApi!.upsert(
        draft.name.trim(),
        draft.originalName,
        headerMap(nonEmptyRows(draft.rows)),
      );
      publish(snapshot.templates, snapshot.broken ?? null);
      setDraft(null);
      setPaste("");
    } catch (cause) {
      setError(templateIssueMessage(String(cause), t));
    } finally {
      setBusy(false);
    }
  };

  const applyPaste = async () => {
    setPasteError(null);
    try {
      const rows = await templatesApi!.parsePaste(paste);
      setDraft((current) =>
        current
          ? {
              ...current,
              rows: [
                ...current.rows.filter((row) => row.name || row.value),
                ...headersToRows(Object.fromEntries(rows)),
              ],
            }
          : current,
      );
      setPaste("");
    } catch (cause) {
      setPasteError(templateIssueMessage(String(cause), t));
    }
  };

  const confirmDelete = async () => {
    if (!pendingDelete) return;
    setBusy(true);
    try {
      const snapshot = await templatesApi!.remove(pendingDelete);
      publish(snapshot.templates, snapshot.broken ?? null);
    } catch (cause) {
      setError(templateIssueMessage(String(cause), t));
    } finally {
      setPendingDelete(null);
      setBusy(false);
    }
  };

  const saveCurrentAsTemplate = () => {
    setDraft({
      originalName: null,
      name: "",
      rows: headersToRows(currentHeaders),
    });
  };

  return (
    <>
      <Dialog open={open} onOpenChange={onOpenChange}>
        {/* 与 082 同因：本弹窗由 FullScreenPanel(z-60) 内的表单打开，
            层级必须高于面板，否则Radix 抢走滚动/焦点锁却不可见 → 面板假死 */}
        <DialogContent className="max-w-2xl" zIndex="top">
          <DialogHeader>
            <DialogTitle>{t("pi.headerTemplates.manageTitle")}</DialogTitle>
            <DialogDescription>
              {t("pi.headerTemplates.manageHint")}
            </DialogDescription>
          </DialogHeader>

          <div
            data-pi-template-body
            className="flex-1 min-h-0 space-y-3 overflow-y-auto px-6 py-4"
          >
            {broken && (
              <p role="alert" className="text-xs text-destructive">
                {t("pi.headerTemplates.broken", { reason: broken })}
              </p>
            )}

            {error && (
              <p
                ref={errorRef}
                role="alert"
                className="text-xs text-destructive"
              >
                {error}
              </p>
            )}

            {!draft && (
              <>
                {templates.length === 0 ? (
                  <div className="flex flex-col items-center gap-2 py-10 text-center">
                    <Layers className="h-8 w-8 text-muted-foreground" />
                    <p className="text-center text-sm text-muted-foreground">
                      {t("pi.headerTemplates.empty")}
                    </p>
                  </div>
                ) : (
                  <ul className="space-y-2">
                    {templates.map((entry) => (
                      <li
                        key={entry.name}
                        className="flex items-center gap-2 rounded-md border px-3 py-2"
                      >
                        <span className="mr-auto truncate text-sm">
                          {entry.name}
                        </span>
                        <span className="text-xs text-muted-foreground">
                          {t("pi.headerTemplates.itemCount", {
                            count: Object.keys(entry.headers).length,
                          })}
                        </span>
                        <Button
                          variant="ghost"
                          size="icon"
                          aria-label={t("common.edit")}
                          title={t("common.edit")}
                          onClick={() => startEdit(entry)}
                        >
                          <Pencil className="h-4 w-4" />
                        </Button>
                        <Button
                          variant="ghost"
                          size="icon"
                          aria-label={t("pi.headerTemplates.copy")}
                          title={t("pi.headerTemplates.copy")}
                          onClick={() => startCopy(entry)}
                        >
                          <Copy className="h-4 w-4" />
                        </Button>
                        <Button
                          variant="ghost"
                          size="icon"
                          aria-label={t("common.delete")}
                          title={t("common.delete")}
                          className="hover:bg-red-100 hover:text-red-500 dark:hover:bg-red-500/10 dark:hover:text-red-400"
                          onClick={() => setPendingDelete(entry.name)}
                        >
                          <Trash2 className="h-4 w-4" />
                        </Button>
                      </li>
                    ))}
                  </ul>
                )}
              </>
            )}

            {draft && (
              <div className="space-y-3">
                <div className="space-y-1">
                  <Label htmlFor="pi-header-template-name">
                    {t("pi.headerTemplates.nameLabel")}
                  </Label>
                  <Input
                    id="pi-header-template-name"
                    value={draft.name}
                    onChange={(event) =>
                      setDraft({ ...draft, name: event.target.value })
                    }
                  />
                </div>

                <div className="flex gap-2">
                  <span className="w-1/3 text-xs text-muted-foreground">
                    {t("pi.headerTemplates.name")}
                  </span>
                  <span className="flex-1 text-xs text-muted-foreground">
                    {t("pi.headerTemplates.value")}
                  </span>
                  <span className="h-8 w-8" aria-hidden />
                </div>

                <div className="space-y-2">
                  {draft.rows.map((row, index) => (
                    <div key={row.id} className="flex items-center gap-2">
                      <Input
                        aria-label={`${t("pi.headerTemplates.name")} ${index + 1}`}
                        value={row.name}
                        className="w-1/3"
                        onChange={(event) =>
                          setDraft({
                            ...draft,
                            rows: draft.rows.map((item) =>
                              item.id === row.id
                                ? { ...item, name: event.target.value }
                                : item,
                            ),
                          })
                        }
                      />
                      <Input
                        aria-label={`${t("pi.headerTemplates.value")} ${index + 1}`}
                        value={row.value}
                        className="flex-1"
                        onChange={(event) =>
                          setDraft({
                            ...draft,
                            rows: draft.rows.map((item) =>
                              item.id === row.id
                                ? { ...item, value: event.target.value }
                                : item,
                            ),
                          })
                        }
                      />
                      <Button
                        variant="ghost"
                        size="icon"
                        className="h-8 w-8 hover:bg-red-100 hover:text-red-500 dark:hover:bg-red-500/10 dark:hover:text-red-400"
                        aria-label={`${t("common.delete")} ${index + 1}`}
                        title={t("common.delete")}
                        onClick={() =>
                          setDraft({
                            ...draft,
                            rows: draft.rows.filter(
                              (item) => item.id !== row.id,
                            ),
                          })
                        }
                      >
                        <Trash2 className="h-4 w-4" />
                      </Button>
                    </div>
                  ))}
                </div>

                <Button
                  variant="outline"
                  size="sm"
                  onClick={() =>
                    setDraft({
                      ...draft,
                      rows: [...draft.rows, newHeaderRow()],
                    })
                  }
                >
                  {t("common.add")}
                </Button>

                <div className="space-y-1">
                  <Label htmlFor="pi-header-template-paste">
                    {t("pi.headerTemplates.paste")}
                  </Label>
                  <Textarea
                    id="pi-header-template-paste"
                    value={paste}
                    placeholder={t("pi.headerTemplates.pastePlaceholder")}
                    onChange={(event) => setPaste(event.target.value)}
                  />
                  <div className="flex justify-end">
                    <Button
                      variant="outline"
                      size="sm"
                      disabled={paste.trim().length === 0}
                      onClick={applyPaste}
                    >
                      {t("pi.headerTemplates.pasteApply")}
                    </Button>
                  </div>
                  {pasteError && (
                    <p role="alert" className="text-xs text-destructive">
                      {pasteError}
                    </p>
                  )}
                </div>
              </div>
            )}
          </div>

          <DialogFooter className="sm:justify-between">
            {!draft ? (
              <>
                <div className="flex flex-wrap gap-2">
                  <Button
                    size="sm"
                    onClick={startNew}
                    disabled={Boolean(broken)}
                  >
                    {t("pi.headerTemplates.new")}
                  </Button>
                  <Button
                    variant="outline"
                    size="sm"
                    onClick={saveCurrentAsTemplate}
                    disabled={
                      Boolean(broken) ||
                      Object.keys(currentHeaders).length === 0
                    }
                  >
                    {t("pi.headerTemplates.saveAsCurrent")}
                  </Button>
                </div>
                <Button variant="outline" onClick={() => onOpenChange(false)}>
                  {t("common.close")}
                </Button>
              </>
            ) : (
              <>
                <span />
                <div className="flex gap-2">
                  <Button
                    variant="outline"
                    onClick={() => {
                      setDraft(null);
                      setError(null);
                    }}
                  >
                    {t("common.cancel")}
                  </Button>
                  <Button onClick={saveDraft} disabled={busy}>
                    {t("common.save")}
                  </Button>
                </div>
              </>
            )}
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <ConfirmDialog
        isOpen={pendingDelete !== null}
        zIndex="top"
        title={t("pi.headerTemplates.deleteTitle")}
        message={t("pi.headerTemplates.deleteMessage", {
          name: pendingDelete ?? "",
        })}
        onCancel={() => setPendingDelete(null)}
        onConfirm={confirmDelete}
      />
    </>
  );
}

/** 供 PiHeadersEditor 复用的模板应用判定 */
export function isSameHeaders(
  rows: PiHeaderRow[],
  headers: Record<string, string>,
): boolean {
  return sameHeaders(rows, headers);
}
