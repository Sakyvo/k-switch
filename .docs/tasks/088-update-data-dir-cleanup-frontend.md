Status: done (manual acceptance pending)

验收证据：
- 构建验收：tsc=0、lint=0、vitest=530/530（`; npx vitest run` exit=0）
- 代码修复单测/集成：data_dir::archive 系列 3 个用例箕绿；provider_service 全量 67/67
- 官网链接化石问题：ProviderCard 现在一律由 deriveWebsiteUrl(baseUrl) 派生，与 settings.* 手填无关
- 存量清理：启动时 `archive_legacy_data_files` 把 `.cc-switch-lite.db` 和 `.cc-switch/` 从 data/ 挪进 backups/，且 K Switch 从此无视 backups 里的旧件
