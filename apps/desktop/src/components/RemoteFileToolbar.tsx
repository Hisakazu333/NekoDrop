import React, { useState } from "react";
import {
  RiArrowUpSLine,
  RiCheckLine,
  RiCloseLine,
  RiDeleteBinLine,
  RiEditLine,
  RiFolderAddLine,
  RiRefreshLine
} from "@remixicon/react";
import { Button } from "@/ui/controls";
import { IconButton } from "@/ui/controls";
import { Input } from "@/ui/controls";
import { invokeCommand } from "../tauri";
import { useAppContext } from "../context/AppContext";

interface SelectedEntry {
  name: string;
  path: string;
  is_directory: boolean;
  is_symlink: boolean;
}

interface RemoteFileToolbarProps {
  deviceId: string;
  directoryPath: string;
  selectedEntry: SelectedEntry | null;
  disabled: boolean;
  onNavigateUp: () => void;
  onRefresh: () => void;
  onBeforeMutate: (action: RemoteFileAction, entry: SelectedEntry | null) => boolean;
  onChanged: (action: RemoteFileAction) => Promise<unknown>;
  onError: (message: string | null) => void;
}

type NameEditMode = "create" | "rename";
type RemoteFileAction = NameEditMode | "delete";

function childPath(directory: string, name: string) {
  return directory === "." ? name : `${directory.replace(/\/$/, "")}/${name}`;
}

export function RemoteFileToolbar({
  deviceId,
  directoryPath,
  selectedEntry,
  disabled,
  onNavigateUp,
  onRefresh,
  onBeforeMutate,
  onChanged,
  onError
}: RemoteFileToolbarProps) {
  const { t } = useAppContext();
  const [editMode, setEditMode] = useState<NameEditMode | null>(null);
  const [nameDraft, setNameDraft] = useState("");
  const [mutating, setMutating] = useState(false);
  const isDisabled = disabled || mutating;
  const canMutateSelection = Boolean(selectedEntry && !selectedEntry.is_symlink && !isDisabled);

  const beginCreate = () => {
    setEditMode("create");
    setNameDraft("");
    onError(null);
  };

  const beginRename = () => {
    if (!selectedEntry || selectedEntry.is_symlink) return;
    setEditMode("rename");
    setNameDraft(selectedEntry.name);
    onError(null);
  };

  const submitNameEdit = async (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (!editMode) return;
    const name = nameDraft.trim();
    if (!name || name === "." || name === ".." || /[\\/]/.test(name)) {
      onError("名称不能为空，也不能包含路径分隔符");
      return;
    }
    if (!onBeforeMutate(editMode, selectedEntry)) return;

    setMutating(true);
    onError(null);
    try {
      if (editMode === "create") {
        await invokeCommand<void>("remote_access_create_directory", {
          deviceId,
          path: childPath(directoryPath, name)
        });
      } else if (selectedEntry) {
        await invokeCommand<void>("remote_access_rename", {
          deviceId,
          path: selectedEntry.path,
          newPath: childPath(directoryPath, name)
        });
      }
      setEditMode(null);
      setNameDraft("");
      await onChanged(editMode);
    } catch (cause) {
      onError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setMutating(false);
    }
  };

  const deleteSelection = async () => {
    if (!selectedEntry || selectedEntry.is_symlink) return;
    const subject = selectedEntry.is_directory ? "目录" : "文件";
    if (!window.confirm(`确定删除${subject}“${selectedEntry.name}”吗？`)) return;
    if (!onBeforeMutate("delete", selectedEntry)) return;
    setMutating(true);
    onError(null);
    try {
      await invokeCommand<void>("remote_access_delete", {
        deviceId,
        path: selectedEntry.path,
        recursive: selectedEntry.is_directory
      });
      await onChanged("delete");
    } catch (cause) {
      onError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setMutating(false);
    }
  };

  return (
    <div className="border-b border-separator-border px-4 py-2">
      <div className="flex min-h-8 flex-wrap items-center gap-2">
        <IconButton
          aria-label={t("上级目录")}
          title={t("上级目录")}
          icon={RiArrowUpSLine}
          size="small"
          disabled={directoryPath === "." || isDisabled}
          onClick={onNavigateUp}
        />
        <div className="min-w-[120px] flex-1 truncate rounded-lg bg-background-secondary-default px-3 py-1.5 font-mono text-caption-1-medium text-text-secondary" dir="ltr">
          {directoryPath}
        </div>
        <IconButton
          aria-label={t("刷新目录")}
          title={t("刷新目录")}
          icon={RiRefreshLine}
          size="small"
          disabled={isDisabled}
          onClick={onRefresh}
        />
        <Button
          variant="secondary"
          size="small"
          leadingIcon={RiFolderAddLine}
          disabled={isDisabled}
          onClick={beginCreate}
        >
          {t("新建目录")}
        </Button>
        {selectedEntry && (
          <>
            <IconButton
              aria-label={t("重命名")}
              title={t("重命名")}
              icon={RiEditLine}
              size="small"
              disabled={!canMutateSelection}
              onClick={beginRename}
            />
            <IconButton
              aria-label={t("删除")}
              title={t("删除")}
              icon={RiDeleteBinLine}
              size="small"
              disabled={!canMutateSelection}
              onClick={() => void deleteSelection()}
            />
          </>
        )}
      </div>
      {editMode && (
        <form className="mt-2 flex items-end gap-2" onSubmit={(event) => void submitNameEdit(event)}>
          <Input
            aria-label={t(editMode === "create" ? "目录名称" : "新名称")}
            size="small"
            value={nameDraft}
            onChange={setNameDraft}
            placeholder={t(editMode === "create" ? "目录名称" : "新名称")}
            disabled={isDisabled}
            autoFocus
            className="min-w-0 flex-1"
            dir="auto"
          />
          <IconButton
            aria-label={t(editMode === "create" ? "新建目录" : "保存")}
            title={t(editMode === "create" ? "新建目录" : "保存")}
            icon={RiCheckLine}
            size="small"
            disabled={isDisabled || !nameDraft.trim()}
            type="submit"
          />
          <IconButton
            aria-label={t("取消")}
            title={t("取消")}
            icon={RiCloseLine}
            size="small"
            disabled={isDisabled}
            onClick={() => setEditMode(null)}
          />
        </form>
      )}
      {selectedEntry?.is_symlink && (
        <p className="mt-1.5 text-caption-1-medium text-text-tertiary">
          {t("符号链接不可浏览或修改")}
        </p>
      )}
    </div>
  );
}
