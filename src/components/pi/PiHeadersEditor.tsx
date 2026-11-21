import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { ChevronDown, Settings2, Trash2 } from "lucide-react";
import { ConfirmDialog } from "@/components/ConfirmDialog";
import { PiHeaderTemplatesDialog } from "@/components/pi/PiHeaderTemplatesDialog";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  DropdownMenu,
  DropdownMenuTrigger,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
} from "@/components/ui/dropdown-menu";
import * as piApiModule from "@/lib/api/pi";
import type { PiHeaderTemplateEntry } from "@/lib/api/pi";

/**
 * 模板库 API 是可选依赖：模板库不可用时菜单仍提供内置模板，
 * 管理入口显示原因，不影响既有供应商编辑流程。
 */
const templatesApi = (
  piApiModule as {
    piHeaderTemplatesApi?: typeof import("@/lib/api/pi").piHeaderTemplatesApi;
  }
).piHeaderTemplatesApi;
import {
  PI_HEADER_PRESETS,
  headerMap,
  headersToRows,
  newHeaderRow,
  sameHeaders,
  type PiHeaderRow,
  type PiHeaderTemplate,
} from "@/utils/piHeaders";

export function PiHeaderRows({
  rows,
  onChange,
}: {
  rows: PiHeaderRow[];
  onChange: (rows: PiHeaderRow[]) => void;
}) {
  const { t } = useTranslation();
  return (
    <>
      {rows.length > 0 && (
        <div className="flex items-center gap-2">
          <span className="w-1/3 text-xs text-muted-foreground">
            {t("pi.headerTemplates.name")}
          </span>
          <span className="flex-1 text-xs text-muted-foreground">
            {t("pi.headerTemplates.value")}
          </span>
          <span className="h-8 w-8" aria-hidden />
        </div>
      )}
      {rows.map((row, index) => (
        <div key={row.id} className="flex items-center gap-2">
          <Input
            aria-label={`${t("pi.headerTemplates.name")} ${index + 1}`}
            value={row.name}
            onChange={(e) =>
              onChange(
                rows.map((item) =>
                  item.id === row.id ? { ...item, name: e.target.value } : item,
                ),
              )
            }
            className="w-1/3"
          />
          <Input
            aria-label={`${t("pi.headerTemplates.value")} ${index + 1}`}
            value={row.value}
            onChange={(e) =>
              onChange(
                rows.map((item) =>
                  item.id === row.id
                    ? { ...item, value: e.target.value }
                    : item,
                ),
              )
            }
            className="flex-1"
          />
          <Button
            variant="ghost"
            size="icon"
            className="h-8 w-8 hover:bg-red-100 hover:text-red-500 dark:hover:bg-red-500/10 dark:hover:text-red-400"
            aria-label={`${t("common.delete")} ${index + 1}`}
            title={t("common.delete")}
            onClick={() => onChange(rows.filter((item) => item.id !== row.id))}
          >
            <Trash2 className="h-4 w-4" />
          </Button>
        </div>
      ))}
    </>
  );
}

export function PiHeadersEditor({
  rows,
  onChange,
}: {
  rows: PiHeaderRow[];
  onChange: (rows: PiHeaderRow[]) => void;
}) {
  const { t } = useTranslation();
  const [pending, setPending] = useState<PiHeaderTemplate | null>(null);
  const [custom, setCustom] = useState<PiHeaderTemplateEntry[]>([]);
  const [managing, setManaging] = useState(false);

  useEffect(() => {
    let active = true;
    void templatesApi
      ?.list()
      .then((snapshot) => {
        if (active) setCustom(snapshot.templates);
      })
      .catch(() => {
        // 模板库不可读时菜单只提供内置模板，管理入口会显示原因
      });
    return () => {
      active = false;
    };
  }, []);

  const apply = (template: PiHeaderTemplate) => {
    if (sameHeaders(rows, template.headers)) return;
    if (rows.length) setPending(template);
    else onChange(headersToRows(template.headers));
  };

  return (
    <div className="space-y-2">
      <div className="flex items-center gap-3">
        <Label className="mr-auto">{t("pi.form.headers")}</Label>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button variant="outline" size="sm">
              {t("pi.headerTemplates.apply")}
              <ChevronDown className="ml-1 h-4 w-4" />
            </Button>
          </DropdownMenuTrigger>
          {/* 菜单项直接开弹窗时，关闭菜单会把焦点抢回触发器，
              与弹窗焦点锁互相拉扯；交出焦点控制权给弹窗 */}
          <DropdownMenuContent
            align="end"
            className="z-[100]"
            onCloseAutoFocus={(event) => event.preventDefault()}
          >
            {PI_HEADER_PRESETS.map((template) => (
              <DropdownMenuItem
                key={template.name}
                onSelect={() => apply(template)}
              >
                {template.name}
              </DropdownMenuItem>
            ))}
            {custom.length > 0 && <DropdownMenuSeparator />}
            {custom.map((entry) => (
              <DropdownMenuItem key={entry.name} onSelect={() => apply(entry)}>
                {entry.name}
              </DropdownMenuItem>
            ))}
            <DropdownMenuSeparator />
            <DropdownMenuItem onSelect={() => setManaging(true)}>
              <Settings2 className="mr-2 h-4 w-4" />
              {t("pi.headerTemplates.manage")}
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
        <Button
          variant="outline"
          size="sm"
          onClick={() => onChange([...rows, newHeaderRow()])}
        >
          {t("common.add")}
        </Button>
      </div>
      <PiHeaderRows rows={rows} onChange={onChange} />
      <ConfirmDialog
        isOpen={pending !== null}
        title={t("pi.headerTemplates.replaceTitle")}
        message={t("pi.headerTemplates.replaceMessage")}
        onCancel={() => setPending(null)}
        onConfirm={() => {
          if (pending) onChange(headersToRows(pending.headers));
          setPending(null);
        }}
      />
      <PiHeaderTemplatesDialog
        open={managing}
        onOpenChange={setManaging}
        currentHeaders={headerMap(rows)}
        initialTemplates={custom}
        onTemplatesChanged={setCustom}
      />
    </div>
  );
}
