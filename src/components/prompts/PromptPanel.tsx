import React, {
  useCallback,
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { FileText, Loader2, Save } from "lucide-react";
import { toast } from "sonner";
import MarkdownEditor from "@/components/MarkdownEditor";
import { ConfirmDialog } from "@/components/ConfirmDialog";
import { Button } from "@/components/ui/button";
import { promptsApi, type AppId } from "@/lib/api";

interface PromptPanelProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  appId: AppId;
}

export interface PromptPanelHandle {
  requestClose: (onConfirmed: () => void) => void;
}

const PromptPanel = React.forwardRef<PromptPanelHandle, PromptPanelProps>(
  ({ open, appId }, ref) => {
    const { t } = useTranslation();
    const [path, setPath] = useState("");
    const [content, setContent] = useState("");
    const [diskContent, setDiskContent] = useState("");
    const [loading, setLoading] = useState(true);
    const [saving, setSaving] = useState(false);
    const [exitConfirmOpen, setExitConfirmOpen] = useState(false);
    const pendingCloseRef = useRef<(() => void) | null>(null);
    const dirtyRef = useRef(false);
    const snapshotOperationRef = useRef(0);

    useEffect(() => {
      if (!open) return;

      let active = true;
      let watchId: number | undefined;
      let unlisten: (() => void) | undefined;

      const applyDiskSnapshot = (snapshot: {
        path: string;
        content: string;
      }) => {
        if (!active) return;
        setPath(snapshot.path);
        setContent(snapshot.content);
        setDiskContent(snapshot.content);
      };

      const setup = async () => {
        try {
          const stopListening = await promptsApi.onChanged(async (event) => {
            if (!active || event.app !== appId) return;
            const readId = ++snapshotOperationRef.current;
            try {
              const snapshot = await promptsApi.read(appId);
              if (readId === snapshotOperationRef.current) {
                applyDiskSnapshot(snapshot);
              }
            } catch (error) {
              if (active && readId === snapshotOperationRef.current) {
                toast.error(t("prompts.diskReadFailed"));
              }
            }
          });
          if (!active) {
            stopListening();
            return;
          }
          unlisten = stopListening;
          const initialReadId = ++snapshotOperationRef.current;
          const registration = await promptsApi.watch(appId);
          if (!active) {
            void promptsApi
              .unwatch(registration.watchId)
              .catch(() => undefined);
            return;
          }
          watchId = registration.watchId;
          if (initialReadId === snapshotOperationRef.current) {
            applyDiskSnapshot(registration.snapshot);
          }
        } catch (error) {
          toast.error(t("prompts.diskReadFailed"));
        } finally {
          if (active) setLoading(false);
        }
      };

      void setup();
      return () => {
        active = false;
        unlisten?.();
        if (watchId !== undefined) {
          void promptsApi.unwatch(watchId);
        }
      };
    }, [appId, open, t]);

    const dirty = content !== diskContent;
    dirtyRef.current = dirty;

    const requestClose = useCallback((onConfirmed: () => void) => {
      if (!dirtyRef.current) {
        onConfirmed();
        return;
      }

      pendingCloseRef.current = onConfirmed;
      setExitConfirmOpen(true);
    }, []);

    useImperativeHandle(ref, () => ({ requestClose }), [requestClose]);

    useEffect(() => {
      let active = true;
      let unlisten: (() => void) | undefined;

      void promptsApi
        .onExitRequested((event) => {
          if (!active) return;
          requestClose(() => {
            void promptsApi
              .retryExit(event.reason)
              .catch(() => toast.error(t("prompts.exitFailed")));
          });
        })
        .then((stopListening) => {
          if (active) {
            unlisten = stopListening;
          } else {
            stopListening();
          }
        })
        .catch(() => undefined);

      return () => {
        active = false;
        unlisten?.();
      };
    }, [requestClose, t]);

    useEffect(() => {
      void promptsApi.setDirty(dirty).catch(() => undefined);
    }, [dirty]);

    useEffect(
      () => () => {
        void promptsApi.setDirty(false).catch(() => undefined);
      },
      [],
    );

    const handleConfirmClose = async () => {
      try {
        await promptsApi.confirmExit();
        const onConfirmed = pendingCloseRef.current;
        pendingCloseRef.current = null;
        setContent(diskContent);
        setExitConfirmOpen(false);
        onConfirmed?.();
      } catch (error) {
        toast.error(t("prompts.exitFailed"));
      }
    };

    const handleCancelClose = () => {
      pendingCloseRef.current = null;
      setExitConfirmOpen(false);
    };

    const handleSave = async () => {
      const saveId = ++snapshotOperationRef.current;
      setSaving(true);
      try {
        const snapshot = await promptsApi.save(appId, content);
        if (saveId === snapshotOperationRef.current) {
          setPath(snapshot.path);
          setContent(snapshot.content);
          setDiskContent(snapshot.content);
        }
        toast.success(t("prompts.saveSuccess"), { closeButton: true });
      } catch (error) {
        toast.error(t("prompts.saveFailed"));
      } finally {
        setSaving(false);
      }
    };

    if (loading) {
      return (
        <div className="flex-1 py-12 text-center text-muted-foreground">
          {t("prompts.loading")}
        </div>
      );
    }

    return (
      <>
        <div className="flex min-h-0 flex-1 flex-col gap-4 px-6 pb-6">
          <div className="flex items-start gap-3 rounded-xl border border-border bg-card/50 p-4">
            <FileText className="mt-0.5 h-5 w-5 text-primary" />
            <div className="min-w-0">
              <p className="break-all font-mono text-xs text-muted-foreground">
                {path}
              </p>
            </div>
          </div>
          <MarkdownEditor
            value={content}
            onChange={setContent}
            placeholder={t("prompts.diskEditorPlaceholder")}
            className="min-h-0 flex-1"
            minHeight="420px"
          />
          <div className="flex items-center justify-between gap-3">
            <span className="text-xs text-muted-foreground" aria-live="polite">
              {dirty ? t("prompts.unsaved") : t("prompts.saved")}
            </span>
            <Button onClick={handleSave} disabled={!dirty || saving}>
              {saving ? (
                <Loader2 className="mr-2 h-4 w-4 animate-spin" />
              ) : (
                <Save className="mr-2 h-4 w-4" />
              )}
              {t("prompts.save")}
            </Button>
          </div>
        </div>
        <ConfirmDialog
          isOpen={exitConfirmOpen}
          title={t("prompts.unsavedExitTitle")}
          message={t("prompts.unsavedExitMessage")}
          confirmText={t("prompts.discardChanges")}
          zIndex="top"
          onConfirm={() => void handleConfirmClose()}
          onCancel={handleCancelClose}
        />
      </>
    );
  },
);

PromptPanel.displayName = "PromptPanel";

export default PromptPanel;
