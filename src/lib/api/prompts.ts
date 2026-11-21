import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { exit } from "@tauri-apps/plugin-process";
import type { AppId } from "./types";

export interface GlobalPromptFileSnapshot {
  path: string;
  content: string;
  exists: boolean;
}

export interface GlobalPromptWatchRegistration {
  watchId: number;
  snapshot: GlobalPromptFileSnapshot;
}

export interface GlobalPromptChangedEvent {
  app: AppId;
  path: string;
}

export type GlobalPromptExitReason = "window" | "app";

export interface GlobalPromptExitRequestedEvent {
  reason: GlobalPromptExitReason;
}

export const promptsApi = {
  async read(app: AppId): Promise<GlobalPromptFileSnapshot> {
    return await invoke("read_global_prompt", { app });
  },

  // ---- pi 专属三文件(AGENTS.md / SYSTEM.md / APPEND_SYSTEM.md) ----
  async readPiPrompt(name: string): Promise<GlobalPromptFileSnapshot> {
    return await invoke("pi_read_prompt", { name });
  },

  async savePiPrompt(
    name: string,
    content: string,
  ): Promise<GlobalPromptFileSnapshot> {
    return await invoke("pi_save_prompt", { name, content });
  },

  async watchPiPrompt(name: string): Promise<GlobalPromptWatchRegistration> {
    return await invoke("pi_watch_prompt", { name });
  },

  async unwatchPiPrompt(watchId: number): Promise<void> {
    return await invoke("pi_unwatch_prompt", { watchId });
  },

  async onPiPromptChanged(
    handler: (event: { name: string; path: string }) => void,
  ): Promise<UnlistenFn> {
    return await listen("pi-prompt-changed", (event) => {
      handler(event.payload as { name: string; path: string });
    });
  },

  async save(app: AppId, content: string): Promise<GlobalPromptFileSnapshot> {
    return await invoke("save_global_prompt", { app, content });
  },

  async watch(app: AppId): Promise<GlobalPromptWatchRegistration> {
    return await invoke("watch_global_prompt", { appType: app });
  },

  async unwatch(watchId: number): Promise<void> {
    return await invoke("unwatch_global_prompt", { watchId });
  },

  async setDirty(dirty: boolean): Promise<void> {
    return await invoke("set_global_prompt_dirty", { dirty });
  },

  async confirmExit(): Promise<void> {
    return await invoke("confirm_global_prompt_exit");
  },

  async retryExit(reason: GlobalPromptExitReason): Promise<void> {
    if (reason === "app") {
      await exit(0);
      return;
    }

    await getCurrentWindow().close();
  },

  async onChanged(
    handler: (event: GlobalPromptChangedEvent) => void,
  ): Promise<UnlistenFn> {
    return await listen("global-prompt-file-changed", (event) => {
      handler(event.payload as GlobalPromptChangedEvent);
    });
  },

  async onExitRequested(
    handler: (event: GlobalPromptExitRequestedEvent) => void,
  ): Promise<UnlistenFn> {
    return await listen("global-prompt-exit-requested", (event) => {
      handler(event.payload as GlobalPromptExitRequestedEvent);
    });
  },
};
