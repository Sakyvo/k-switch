Status: done

## Goal

修正托盘「快速显示」开关的双向语义，使开启＝左键直接打开主窗口、关闭＝左右键均打开菜单。

## Context

`src-tauri/src/lib.rs` 把 `effective_tray_menu_on_left_click(pref)`（菜单态）传给按快速显示态判读的 `should_open_main_window_on_tray_click`，形成双重取反：开启时算出「不打开窗口」、关闭时算出「打开窗口」，与用户报告的镜像症状一致。

## Requirements

- 托盘左键判定使用原始偏好值（开启＝快速显示＝打开主窗口）。
- `show_menu_on_left_click` 使用取反后的菜单态；Linux 平台仍强制菜单。
- 四种组合（开/关 × 左/右键）语义测试锁定，防止再次搞反。
- 设置页开关文案与 `useSettingsForm` 回退默认保持一致。

## Acceptance

- `cargo test --features test-hooks` 托盘与设置相关用例全绿，新增组合语义测试覆盖四种状态。
- 前端开关文案三语与行为一致，无残留旧语义描述。
