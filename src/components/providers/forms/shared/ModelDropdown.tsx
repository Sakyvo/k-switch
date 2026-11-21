import { useState } from "react";
import { ChevronDown } from "lucide-react";
import { Button } from "@/components/ui/button";
import { ModelSelectDialog } from "@/components/common/ModelSelectDialog";
import type { FetchedModel } from "@/lib/api/model-fetch";

/**
 * 098: 原「模型下拉箭头 + DropdownMenu」统一为 ModelSelectDialog 单选弹窗。
 * 勾选即回填并关闭,底部无按钮。
 */
export function ModelDropdown({
  models,
  onSelect,
}: {
  models: FetchedModel[];
  onSelect: (id: string) => void;
}) {
  const [open, setOpen] = useState(false);

  return (
    <>
      <Button
        variant="outline"
        size="icon"
        className="shrink-0 cursor-pointer"
        type="button"
        onClick={() => setOpen(true)}
      >
        <ChevronDown className="h-4 w-4" />
      </Button>
      <ModelSelectDialog
        open={open}
        mode="single"
        models={models.map((m) => m.id)}
        onOpenChange={setOpen}
        onSelect={(ids) => {
          if (ids[0] !== undefined) onSelect(ids[0]);
        }}
      />
    </>
  );
}
