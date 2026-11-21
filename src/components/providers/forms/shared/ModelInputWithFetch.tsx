import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { ModelSelectDialog } from "@/components/common/ModelSelectDialog";
import { ChevronDown, Download, Loader2 } from "lucide-react";
import type { FetchedModel } from "@/lib/api/model-fetch";

interface ModelInputWithFetchProps {
  id: string;
  value: string;
  onChange: (value: string) => void;
  placeholder?: string;
  fetchedModels: FetchedModel[];
  isLoading: boolean;
  /** 传入时显示获取按钮;无模型数据时点击会先拉取再开弹窗 */
  onFetch?: () => void;
}

export function ModelInputWithFetch({
  id,
  value,
  onChange,
  placeholder,
  fetchedModels,
  isLoading,
  onFetch,
}: ModelInputWithFetchProps) {
  const { t } = useTranslation();
  const [dialogOpen, setDialogOpen] = useState(false);

  // 098: 获取模型列表 → 统一弹窗(单选,选中即回填并关闭)
  const openDialog = () => {
    setDialogOpen(true);
    if (fetchedModels.length === 0 && onFetch && !isLoading) {
      onFetch();
    }
  };

  const openOrFetchButton = onFetch || fetchedModels.length > 0;

  return (
    <div className="flex gap-1">
      <Input
        id={id}
        type="text"
        value={value}
        onChange={(e) => onChange(e.target.value)}
        placeholder={placeholder}
        autoComplete="off"
        className="flex-1"
      />
      {isLoading ? (
        <Button variant="outline" size="icon" className="shrink-0" disabled>
          <Loader2 className="h-4 w-4 animate-spin" />
        </Button>
      ) : openOrFetchButton ? (
        <Button
          variant="outline"
          size="icon"
          className="shrink-0"
          type="button"
          onClick={openDialog}
          title={t("providerForm.fetchModels")}
        >
          {fetchedModels.length > 0 ? (
            <ChevronDown className="h-4 w-4" />
          ) : (
            <Download className="h-4 w-4" />
          )}
        </Button>
      ) : null}
      <ModelSelectDialog
        open={dialogOpen}
        mode="single"
        models={fetchedModels.map((m) => m.id)}
        loading={isLoading}
        onOpenChange={setDialogOpen}
        onSelect={(ids) => {
          if (ids[0] !== undefined) onChange(ids[0]);
        }}
      />
    </div>
  );
}
