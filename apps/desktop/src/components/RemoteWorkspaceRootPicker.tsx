import React, { useEffect, useState } from "react";
import { RiFolderOpenLine } from "@remixicon/react";
import { Button } from "@/ui/controls";
import { Input } from "@/ui/controls";
import { invokeCommand } from "../tauri";
import { useAppContext } from "../context/AppContext";

interface WorkspaceRoot {
  root_label: string;
  root_path: string;
  current_path: string;
}

interface RemoteWorkspaceRootPickerProps {
  deviceId: string;
  rootPath: string;
  onBeforeChange: () => boolean;
  onChanged: (workspace: WorkspaceRoot) => void;
  onError: (message: string | null) => void;
}

export function RemoteWorkspaceRootPicker({
  deviceId,
  rootPath,
  onBeforeChange,
  onChanged,
  onError
}: RemoteWorkspaceRootPickerProps) {
  const { t } = useAppContext();
  const [isEditing, setIsEditing] = useState(false);
  const [draft, setDraft] = useState(rootPath);
  const [saving, setSaving] = useState(false);

  useEffect(() => setDraft(rootPath), [rootPath]);

  const applyRoot = async (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const path = draft.trim();
    if (!path) {
      onError("请输入目标设备上的绝对目录路径");
      return;
    }
    if (path === rootPath || !onBeforeChange()) return;
    setSaving(true);
    onError(null);
    try {
      const workspace = await invokeCommand<WorkspaceRoot>("remote_access_set_workspace_root", {
        deviceId,
        rootPath: path
      });
      onChanged(workspace);
      setDraft(workspace.root_path);
      setIsEditing(false);
    } catch (cause) {
      onError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setSaving(false);
    }
  };

  if (!isEditing) {
    return (
      <Button
        variant="secondary"
        size="small"
        leadingIcon={RiFolderOpenLine}
        onClick={() => {
          setDraft(rootPath);
          setIsEditing(true);
        }}
      >
        {t("更换目录")}
      </Button>
    );
  }

  return (
    <form className="flex min-w-[280px] flex-wrap items-end gap-2" onSubmit={(event) => void applyRoot(event)}>
      <Input
        aria-label={t("更换目录")}
        size="small"
        value={draft}
        onChange={setDraft}
        placeholder={rootPath}
        disabled={saving}
        autoFocus
        className="min-w-[200px] flex-1"
        dir="auto"
      />
      <Button type="submit" variant="primary" size="small" disabled={saving || !draft.trim() || draft.trim() === rootPath}>
        {t(saving ? "切换中" : "应用")}
      </Button>
      <Button
        type="button"
        variant="secondary"
        size="small"
        disabled={saving}
        onClick={() => {
          setDraft(rootPath);
          setIsEditing(false);
        }}
      >
        {t("取消")}
      </Button>
    </form>
  );
}
