import { fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it } from "vitest";
import { ProviderAdvancedConfig } from "@/components/providers/forms/ProviderAdvancedConfig";
import type { ProviderTestConfig } from "@/types";

function TestHarness() {
  const [testConfig, setTestConfig] = useState<ProviderTestConfig>({
    enabled: false,
  });

  return (
    <ProviderAdvancedConfig
      testConfig={testConfig}
      onTestConfigChange={setTestConfig}
    />
  );
}

describe("ProviderAdvancedConfig model test target", () => {
  it("计费配置块已连码拔除（099）", () => {
    render(<TestHarness />);
    expect(screen.queryByText("计费配置")).toBeNull();
    expect(screen.queryByLabelText("成本倍率")).toBeNull();
    expect(screen.queryByLabelText("计费模式")).toBeNull();
  });

  it("keeps the target visible and editable when separate parameters are disabled", () => {
    render(<TestHarness />);

    const target = screen.getByLabelText("模型测试目标");
    const timeout = screen.getByLabelText("超时时间（秒）");

    expect(target).toBeEnabled();
    expect(timeout).toBeDisabled();

    fireEvent.change(target, { target: { value: "glm-4.5-air" } });

    expect(target).toHaveValue("glm-4.5-air");
    expect(screen.getAllByRole("switch")[0]).not.toBeChecked();
  });
});
