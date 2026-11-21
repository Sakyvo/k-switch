/**
 * 供应商的「官网链接」统一派生规则(076):
 * 表单不再手填官网链接;主页/卡片显示与点击统一走本函数。
 *
 * - Claude:一律原样(Anthropic 的 base 地址不带 /v1,无需处理)
 * - 其余应用:剥掉末尾的 `/v1`(大小写不敏感,容忍尾斜线)
 * - 历史弃用存量手填 `websiteUrl`；一律由调用方调用本函数派生
 */
export function deriveWebsiteUrl(baseUrl: string, appId?: string): string {
  const trimmed = baseUrl.trim();
  if (!trimmed) return "";
  if (appId === "claude") return trimmed;

  const withoutTrailingSlash = trimmed.replace(/\/+$/, "");
  return withoutTrailingSlash.replace(/\/v1$/i, "");
}
