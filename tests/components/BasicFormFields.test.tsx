import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import { useForm } from "react-hook-form";

import { Form } from "@/components/ui/form";
import { BasicFormFields } from "@/components/providers/forms/BasicFormFields";
import type { ProviderFormData } from "@/lib/schemas/provider";

vi.mock("react-i18next", () => ({
  useTranslation: () => ({ t: (key: string) => key }),
}));

function Harness() {
  const form = useForm<ProviderFormData>({
    defaultValues: {
      name: "测试供应商",
      notes: "",
      websiteUrl: "",
      settingsConfig: "{}",
    } as ProviderFormData,
  });
  return (
    <Form {...form}>
      <BasicFormFields form={form} />
    </Form>
  );
}

describe("供应商表单基础字段（076）", () => {
  it("不再渲染「官网链接」输入框", () => {
    render(<Harness />);
    expect(screen.queryByText("provider.websiteUrl")).not.toBeInTheDocument();
    expect(
      screen.queryByPlaceholderText("providerForm.websiteUrlPlaceholder"),
    ).not.toBeInTheDocument();
  });

  it("保留 名称 基础字段（100：备注已拔除）", () => {
    render(<Harness />);
    expect(screen.getByText("provider.name")).toBeInTheDocument();
    expect(screen.queryByText("provider.notes")).not.toBeInTheDocument();
  });
});
