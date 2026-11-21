import { useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  DndContext,
  closestCenter,
  type DragEndEvent,
  KeyboardSensor,
  PointerSensor,
  useSensor,
  useSensors,
} from "@dnd-kit/core";
import {
  SortableContext,
  arrayMove,
  sortableKeyboardCoordinates,
  useSortable,
  verticalListSortingStrategy,
} from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import {
  ChevronDown,
  Download,
  GripVertical,
  Loader2,
  Pencil,
  Plus,
  RefreshCw,
  TestTubeDiagonal,
  Trash2,
} from "lucide-react";
import { toast } from "sonner";
import type { CSSProperties } from "react";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { ModelSelectDialog } from "@/components/common/ModelSelectDialog";
import { ConfirmDialog } from "@/components/ConfirmDialog";
import JsonEditor from "@/components/JsonEditor";
import { piApi } from "@/lib/api/pi";
import { mergeHeaders, modelHeaders } from "@/utils/piHeaders";

type ModelRow = Record<string, unknown>;

/** 结构化编辑覆盖的字段;其余键走 JSON 兜底原样透传 */
const KNOWN_MODEL_KEYS = [
  "id",
  "name",
  "reasoning",
  "input",
  "contextWindow",
  "maxTokens",
  "thinkingLevelMap",
  "cost",
] as const;

/** pi 的七档思考档位(顺序即展示顺序) */
export const PI_THINKING_LEVELS = [
  "off",
  "minimal",
  "low",
  "medium",
  "high",
  "xhigh",
  "max",
] as const;

interface PiModelsEditorProps {
  models: ModelRow[];
  onChange: (models: ModelRow[]) => void;
  providerBaseUrl: string;
  providerApiKey: string;
  providerApi: string;
  /** 当前供应商草稿请求头（未保存也生效，仅用于测试/拉取） */
  providerHeaders?: Record<string, string>;
}

function modelId(m: ModelRow): string {
  return typeof m.id === "string" ? m.id : "";
}

/**
 * 146: 模型行的 UI 会话身份。
 * 可编辑的 `id` 是数据字段,不能充当 React key/dnd id(每次输入都会
 * 改变身份导致整行重挂、光标丢失)。`rowKey` 不持久化,按行对象分配,
 * patch 产生的新对象由调用方携带注册。
 */
let rowKeySeed = 0;
const nextRowKey = () => `pi-model-row-${++rowKeySeed}`;

type RowKeyRegistry = WeakMap<object, string>;

function getRowKey(registry: RowKeyRegistry, m: object): string {
  let key = registry.get(m);
  if (!key) {
    key = nextRowKey();
    registry.set(m, key);
  }
  return key;
}

/** 上下文窗口的人读格式(1048576 -> 1M,256000 -> 256k) */
function formatContext(n: number): string {
  if (!Number.isFinite(n) || n <= 0) return "";
  if (n >= 1_048_576) return `${Math.round(n / 1_048_576)}M`;
  if (n >= 1000) return `${Math.round(n / 1000)}k`;
  return String(n);
}

function splitKnown(model: ModelRow): {
  structured: ModelRow;
  rest: Record<string, unknown>;
} {
  const rest: Record<string, unknown> = {};
  for (const [k, v] of Object.entries(model)) {
    if (!(KNOWN_MODEL_KEYS as readonly string[]).includes(k)) rest[k] = v;
  }
  return { structured: model, rest };
}

function ThinkingLevelsEditor({
  value,
  onChange,
}: {
  value: Record<string, unknown>;
  onChange: (next: Record<string, unknown>) => void;
}) {
  const { t } = useTranslation();
  return (
    <div className="space-y-1.5">
      <Label>{t("pi.model.thinkingLevels")}</Label>
      <div className="rounded-md border divide-y">
        {PI_THINKING_LEVELS.map((level) => {
          const raw = value[level];
          const current = typeof raw === "string" ? raw : "";
          return (
            <div key={level} className="flex items-center gap-2 px-2 py-1.5">
              <span className="w-20 text-xs text-muted-foreground">
                {level}
              </span>
              <Input
                data-testid={`thinking-level-${level}`}
                className="h-7 text-xs"
                value={current}
                placeholder={t("pi.model.piDefault")}
                onChange={(e) => {
                  const next = { ...value };
                  const text = e.target.value;
                  if (text === "") delete next[level];
                  else next[level] = text;
                  onChange(next);
                }}
              />
            </div>
          );
        })}
      </div>
      <p className="text-[11px] text-muted-foreground">
        {t("pi.model.thinkingLevelsHint")}
      </p>
    </div>
  );
}

function SortableModelRow({
  model,
  rowKey,
  onPatch,
  onDelete,
  onTest,
  testing,
  literalNote,
}: {
  model: ModelRow;
  /** 146: 稳定行身份(React key / dnd id / 测试状态) */
  rowKey: string;
  onPatch: (patch: ModelRow) => void;
  onDelete: () => void;
  onTest: () => void;
  testing: boolean;
  literalNote: boolean;
}) {
  const { t } = useTranslation();
  const [expanded, setExpanded] = useState(false);
  const {
    attributes,
    listeners,
    setNodeRef,
    transform,
    transition,
    isDragging,
  } = useSortable({ id: rowKey });
  const style: CSSProperties = {
    transform: CSS.Transform.toString(transform),
    transition,
    opacity: isDragging ? 0.6 : undefined,
  };

  const input = Array.isArray(model.input) ? (model.input as string[]) : [];
  const hasImage = input.includes("image");
  const thinkingMap =
    model.thinkingLevelMap && typeof model.thinkingLevelMap === "object"
      ? (model.thinkingLevelMap as Record<string, unknown>)
      : {};
  const { rest } = splitKnown(model);
  const restJson = JSON.stringify(rest, null, 2);
  const [restDraft, setRestDraft] = useState(restJson);
  const [restError, setRestError] = useState<string | null>(null);
  const displayIndex = useMemo(
    () => (typeof model.contextWindow === "number" ? model.contextWindow : 0),
    [model.contextWindow],
  );

  return (
    <div ref={setNodeRef} style={style} className="rounded-lg border">
      <div className="flex items-center gap-2 px-2 py-1.5">
        <Button
          variant="ghost"
          size="icon"
          className="h-6 w-6 cursor-grab text-muted-foreground"
          aria-label={t("pi.dragHandle")}
          {...attributes}
          {...listeners}
        >
          <GripVertical className="w-3.5 h-3.5" />
        </Button>

        <Input
          className="h-7 text-xs flex-1"
          aria-label={t("pi.model.id")}
          value={modelId(model)}
          onChange={(e) => onPatch({ id: e.target.value })}
        />

        <Button
          variant="ghost"
          size="icon"
          className="h-7 w-7"
          aria-label={expanded ? t("pi.model.collapse") : t("pi.model.expand")}
          onClick={() => {
            setExpanded((v) => !v);
            if (!expanded) {
              setRestDraft(JSON.stringify(splitKnown(model).rest, null, 2));
              setRestError(null);
            }
          }}
        >
          {expanded ? (
            <ChevronDown className="w-3.5 h-3.5" />
          ) : (
            <Pencil className="w-3.5 h-3.5" />
          )}
        </Button>
        <Button
          variant="ghost"
          size="icon"
          className="h-7 w-7"
          aria-label={literalNote ? t("pi.test.literalNote") : t("pi.test.run")}
          onClick={onTest}
          disabled={testing}
          title={literalNote ? t("pi.test.literalNote") : t("pi.test.run")}
        >
          {testing ? (
            <Loader2 className="w-3.5 h-3.5 animate-spin" />
          ) : (
            <TestTubeDiagonal className="w-3.5 h-3.5" />
          )}
        </Button>
        <Button
          variant="ghost"
          size="icon"
          className="h-7 w-7 text-destructive hover:text-destructive"
          aria-label={t("pi.model.delete")}
          onClick={onDelete}
        >
          <Trash2 className="w-3.5 h-3.5" />
        </Button>
      </div>

      {!expanded && (
        <div className="px-3 pb-1.5 text-[11px] text-muted-foreground">
          {input.join("/")}
          {displayIndex > 0 ? ` · ${formatContext(displayIndex)}` : ""}
          {model.reasoning === true ? ` · ${t("pi.model.reasoning")}` : ""}
        </div>
      )}

      {expanded && (
        <div className="space-y-3 border-t px-3 py-3">
          <div className="flex items-center justify-between">
            <span className="text-xs text-muted-foreground">
              {t("pi.model.defaultsSection")}
            </span>
            <Button
              variant="ghost"
              size="icon"
              className="h-6 w-6 text-muted-foreground"
              aria-label={t("pi.model.resetDefaults")}
              title={t("pi.model.resetDefaults")}
              onClick={() =>
                void (async () => {
                  // 显示默认生效值(仅表单层,保存时才落盘)；命中画像目录时回画像值
                  const profile = await piApi.profileDefaults(modelId(model));
                  if (profile) {
                    onPatch({
                      contextWindow: profile.contextWindow,
                      maxTokens: profile.maxTokens,
                      thinkingLevelMap: profile.thinkingLevelMap,
                      input: profile.input,
                    });
                  } else {
                    onPatch({
                      contextWindow: 1048576,
                      maxTokens: 131072,
                      thinkingLevelMap: undefined,
                    });
                  }
                })()
              }
            >
              <RefreshCw className="w-3.5 h-3.5" />
            </Button>
          </div>
          <div className="grid grid-cols-2 gap-3">
            <label className="flex items-center justify-between gap-2">
              <span className="text-xs">{t("pi.model.reasoning")}</span>
              <Switch
                aria-label={t("pi.model.reasoning")}
                checked={model.reasoning === true}
                onCheckedChange={(checked) => onPatch({ reasoning: checked })}
              />
            </label>
            <label className="flex items-center gap-2">
              <span className="min-w-[5.5rem] text-xs">
                {t("pi.model.imageInput")}
              </span>
              <Switch
                aria-label={t("pi.model.imageInput")}
                checked={hasImage}
                onCheckedChange={(checked) => {
                  const base = input.filter((x) => x !== "image");
                  if (!base.includes("text")) base.unshift("text");
                  onPatch({ input: checked ? [...base, "image"] : base });
                }}
              />
            </label>
            <div className="space-y-1">
              <Label className="text-xs">{t("pi.model.contextWindow")}</Label>
              <Input
                type="number"
                className="h-7 text-xs appearance-none [&::-webkit-inner-spin-button]:appearance-none [&::-webkit-outer-spin-button]:appearance-none"
                aria-label={t("pi.model.contextWindow")}
                value={
                  typeof model.contextWindow === "number"
                    ? model.contextWindow
                    : ""
                }
                onChange={(e) =>
                  onPatch({
                    contextWindow:
                      e.target.value === ""
                        ? undefined
                        : Number(e.target.value),
                  })
                }
              />
            </div>
            <div className="space-y-1">
              <Label className="text-xs">{t("pi.model.maxTokens")}</Label>
              <Input
                type="number"
                className="h-7 text-xs appearance-none [&::-webkit-inner-spin-button]:appearance-none [&::-webkit-outer-spin-button]:appearance-none"
                aria-label={t("pi.model.maxTokens")}
                value={
                  typeof model.maxTokens === "number" ? model.maxTokens : ""
                }
                onChange={(e) =>
                  onPatch({
                    maxTokens:
                      e.target.value === ""
                        ? undefined
                        : Number(e.target.value),
                  })
                }
              />
            </div>
          </div>

          <ThinkingLevelsEditor
            value={thinkingMap}
            onChange={(next) => onPatch({ thinkingLevelMap: next })}
          />

          {/* 132:显示名移入高级设置底部;空值跟随原名 */}
          <div className="space-y-1">
            <Label className="text-xs">{t("pi.model.displayName")}</Label>
            <Input
              className="h-7 text-xs"
              aria-label={t("pi.model.displayName")}
              value={typeof model.name === "string" ? model.name : ""}
              placeholder={t("pi.model.displayNameFallback")}
              onChange={(e) => onPatch({ name: e.target.value })}
            />
          </div>

          <div className="space-y-1.5">
            <Label className="text-xs">{t("pi.model.extraJson")}</Label>
            <JsonEditor
              value={restDraft}
              onChange={(v: string) => {
                setRestDraft(v);
                try {
                  const parsed = JSON.parse(v || "{}") as Record<
                    string,
                    unknown
                  >;
                  if (
                    !parsed ||
                    typeof parsed !== "object" ||
                    Array.isArray(parsed)
                  ) {
                    setRestError(t("jsonEditor.mustBeObject"));
                    return;
                  }
                  setRestError(null);
                  onPatch({ ...parsed });
                } catch (e) {
                  setRestError(String(e));
                }
              }}
              language="json"
              height={120}
            />
            {restError && (
              <p className="text-xs text-destructive">{restError}</p>
            )}
          </div>
        </div>
      )}
    </div>
  );
}

/** 拉取模型列表内联下拉:点即加入,下拉保持打开可连选 */
/* 098: 获取模型列表 → ModelSelectDialog 多选弹窗 */
function ModelFetchButton({
  existingIds,
  providerBaseUrl,
  providerApiKey,
  providerApi,
  providerHeaders,
  onAdd,
}: {
  existingIds: string[];
  providerBaseUrl: string;
  providerApiKey: string;
  providerApi: string;
  providerHeaders?: Record<string, string>;
  onAdd: (models: ModelRow[]) => void;
}) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const [fetched, setFetched] = useState<string[] | null>(null);
  const [fetching, setFetching] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const canFetch = [
    "openai-completions",
    "openai-responses",
    "azure-openai-responses",
    "anthropic-messages",
  ].includes(providerApi);

  const doFetch = async () => {
    setFetching(true);
    setError(null);
    try {
      const models = await piApi.fetchModels(
        providerBaseUrl,
        providerApiKey,
        providerApi,
        providerHeaders,
      );
      setFetched(models.map((m) => m.id));
    } catch (e) {
      setError(String(e));
    } finally {
      setFetching(false);
    }
  };

  return (
    <>
      <Button
        variant="outline"
        size="sm"
        className="h-7 text-xs shrink-0"
        disabled={!canFetch}
        title={!canFetch ? t("pi.model.fetchUnsupported") : undefined}
        onClick={() => {
          setOpen(true);
          setError(null);
          if (!fetching) void doFetch();
        }}
      >
        <Download className="w-4 h-4 mr-1" />
        {fetching ? t("pi.model.fetching") : t("pi.model.fetch")}
      </Button>
      <ModelSelectDialog
        open={open}
        mode="multi"
        models={fetched ?? []}
        existingIds={existingIds}
        loading={fetching}
        error={error}
        onOpenChange={setOpen}
        onSelect={(ids) => {
          onAdd(ids.map((id) => ({ __initial: true, id })));
        }}
      />
    </>
  );
}

export function PiModelsEditor({
  models,
  onChange,
  providerBaseUrl,
  providerApiKey,
  providerApi,
  providerHeaders,
}: PiModelsEditorProps) {
  const { t } = useTranslation();
  const [addOpen, setAddOpen] = useState(false);
  const [addId, setAddId] = useState("");
  const [addError, setAddError] = useState<string | null>(null);
  const [pendingDeleteIndex, setPendingDeleteIndex] = useState<number | null>(
    null,
  );
  const deletingModel =
    pendingDeleteIndex !== null ? models[pendingDeleteIndex] : null;
  const [testingIds, setTestingIds] = useState<ReadonlySet<string>>(new Set());

  /** 146: 行身份注册表 —— UI 会话内稳定,不持久化 */
  const rowKeyRegistryRef = useRef<RowKeyRegistry>(new WeakMap());
  const rowKeyOf = (m: ModelRow) => getRowKey(rowKeyRegistryRef.current, m);

  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 8 } }),
    useSensor(KeyboardSensor, {
      coordinateGetter: sortableKeyboardCoordinates,
    }),
  );

  /** 数据层 id(判重/校验用,非组件身份) */
  const idValues = useMemo(() => models.map(modelId), [models]);
  /** 146: dnd/React key 用稳定行身份 */
  const rowKeys = useMemo(() => models.map(rowKeyOf), [models]);

  const patchAt = (index: number, patch: ModelRow) => {
    const next = [...models];
    const merged: ModelRow = { ...next[index] };
    for (const [k, v] of Object.entries(patch)) {
      if (v === undefined) delete merged[k];
      else merged[k] = v;
    }
    // 146: patch 产生新对象,携带原行身份,保证输入不重挂
    const carried = rowKeyRegistryRef.current.get(next[index]);
    if (carried) rowKeyRegistryRef.current.set(merged, carried);
    next[index] = merged;
    onChange(next);
  };

  /** 已拉取/手输的 id → 逐项解析初值后合并 */
  const appendWithDefaults = (rows: ModelRow[]) => {
    void (async () => {
      const resolved: ModelRow[] = [];
      for (const r of rows) {
        if (r.__initial === true && typeof r.id === "string") {
          const { __initial: _drop, ...rest } = r;
          void _drop;
          const defaults = await piApi.newModelDefaults(r.id as string);
          resolved.push({ ...rest, ...defaults });
        } else {
          resolved.push(r);
        }
      }
      onChange([...models, ...resolved]);
    })();
  };

  const confirmAdd = () => {
    const id = addId.trim();
    if (!id) {
      setAddError(t("pi.model.idRequired"));
      return;
    }
    if (idValues.includes(id)) {
      setAddError(t("pi.model.alreadyExists"));
      return;
    }
    setAddError(null);
    setAddId("");
    setAddOpen(false);
    appendWithDefaults([{ __initial: true, id }]);
  };

  const handleTest = async (m: ModelRow) => {
    // 146: 测试状态按稳定行身份匹配;请求用点击时的 id 快照
    const rowKey = rowKeyOf(m);
    const id = modelId(m);
    // 094：并发语义——同一行进行中忽略重复点击，不同行互不阻塞
    if (!id || testingIds.has(rowKey)) return;
    setTestingIds((prev) => new Set(prev).add(rowKey));
    try {
      // 179：用点击瞬间的草稿请求头；模型级头覆盖供应商同名头（不区分大小写）
      const result = await piApi.checkModel({
        baseUrl: providerBaseUrl,
        apiKey: providerApiKey,
        apiType: providerApi,
        headers: mergeHeaders(providerHeaders ?? {}, modelHeaders(m)),
        modelId: id,
      });
      if (result.success) {
        toast.success(
          t("pi.test.success", {
            model: result.modelUsed ?? id,
            ms: result.responseTimeMs ?? 0,
          }),
        );
      } else {
        toast.error(`${id}: ${result.message}`);
      }
    } catch (e) {
      toast.error(`${id}: ${String(e)}`);
    } finally {
      setTestingIds((prev) => {
        const next = new Set(prev);
        next.delete(rowKey);
        return next;
      });
    }
  };

  const onDragEnd = (event: DragEndEvent) => {
    const { active, over } = event;
    if (!over || active.id === over.id) return;
    const from = rowKeys.indexOf(String(active.id));
    const to = rowKeys.indexOf(String(over.id));
    if (from < 0 || to < 0) return;
    onChange(arrayMove(models, from, to));
  };

  return (
    <div className="space-y-2">
      <div className="flex h-9 items-center justify-between">
        <Label>{t("pi.model.section")}</Label>
        <div className="flex gap-2">
          <Button
            variant="outline"
            size="sm"
            onClick={() => {
              setAddOpen(true);
              setAddError(null);
            }}
          >
            <Plus className="w-4 h-4 mr-1" />
            {t("pi.model.add")}
          </Button>
        </div>
      </div>

      {addOpen && (
        <div className="flex items-center gap-2 rounded-lg border border-dashed px-2 py-1.5">
          <Input
            autoFocus
            className="h-7 text-xs"
            aria-label={t("pi.model.addIdLabel")}
            value={addId}
            onChange={(e) => setAddId(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") confirmAdd();
              if (e.key === "Escape") setAddOpen(false);
            }}
          />
          <ModelFetchButton
            existingIds={idValues}
            providerBaseUrl={providerBaseUrl}
            providerHeaders={providerHeaders}
            providerApiKey={providerApiKey}
            providerApi={providerApi}
            onAdd={(rows) => {
              appendWithDefaults(rows);
            }}
          />
          <Button size="sm" onClick={confirmAdd}>
            {t("common.confirm")}
          </Button>
          <Button
            size="sm"
            variant="ghost"
            onClick={() => {
              setAddOpen(false);
              setAddError(null);
            }}
          >
            {t("common.cancel")}
          </Button>
        </div>
      )}
      {addError && <p className="text-xs text-destructive">{addError}</p>}

      {models.length > 0 && (
        <DndContext
          sensors={sensors}
          collisionDetection={closestCenter}
          onDragEnd={onDragEnd}
        >
          <SortableContext
            items={rowKeys}
            strategy={verticalListSortingStrategy}
          >
            <div className="space-y-2">
              {models.map((m, i) => (
                <SortableModelRow
                  key={rowKeys[i]}
                  model={m}
                  rowKey={rowKeys[i]}
                  onPatch={(patch) => patchAt(i, patch)}
                  onDelete={() => setPendingDeleteIndex(i)}
                  onTest={() => void handleTest(m)}
                  testing={testingIds.has(rowKeys[i])}
                  literalNote={
                    typeof providerApiKey === "string" &&
                    providerApiKey.startsWith("!")
                  }
                />
              ))}
            </div>
          </SortableContext>
        </DndContext>
      )}

      <ConfirmDialog
        isOpen={pendingDeleteIndex !== null}
        title={t("pi.deleteTitle")}
        message={t("pi.model.deleteConfirmText", {
          id: deletingModel ? modelId(deletingModel) : "",
        })}
        confirmText={t("common.delete")}
        zIndex="top"
        onConfirm={() => {
          if (pendingDeleteIndex === null) return;
          onChange(models.filter((_, x) => x !== pendingDeleteIndex));
          setPendingDeleteIndex(null);
        }}
        onCancel={() => setPendingDeleteIndex(null)}
      />
    </div>
  );
}
