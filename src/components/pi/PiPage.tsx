import {
  forwardRef,
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
} from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { FileWarning, Save } from "lucide-react";
import { DndContext, closestCenter, type DragEndEvent } from "@dnd-kit/core";
import {
  KeyboardSensor,
  PointerSensor,
  useSensor,
  useSensors,
} from "@dnd-kit/core";
import {
  SortableContext,
  arrayMove,
  sortableKeyboardCoordinates,
  verticalListSortingStrategy,
} from "@dnd-kit/sortable";

import { Button } from "@/components/ui/button";
import { ConfirmDialog } from "@/components/ConfirmDialog";
import JsonEditor from "@/components/JsonEditor";
import {
  piApi,
  type PiModelsSnapshot,
  type PiProviderEntry,
} from "@/lib/api/pi";
import { settingsApi } from "@/lib/api/settings";
import { SortablePiProviderCard } from "@/components/pi/SortablePiProviderCard";
import {
  PiProviderFormPanel,
  type PiProviderFormValue,
} from "@/components/pi/PiProviderFormPanel";

function usePiModelsSnapshot() {
  return useQuery({
    queryKey: ["piModelsSnapshot"],
    queryFn: ({ signal }) => {
      // Reading the signal lets Query discard an obsolete, uncancellable IPC reply.
      void signal;
      return piApi.getSnapshot();
    },
    retry: false,
    refetchOnWindowFocus: false,
  });
}

function usePiModelsWatch(onChange: () => void) {
  const onChangeRef = useRef(onChange);
  onChangeRef.current = onChange;
  useEffect(() => {
    let watchId: number | undefined;
    let unlisten: (() => void) | undefined;
    let cancelled = false;

    const setup = async () => {
      const registration = await piApi.watch();
      if (cancelled) {
        void piApi.unwatch(registration.watchId);
        return;
      }
      watchId = registration.watchId;
      const stop = await piApi.onModelsChanged(() => onChangeRef.current());
      if (cancelled) stop();
      else {
        unlisten = stop;
        onChangeRef.current();
      }
    };
    void setup().catch(() => onChangeRef.current());

    return () => {
      cancelled = true;
      if (watchId !== undefined) {
        void piApi.unwatch(watchId);
      }
      unlisten?.();
    };
  }, []);
}

/** 供工具栏「+」调用的命令句柄。 */
export interface PiPageHandle {
  openAdd: () => void;
}

const PiPage = forwardRef<PiPageHandle>(function PiPage(_, ref) {
  const { t } = useTranslation();
  const queryClient = useQueryClient();
  const { data: snapshot, isLoading, isError } = usePiModelsSnapshot();
  const [repairText, setRepairText] = useState<string | null>(null);
  const [repairError, setRepairError] = useState<string | null>(null);

  // 057: 表单与删除确认
  const [formOpen, setFormOpen] = useState(false);
  const [formInitial, setFormInitial] = useState<PiProviderFormValue | null>(
    null,
  );
  /** 本次表单编辑的原始键；null = 新增或复制（添加新供应商） */
  const [formOriginalKey, setFormOriginalKey] = useState<string | null>(null);
  const [deleteTarget, setDeleteTarget] = useState<PiProviderEntry | null>(
    null,
  );
  // 096: 复制前确认;确认后直接写盘,不开表单
  const [duplicateTarget, setDuplicateTarget] =
    useState<PiProviderEntry | null>(null);

  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 8 } }),
    useSensor(KeyboardSensor, {
      coordinateGetter: sortableKeyboardCoordinates,
    }),
  );

  const invalidate = () =>
    queryClient.invalidateQueries({ queryKey: ["piModelsSnapshot"] });

  usePiModelsWatch(() => {
    // watcher 静默刷新(084):无顶部横幅、无“刷新”按钮
    void invalidate();
  });

  // 磁盘取代:外部修改后,修复模式中的未保存草稿同样被磁盘版本取代
  useEffect(() => {
    if (snapshot?.state !== "loaded") return;
    setRepairText(null);
    setRepairError(null);
  }, [snapshot?.state, snapshot?.path, snapshot?.providers.length]);

  const providers = snapshot?.providers ?? [];

  useEffect(() => {
    if (!formOpen) return;
    if (isError || snapshot?.state === "broken") {
      setFormOpen(false);
      return;
    }
    if (!formOriginalKey) return;
    const entry =
      snapshot?.state === "loaded"
        ? snapshot.providers.find(
            (provider) => provider.key === formOriginalKey,
          )
        : undefined;
    if (!entry) {
      setFormOpen(false);
      return;
    }
    setFormInitial({ key: entry.key, config: entry.config });
  }, [snapshot, isError, formOpen, formOriginalKey]);

  // 直接拖拽(090):拖动结束即写盘,不再暂存顺序、不再有确认条
  const onDragEnd = async (event: DragEndEvent) => {
    const { active, over } = event;
    if (!over || active.id === over.id) return;
    const current = providers.map((p) => p.key);
    const from = current.indexOf(String(active.id));
    const to = current.indexOf(String(over.id));
    if (from < 0 || to < 0) return;
    const next = arrayMove(current, from, to);
    try {
      await piApi.reorderProviders(next);
      await invalidate();
    } catch (error) {
      toast.error(String(error));
    }
  };

  const enterRepair = async () => {
    const raw = await piApi.getRawText();
    setRepairText(raw.content);
  };

  const saveRepair = async () => {
    if (repairText === null) return;
    try {
      await piApi.saveRawText(repairText);
      setRepairText(null);
      setRepairError(null);
      await invalidate();
    } catch (error) {
      setRepairError(String(error));
    }
  };

  const openAdd = () => {
    setFormInitial(null);
    setFormOriginalKey(null);
    setFormOpen(true);
  };

  useImperativeHandle(ref, () => ({ openAdd }));

  const buildCopyKey = (original: string): string => {
    const existing = new Set(providers.map((p) => p.key));
    const base = `${original} copy`;
    if (!existing.has(base)) return base;
    let index = 2;
    while (existing.has(`${base}-${index}`)) index += 1;
    return `${base}-${index}`;
  };

  // 096: 先弹确认弹窗,确认后才复制为「X copy」并写入磁盘
  const openDuplicate = (entry: PiProviderEntry) => {
    setDuplicateTarget(entry);
  };

  const confirmDuplicate = async () => {
    if (!duplicateTarget) return;
    const target = duplicateTarget;
    setDuplicateTarget(null);
    const copyKey = buildCopyKey(target.key);
    try {
      await piApi.saveProvider(
        copyKey,
        structuredClone(target.config),
        undefined,
      );
      await invalidate();
      toast.success(t("pi.providerSaved"));
    } catch (error) {
      toast.error(String(error));
    }
  };

  const openWebsite = async (url: string) => {
    try {
      await settingsApi.openExternal(url);
    } catch (error) {
      toast.error(t("notifications.openLinkFailed"), {
        description: String(error),
      });
    }
  };

  const openEdit = (entry: PiProviderEntry) => {
    setFormInitial({ key: entry.key, config: entry.config });
    setFormOriginalKey(entry.key);
    setFormOpen(true);
  };

  const saveProvider = async (
    value: PiProviderFormValue,
    originalKey: string | null,
  ) => {
    try {
      if (
        isError ||
        snapshot?.state === "broken" ||
        (originalKey &&
          (snapshot?.state !== "loaded" ||
            !providers.some((provider) => provider.key === originalKey)))
      ) {
        throw new Error(t("pi.loadFailed"));
      }
      await piApi.saveProvider(
        value.key,
        value.config,
        originalKey ?? undefined,
      );
      await queryClient.invalidateQueries(
        { queryKey: ["piModelsSnapshot"] },
        { throwOnError: true },
      );
      toast.success(t("pi.providerSaved"));
    } catch (error) {
      toast.error(String(error));
      throw error;
    }
  };

  const confirmDelete = async () => {
    if (!deleteTarget) return;
    try {
      await piApi.deleteProvider(deleteTarget.key);
      await invalidate();
      toast.success(t("pi.providerDeleted"));
    } catch (error) {
      toast.error(String(error));
    } finally {
      setDeleteTarget(null);
    }
  };

  if (isError) {
    return (
      <div role="alert" className="pt-6 text-sm text-destructive">
        {t("pi.loadFailed")}
      </div>
    );
  }

  if (isLoading || !snapshot) {
    return (
      <div className="pt-6 text-sm text-muted-foreground">
        {t("common.loading")}
      </div>
    );
  }

  return (
    <div className="flex flex-col flex-1 min-h-0 overflow-hidden">
      <div className="mt-4 flex-1 overflow-y-auto overflow-x-hidden pb-12">
        {snapshot.state === "missing" && (
          <div className="mt-8 rounded-xl border border-dashed p-8 text-center">
            <p className="text-sm text-muted-foreground">
              {t("pi.missingFileHint", { path: snapshot.path })}
            </p>
          </div>
        )}

        {snapshot.state === "broken" && snapshot.broken && (
          <div className="mt-4 space-y-3">
            <div className="rounded-lg border border-destructive/40 bg-destructive/10 px-3 py-2 text-sm text-destructive flex items-start gap-2">
              <FileWarning className="w-4 h-4 mt-0.5 flex-shrink-0" />
              <div>
                <div>{t("pi.brokenTitle")}</div>
                <div className="text-xs opacity-80">
                  {t("pi.brokenLocation", {
                    line: snapshot.broken.line,
                    column: snapshot.broken.column,
                  })}
                  {" · "}
                  {snapshot.broken.message}
                </div>
              </div>
            </div>
            {repairText === null ? (
              <Button variant="outline" onClick={() => void enterRepair()}>
                <FileWarning className="w-4 h-4 mr-2" />
                {t("pi.enterRepairMode")}
              </Button>
            ) : (
              <div className="space-y-2">
                <JsonEditor
                  value={repairText}
                  onChange={(v: string) => setRepairText(v)}
                  language="json"
                  height={360}
                />
                {repairError && (
                  <div className="text-sm text-destructive">{repairError}</div>
                )}
                <div className="flex gap-2">
                  <Button onClick={() => void saveRepair()}>
                    <Save className="w-4 h-4 mr-2" />
                    {t("pi.saveRepair")}
                  </Button>
                  <Button
                    variant="ghost"
                    onClick={() => {
                      setRepairText(null);
                      setRepairError(null);
                    }}
                  >
                    {t("common.cancel")}
                  </Button>
                </div>
              </div>
            )}
          </div>
        )}

        {snapshot.state === "loaded" && (
          <div className="space-y-3">
            {providers.length === 0 ? (
              <div className="mt-8 rounded-xl border border-dashed p-8 text-center">
                <p className="text-sm text-muted-foreground">
                  {t("pi.emptyProvidersHint", { path: snapshot.path })}
                </p>
              </div>
            ) : (
              <DndContext
                sensors={sensors}
                collisionDetection={closestCenter}
                onDragEnd={onDragEnd}
              >
                <SortableContext
                  items={providers.map((p) => p.key)}
                  strategy={verticalListSortingStrategy}
                >
                  <div className="space-y-3">
                    {providers.map((entry) => (
                      <SortablePiProviderCard
                        key={entry.key}
                        entry={entry}
                        onEdit={openEdit}
                        onDelete={setDeleteTarget}
                        onDuplicate={openDuplicate}
                        onOpenWebsite={openWebsite}
                      />
                    ))}
                  </div>
                </SortableContext>
              </DndContext>
            )}
          </div>
        )}
      </div>

      <PiProviderFormPanel
        open={formOpen}
        onOpenChange={setFormOpen}
        initial={formInitial}
        originalKey={formOriginalKey}
        existingKeys={providers.map((p) => p.key)}
        onSave={saveProvider}
      />

      <ConfirmDialog
        isOpen={deleteTarget !== null}
        title={t("pi.deleteTitle")}
        message={t("pi.deleteConfirm", { key: deleteTarget?.key ?? "" })}
        confirmText={t("common.delete")}
        onConfirm={() => void confirmDelete()}
        onCancel={() => setDeleteTarget(null)}
      />

      <ConfirmDialog
        isOpen={duplicateTarget !== null}
        title={t("common.duplicate")}
        message={t("provider.confirmDuplicate", {
          name: duplicateTarget?.key ?? "",
        })}
        confirmText={t("common.confirm")}
        onConfirm={() => void confirmDuplicate()}
        onCancel={() => setDuplicateTarget(null)}
      />
    </div>
  );
});

export default PiPage;
export type { PiModelsSnapshot };
