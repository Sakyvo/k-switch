Status: done

## Parent

`.docs/tasks/151-session-readable-projection-anchor.md`

## What to build

在左侧会话项时间行显示 `projectDir` basename；右侧文件夹入口改为打开项目目录，旁边保留复制路径按钮。为会话提供只打开、不创建目录的 Tauri 命令；目录不存在或打开失败时显示本地化错误并保留复制路径。

## Acceptance criteria

- [x] 左栏显示最后一级文件夹名，缺失路径时不显示错误占位（`SessionItem` 用 `getBaseName(session.projectDir)`，为空则不渲染）。
- [x] 文件夹点击打开现有目录，不创建缺失目录（新命令 `open_session_project_dir` + `validate_session_project_dir` 只校验 `is_dir()`，测试 `missing_directory_is_never_created` 断言目录未被创建）。
- [x] 复制路径仍可单独使用（右栏文件夹按钮旁独立 `copyProjectDir` 按钮）。
- [x] 不存在目录、权限失败和空路径均有中英日文案与测试（`openProjectDirFailed` 三语；Rust 侧 `empty_path_is_rejected`、`relative_path_is_rejected`、`missing_directory_is_never_created`；前端 `SessionFolderNavigation.test.tsx` 4 项含失败分支）。

## Blocked by

None - can start immediately
