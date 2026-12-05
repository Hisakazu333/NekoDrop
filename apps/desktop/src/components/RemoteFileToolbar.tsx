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
import { Button } from "@/components/base/buttons/button";
import { IconButton } from "@/components/base/buttons/icon-button";
import { Input } from "@/components/base/input/input";
import { invokeCommand } from "../tauri";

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
          aria-label="上级目录"
          title="上级目录"
          icon={RiArrowUpSLine}
          size="small"
          disabled={directoryPath === "." || isDisabled}
          onClick={onNavigateUp}
        />
        <div className="min-w-[120px] flex-1 truncate rounded-lg bg-background-secondary-default px-3 py-1.5 font-mono text-caption-1-medium text-text-secondary" dir="ltr">
          {directoryPath}
        </div>
        <IconButton
          aria-label="刷新目录"
          title="刷新目录"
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
          新建目录
        </Button>
        {selectedEntry && (
          <>
            <IconButton
              aria-label="重命名所选项"
              title="重命名"
              icon={RiEditLine}
              size="small"
              disabled={!canMutateSelection}
              onClick={beginRename}
            />
            <IconButton
              aria-label="删除所选项"
              title="删除"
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
            aria-label={editMode === "create" ? "新目录名称" : "新名称"}
            size="small"
            value={nameDraft}
            onChange={setNameDraft}
            placeholder={editMode === "create" ? "目录名称" : "新名称"}
            isDisabled={isDisabled}
            autoFocus
            className="min-w-0 flex-1"
            inputDir="auto"
          />
          <IconButton
            aria-label={editMode === "create" ? "创建目录" : "保存名称"}
            title={editMode === "create" ? "创建目录" : "保存名称"}
            icon={RiCheckLine}
            size="small"
            disabled={isDisabled || !nameDraft.trim()}
            type="submit"
          />
          <IconButton
            aria-label="取消"
            title="取消"
            icon={RiCloseLine}
            size="small"
            disabled={isDisabled}
            onClick={() => setEditMode(null)}
          />
        </form>
      )}
      {selectedEntry?.is_symlink && (
        <p className="mt-1.5 text-caption-1-medium text-text-tertiary">
          符号链接不可浏览或修改
        </p>
      )}
    </div>
  );
}
