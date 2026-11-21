import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Loader2, X } from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { cn } from "@/lib/utils";

export interface ModelSelectDialogProps {
  open: boolean;
  mode: "single" | "multi";
  /** 可选模型 ID 清单(已按需自外部获取,本组件仅负责过滤/排序/选择) */
  models: string[];
  /** single: 选中即回调 [id] 并关闭;multi: 确定时回调按勾选顺序排列的 id 清单 */
  onSelect: (ids: string[]) => void;
  onOpenChange: (open: boolean) => void;
  /** multi 专属:已在模型列表中的 id(勾选禁用并徽标提示) */
  existingIds?: string[];
  /** 供外部重试时使用;内置标识 loading 时列表显示占位 */
  loading?: boolean;
  /** 请求失败时的错误文本;非空即显示 */
  error?: string | null;
}

/**
 * 统一「选择模型」弹窗(098)。
 * - 搜索:大小写不敏感的子串匹配,右侧 X 清除
 * - 排序:字母序且大小写敏感(`GLM-5.2` 与 `glm-5.2` 为不同项,codepoint 升序)
 * - 单选:点击行即回填并关闭,底部无按钮
 * - 多选:勾选显示序号(1、2 … 按勾选顺序),底部保留 取消 / 确定
 */
export function ModelSelectDialog({
  open,
  mode,
  models,
  onSelect,
  onOpenChange,
  existingIds,
  loading,
  error,
}: ModelSelectDialogProps) {
  const { t } = useTranslation();
  const [query, setQuery] = useState("");
  const [picked, setPicked] = useState<string[]>([]);

  const sorted = useMemo(() => [...models].sort(), [models]);

  const visible = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return sorted;
    return sorted.filter((id) => id.toLowerCase().includes(q));
  }, [sorted, query]);

  const close = () => {
    setQuery("");
    setPicked([]);
    onOpenChange(false);
  };

  const toggle = (id: string) => {
    if (mode === "single") {
      onSelect([id]);
      close();
      return;
    }
    setPicked((prev) =>
      prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id],
    );
  };

  const confirm = () => {
    onSelect([...picked]);
    close();
  };

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (!next) {
          close();
        } else {
          onOpenChange(true);
        }
      }}
    >
      <DialogContent zIndex="top" className="max-w-md" aria-label="dialog">
        <DialogHeader>
          <div className="flex items-center justify-between gap-2">
            <DialogTitle>{t("common.selectModelTitle")}</DialogTitle>
            <button
              type="button"
              aria-label={t("common.close")}
              onClick={close}
              className="rounded-md p-1 text-muted-foreground hover:bg-accent hover:text-foreground cursor-pointer"
            >
              <X className="h-4 w-4" />
            </button>
          </div>
        </DialogHeader>

        <div className="relative px-4" data-search-region="">
          <Input
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={t("common.searchModels")}
            autoFocus
            className="w-full pr-8"
          />
          {query !== "" && (
            <button
              type="button"
              aria-label={t("common.clear")}
              onClick={() => setQuery("")}
              className="absolute right-6 top-1/2 -translate-y-1/2 rounded p-1 text-muted-foreground hover:bg-accent cursor-pointer"
            >
              <X className="h-4 w-4" />
            </button>
          )}
        </div>

        <div className="max-h-80 overflow-y-auto px-4 pb-2" data-list-region="">
          {loading && (
            <p className="flex items-center gap-2 px-2 py-3 text-xs text-muted-foreground">
              <Loader2 className="h-3.5 w-3.5 animate-spin" />
              {t("providerForm.fetchModels")}
            </p>
          )}
          {error && (
            <p className="px-2 py-3 text-xs text-destructive">
              {t("pi.model.fetchFailed")}: {error}
            </p>
          )}
          {!loading && !error && visible.length === 0 && (
            <p className="px-2 py-3 text-xs text-muted-foreground">
              {query.trim()
                ? t("common.selectModelNoMatch")
                : t("pi.model.fetchEmpty")}
            </p>
          )}
          {visible.map((id) => {
            const existing = existingIds?.includes(id) ?? false;
            const checkedAt = picked.indexOf(id);
            const checked = checkedAt >= 0;
            return (
              <button
                key={id}
                type="button"
                data-model-row=""
                data-existing={existing ? "true" : undefined}
                disabled={mode === "multi" && existing}
                onClick={() => toggle(id)}
                className={cn(
                  "flex w-full items-center gap-2 rounded-sm px-2 py-1.5 text-left text-sm cursor-pointer",
                  "hover:bg-accent focus:bg-accent outline-none",
                  mode === "multi" && existing && "opacity-50",
                )}
              >
                {mode === "multi" && (
                  <span
                    aria-hidden
                    data-check-order={checked ? checkedAt + 1 : undefined}
                    className={cn(
                      "flex h-4 w-4 shrink-0 items-center justify-center rounded-[4px] border text-[11px] leading-none",
                      checked
                        ? "border-primary bg-primary text-primary-foreground"
                        : "border-input bg-background",
                    )}
                  >
                    {checked ? checkedAt + 1 : ""}
                  </span>
                )}
                <span className="truncate">{id}</span>
                {mode === "multi" && existing && (
                  <span className="ml-auto shrink-0 text-xs text-muted-foreground">
                    {t("pi.model.alreadyExists")}
                  </span>
                )}
              </button>
            );
          })}
        </div>

        {mode === "multi" && (
          <DialogFooter>
            <Button variant="outline" onClick={close}>
              {t("common.cancel")}
            </Button>
            <Button onClick={confirm} disabled={picked.length === 0}>
              {t("common.confirm")}
              {picked.length > 0 ? ` (${picked.length})` : ""}
            </Button>
          </DialogFooter>
        )}
      </DialogContent>
    </Dialog>
  );
}
