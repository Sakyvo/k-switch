import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";
import { ProviderIcon } from "@/components/ProviderIcon";
import {
  DndContext,
  closestCenter,
  KeyboardSensor,
  PointerSensor,
  useSensor,
  useSensors,
  type DragEndEvent,
} from "@dnd-kit/core";
import {
  SortableContext,
  horizontalListSortingStrategy,
  sortableKeyboardCoordinates,
  useSortable,
} from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import type { SettingsFormState } from "@/hooks/useSettings";
import type { VisibleApps } from "@/types";
import type { AppId } from "@/lib/api";
import { resolveAppOrder, moveApp } from "@/lib/appOrder";

interface AppVisibilitySettingsProps {
  settings: SettingsFormState;
  onChange: (updates: Partial<SettingsFormState>) => void;
}

export const APP_META: Record<AppId, { icon: string; nameKey: string }> = {
  claude: { icon: "claude", nameKey: "apps.claudeCode" },
  "claude-desktop": { icon: "claude", nameKey: "apps.claudeDesktop" },
  codex: { icon: "openai", nameKey: "apps.codex" },
  pi: { icon: "pi", nameKey: "apps.pi" },
  gemini: { icon: "gemini", nameKey: "apps.gemini" },
  opencode: { icon: "opencode", nameKey: "apps.opencode" },
  openclaw: { icon: "openclaw", nameKey: "apps.openclaw" },
  hermes: { icon: "hermes", nameKey: "apps.hermes" },
};

export function AppVisibilitySettings({
  settings,
  onChange,
}: AppVisibilitySettingsProps) {
  const { t } = useTranslation();

  const visibleApps: VisibleApps = settings.visibleApps ?? {
    claude: true,
    "claude-desktop": true,
    codex: true,
    gemini: true,
    opencode: true,
    openclaw: true,
    hermes: true,
    pi: true,
  };

  // 应用顺序:用户自定义顺序优先,未设置时用规范顺序(093)
  const orderedApps = resolveAppOrder(settings.appOrder);

  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 8 } }),
    useSensor(KeyboardSensor, {
      coordinateGetter: sortableKeyboardCoordinates,
    }),
  );

  // 106：拖拽期间锁定最近的可滚动祖先，防止鼠标靠近窗口上下边缘时页面滚动
  const dragScrollLockRef: {
    container: HTMLElement | null;
    scrollTop: number;
  } = { container: null, scrollTop: 0 };

  function lockScrollDuringDrag(event: { active: unknown }) {
    const node = (
      event.active as { rect?: { current?: { initial?: DOMRect } } }
    )?.rect?.current?.initial;
    const el = node
      ? document.elementFromPoint(
          node.left + node.width / 2,
          node.top + node.height / 2,
        )
      : null;
    const scroller = el?.closest(
      ".overflow-y-auto, .overflow-auto",
    ) as HTMLElement | null;
    if (scroller) {
      dragScrollLockRef.container = scroller;
      dragScrollLockRef.scrollTop = scroller.scrollTop;
    }
  }

  function unlockScrollAfterDrag() {
    const { container, scrollTop } = dragScrollLockRef;
    if (container) {
      container.scrollTop = scrollTop;
      dragScrollLockRef.container = null;
    }
  }

  const handleDragEnd = (event: DragEndEvent) => {
    const { active, over } = event;
    if (!over || active.id === over.id) return;
    const from = orderedApps.indexOf(active.id as AppId);
    const to = orderedApps.indexOf(over.id as AppId);
    if (from < 0 || to < 0) return;
    onChange({ appOrder: moveApp(orderedApps, from, to) });
  };

  // Count how many apps are currently visible
  const visibleCount = Object.values(visibleApps).filter(Boolean).length;

  const handleToggle = (appId: AppId) => {
    const isCurrentlyVisible = visibleApps[appId];
    // Prevent disabling the last visible app
    if (isCurrentlyVisible && visibleCount <= 1) return;

    onChange({
      visibleApps: {
        ...visibleApps,
        [appId]: !isCurrentlyVisible,
      },
    });
  };

  return (
    <section className="space-y-2">
      <header className="space-y-1">
        <h3 className="text-sm font-medium">
          {t("settings.appVisibility.title")}
        </h3>
      </header>
      <DndContext
        sensors={sensors}
        collisionDetection={closestCenter}
        onDragStart={(event) => {
          lockScrollDuringDrag(event);
        }}
        onDragEnd={(event) => {
          unlockScrollAfterDrag();
          handleDragEnd(event);
        }}
        onDragCancel={() => {
          unlockScrollAfterDrag();
        }}
      >
        <SortableContext
          items={orderedApps}
          strategy={horizontalListSortingStrategy}
        >
          <div className="inline-flex gap-1 rounded-md border border-border-default bg-background p-1">
            {orderedApps.map((id) => {
              const app = { id, ...APP_META[id] };
              const isVisible = visibleApps[app.id];
              // Disable button if this is the last visible app
              const isDisabled = isVisible && visibleCount <= 1;

              return (
                <SortableAppButton
                  key={app.id}
                  id={app.id}
                  active={isVisible}
                  disabled={isDisabled}
                  onClick={() => handleToggle(app.id)}
                  icon={app.icon}
                  name={t(app.nameKey)}
                >
                  {t(app.nameKey)}
                </SortableAppButton>
              );
            })}
          </div>
        </SortableContext>
      </DndContext>
    </section>
  );
}

interface SortableAppButtonProps extends AppButtonProps {
  id: AppId;
}

function SortableAppButton({ id, ...props }: SortableAppButtonProps) {
  const { attributes, listeners, setNodeRef, transform, transition } =
    useSortable({ id });
  const style = {
    transform: CSS.Translate.toString(transform),
    transition,
  };
  // 106：回退独立把手——恢复整个 chip 作为拖拽句柄
  return (
    <div ref={setNodeRef} style={style}>
      <AppButton {...props} dragHandleProps={{ attributes, listeners }} />
    </div>
  );
}

interface AppButtonProps {
  active: boolean;
  disabled?: boolean;
  onClick: () => void;
  icon: string;
  name: string;
  children: React.ReactNode;
  /** 拖拽把手属性(dnd-kit),由可排序包装器注入 */
  dragHandleProps?: {
    attributes: import("@dnd-kit/core").DraggableAttributes;
    listeners?: Record<string, unknown> | undefined;
  };
}

function AppButton({
  active,
  disabled,
  onClick,
  icon,
  name,
  children,
  dragHandleProps,
}: AppButtonProps) {
  return (
    <div className="relative">
      <Button
        type="button"
        onClick={onClick}
        disabled={disabled}
        size="sm"
        variant={active ? "default" : "ghost"}
        aria-label={`app-chip-${name}`}
        {...(dragHandleProps?.attributes ?? {})}
        {...(dragHandleProps?.listeners ?? {})}
        className={cn(
          "min-w-[90px] w-auto gap-1.5 px-3 pl-4",
          active
            ? "shadow-sm"
            : "text-muted-foreground hover:text-foreground hover:bg-muted",
        )}
      >
        <ProviderIcon icon={icon} name={name} size={14} />
        {children}
      </Button>
    </div>
  );
}
