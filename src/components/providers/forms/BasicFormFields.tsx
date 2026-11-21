import { useTranslation } from "react-i18next";
import type { ReactNode } from "react";
import {
  FormControl,
  FormField,
  FormItem,
  FormLabel,
  FormMessage,
} from "@/components/ui/form";
import { Input } from "@/components/ui/input";
import type { UseFormReturn } from "react-hook-form";
import type { ProviderFormData } from "@/lib/schemas/provider";

interface BasicFormFieldsProps {
  form: UseFormReturn<ProviderFormData>;
  /** Slot to render content between icon and name fields */
  beforeNameSlot?: ReactNode;
}

export function BasicFormFields({
  form,
  beforeNameSlot,
}: BasicFormFieldsProps) {
  const { t } = useTranslation();

  return (
    <>
      {/* Slot for additional fields before name */}
      {beforeNameSlot}

      {/* 基础信息（105：供应商名称整行） */}
      <FormField
        control={form.control}
        name="name"
        render={({ field }) => (
          <FormItem>
            <FormLabel>{t("provider.name")}</FormLabel>
            <FormControl>
              <Input {...field} placeholder={t("provider.namePlaceholder")} />
            </FormControl>
            <FormMessage />
          </FormItem>
        )}
      />
    </>
  );
}
