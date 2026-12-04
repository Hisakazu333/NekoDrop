import React, { useCallback, useEffect, useMemo, useState } from "react";
import {
  RiArrowUpSLine,
  RiErrorWarningLine,
  RiFileTextLine,
  RiFolderLine,
  RiRefreshLine,
  RiSave3Line,
  RiShieldCheckLine,
  RiTerminalBoxLine
} from "@remixicon/react";
import { Button } from "@/components/base/buttons/button";
import { IconButton } from "@/components/base/buttons/icon-button";
import { Select, SelectItem } from "@/components/base/select/select";
import { Textarea } from "@/components/base/textarea/textarea";
import { cx } from "@/utils/cx";
import { useAppContext } from "../context/AppContext";
import { invokeCommand } from "../tauri";
import { RemoteTerminalPanel } from "./RemoteTerminalPanel";

type WorkspaceTab = "files" | "terminal";

interface RemoteFileEntry {
  name: string;
  path: string;
  is_directory: boolean;
  size: number;
  modified_at_ms: number | null;
}

interface RemoteDirectory {
  path: string;
  entries: RemoteFileEntry[];
}

interface RemoteTextFile {
  path: string;
  content: string;
  size: number;
}

function parentPath(path: string) {
  const parts = path.replace(/\\/g, "/").split("/").filter(Boolean);
  parts.pop();
  return parts.length ? parts.join("/") : ".";
}

function formatSize(bytes: number) {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function displayName(deviceId: string, name: string, trustedDevices: ReturnType<typeof useAppContext>["trustedDevices"]) {
  return trustedDevices.find((device) => device.device_id === deviceId)?.alias || name;
}

export function RemoteWorkspaceView() {
  const {
    nearbyDevices,
    trustedDevices,
    selectedDeviceId,
    setSelectedDeviceId,
    setMode
  } = useAppContext();
  const trustedPeers = useMemo(
    () => nearbyDevices.filter((device) => device.trust_state === "Trusted"),
    [nearbyDevices]
  );
  const selectedPeer = trustedPeers.find((device) => device.id === selectedDeviceId) ?? null;
  const selectedPeerId = selectedPeer?.id ?? null;
  const [tab, setTab] = useState<WorkspaceTab>("files");
  const [directory, setDirectory] = useState<RemoteDirectory | null>(null);
  const [directoryPath, setDirectoryPath] = useState(".");
  const [selectedFile, setSelectedFile] = useState<RemoteTextFile | null>(null);
  const [draft, setDraft] = useState("");
  const [directoryLoading, setDirectoryLoading] = useState(false);
  const [fileLoading, setFileLoading] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const loadDirectory = useCallback(async (path: string) => {
    if (!selectedPeerId) return;
    setDirectoryLoading(true);
    setError(null);
    try {
      const result = await invokeCommand<RemoteDirectory>("remote_access_list_directory", {
        deviceId: selectedPeerId,
        path
      });
      setDirectory(result);
      setDirectoryPath(result.path);
      setSelectedFile(null);
      setDraft("");
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setDirectoryLoading(false);
    }
  }, [selectedPeerId]);

  useEffect(() => {
    if (!selectedPeerId) {
      setDirectory(null);
      setSelectedFile(null);
      return;
    }
    void loadDirectory(".");
  }, [loadDirectory, selectedPeerId]);

  const openEntry = async (entry: RemoteFileEntry) => {
    if (!selectedPeer) return;
    if (entry.is_directory) {
      await loadDirectory(entry.path);
      return;
    }
    setFileLoading(true);
    setError(null);
    try {
      const result = await invokeCommand<RemoteTextFile>("remote_access_read_file", {
        deviceId: selectedPeer.id,
        path: entry.path
      });
      setSelectedFile(result);
      setDraft(result.content);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setFileLoading(false);
    }
  };

  const saveFile = async () => {
    if (!selectedPeer || !selectedFile) return;
    setSaving(true);
    setError(null);
    try {
      const saved = await invokeCommand<RemoteTextFile>("remote_access_write_file", {
        deviceId: selectedPeer.id,
        path: selectedFile.path,
        content: draft
      });
      setSelectedFile(saved);
      setDraft(saved.content);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setSaving(false);
    }
  };

  const offlineTrustedCount = trustedDevices.filter(
    (device) => !nearbyDevices.some((nearby) => nearby.id === device.device_id)
  ).length;
  const sortedEntries = directory?.entries.slice().sort((left, right) => {
    if (left.is_directory !== right.is_directory) return left.is_directory ? -1 : 1;
    return left.name.localeCompare(right.name);
  }) ?? [];

  return (
    <section className="flex min-h-0 flex-1 flex-col">
      <header className="flex flex-wrap items-center justify-between gap-3 border-b border-separator-border px-5 py-3.5">
        <div className="flex min-w-0 items-center gap-3">
          <div className="min-w-0">
            <h1 className="text-title-3-semibold text-text-primary">远程工作区</h1>
            <p className="truncate text-caption-1-medium text-text-tertiary">
              {selectedPeer ? `${displayName(selectedPeer.id, selectedPeer.name, trustedDevices)} · ${selectedPeer.platform}` : "选择一台已配对的在线设备"}
            </p>
          </div>
          {selectedPeer && (
            <span className="inline-flex shrink-0 items-center gap-1 rounded-full bg-background-secondary-default px-2 py-1 text-caption-1-medium text-text-secondary">
              <RiShieldCheckLine className="size-3.5 text-status-lime-text" aria-hidden />
              已认证加密
            </span>
          )}
        </div>
        <div className="flex items-center gap-3">
          <Select
            aria-label="远程设备"
            size="sm"
            className="min-w-[190px]"
            selectedKey={selectedPeer?.id ?? null}
            onSelectionChange={(key) => {
              const next = String(key);
              setSelectedDeviceId(next);
              setDirectoryPath(".");
            }}
            isDisabled={trustedPeers.length === 0}
          >
            {trustedPeers.map((peer) => (
              <SelectItem key={peer.id} id={peer.id}>
                {displayName(peer.id, peer.name, trustedDevices)} · {peer.platform}
              </SelectItem>
            ))}
          </Select>
          <div className="inline-flex rounded-xl bg-background-secondary-default p-1" role="group" aria-label="工作区视图">
            <button
              type="button"
              aria-pressed={tab === "files"}
              onClick={() => setTab("files")}
              className={cx(
                "inline-flex h-8 items-center gap-1.5 rounded-lg px-2.5 text-caption-1-semibold transition-colors",
                tab === "files" ? "bg-background-primary-default text-text-primary shadow-xs" : "text-text-tertiary hover:text-text-primary"
              )}
            >
              <RiFolderLine className="size-4" aria-hidden />文件
            </button>
            <button
              type="button"
              aria-pressed={tab === "terminal"}
              onClick={() => setTab("terminal")}
              className={cx(
                "inline-flex h-8 items-center gap-1.5 rounded-lg px-2.5 text-caption-1-semibold transition-colors",
                tab === "terminal" ? "bg-background-primary-default text-text-primary shadow-xs" : "text-text-tertiary hover:text-text-primary"
              )}
            >
              <RiTerminalBoxLine className="size-4" aria-hidden />终端
            </button>
          </div>
        </div>
      </header>

      {error && (
        <div role="alert" className="mx-5 mt-3 flex items-start gap-2 rounded-xl border border-status-rose-text/30 bg-status-rose-background/30 px-3 py-2 text-body-2-regular text-status-rose-text">
          <RiErrorWarningLine className="mt-0.5 size-4 shrink-0" aria-hidden />
          <span className="min-w-0 break-words">{error}</span>
        </div>
      )}

      {!selectedPeer ? (
        <div className="flex min-h-0 flex-1 items-center justify-center p-6">
          <div className="max-w-md text-center">
            <RiTerminalBoxLine className="mx-auto mb-3 size-8 text-foreground-icon-tertiary" aria-hidden />
            <h2 className="text-title-3-semibold text-text-primary">
              {trustedPeers.length === 0 ? "没有可连接的可信设备" : "选择在线设备"}
            </h2>
            <p className="mt-1 text-body-2-regular text-text-tertiary">
              {trustedPeers.length === 0
                ? offlineTrustedCount > 0
                  ? `${offlineTrustedCount} 台已配对设备当前离线。请在目标电脑打开 NekoDrop。`
                  : "先在设备页完成配对，再从工作区连接。"
                : "选择目标设备后即可浏览远端目录或打开本机 shell。"}
            </p>
            <Button variant="secondary" size="small" className="mt-4" onClick={() => setMode("devices")}>
              管理设备
            </Button>
          </div>
        </div>
      ) : tab === "files" ? (
        <div className="flex min-h-0 flex-1 flex-col">
          <div className="flex min-h-12 flex-wrap items-center gap-2 border-b border-separator-border px-4 py-2">
            <IconButton
              aria-label="上级目录"
              title="上级目录"
              icon={RiArrowUpSLine}
              size="small"
              disabled={directoryPath === "." || directoryLoading}
              onClick={() => void loadDirectory(parentPath(directoryPath))}
            />
            <div className="min-w-0 flex-1 truncate rounded-lg bg-background-secondary-default px-3 py-1.5 font-mono text-caption-1-medium text-text-secondary" dir="ltr">
              {directoryPath}
            </div>
            <IconButton
              aria-label="刷新目录"
              title="刷新目录"
              icon={RiRefreshLine}
              size="small"
              disabled={directoryLoading}
              onClick={() => void loadDirectory(directoryPath)}
            />
          </div>
          <div className="grid min-h-0 flex-1 grid-cols-1 lg:grid-cols-[minmax(240px,0.8fr)_minmax(0,1.2fr)]">
            <div className="flex min-h-0 flex-col border-b border-separator-border lg:border-b-0 lg:border-e">
              <div className="grid grid-cols-[minmax(0,1fr)_90px] gap-3 border-b border-separator-border px-4 py-2 text-caption-1-semibold text-text-tertiary">
                <span>名称</span><span className="text-end">大小</span>
              </div>
              <div className="min-h-0 flex-1 overflow-y-auto p-1.5">
                {directoryLoading ? (
                  <p className="px-3 py-4 text-body-2-regular text-text-tertiary">正在读取目录…</p>
                ) : sortedEntries.length === 0 ? (
                  <p className="px-3 py-4 text-body-2-regular text-text-tertiary">此目录为空</p>
                ) : sortedEntries.map((entry) => (
                  <button
                    key={entry.path}
                    type="button"
                    onClick={() => void openEntry(entry)}
                    className={cx(
                      "grid w-full grid-cols-[minmax(0,1fr)_90px] items-center gap-3 rounded-lg px-2.5 py-2 text-start transition-colors hover:bg-background-secondary-hover",
                      "outline-none focus-visible:ring-2 focus-visible:ring-border-focus-ring",
                      selectedFile?.path === entry.path && "bg-background-secondary-default"
                    )}
                  >
                    <span className="flex min-w-0 items-center gap-2 text-body-2-medium text-text-primary">
                      {entry.is_directory ? <RiFolderLine className="size-4 shrink-0 text-accent-600" aria-hidden /> : <RiFileTextLine className="size-4 shrink-0 text-foreground-icon-tertiary" aria-hidden />}
                      <span className="truncate">{entry.name}</span>
                    </span>
                    <span className="text-end text-caption-1-medium text-text-tertiary">
                      {entry.is_directory ? "—" : formatSize(entry.size)}
                    </span>
                  </button>
                ))}
              </div>
            </div>
            <div className="flex min-h-0 flex-col">
              <div className="flex min-h-12 items-center justify-between gap-3 border-b border-separator-border px-4 py-2">
                <div className="min-w-0">
                  <div className="truncate text-body-2-medium text-text-primary">{selectedFile?.path ?? "文件预览"}</div>
                  <div className="text-caption-1-medium text-text-tertiary">
                    {selectedFile ? `${formatSize(selectedFile.size)} · UTF-8 文本` : "选择一个文本文件以查看或编辑"}
                  </div>
                </div>
                {selectedFile && (
                  <Button
                    variant="primary"
                    size="small"
                    leadingIcon={RiSave3Line}
                    disabled={saving || fileLoading || draft === selectedFile.content}
                    onClick={() => void saveFile()}
                  >
                    {saving ? "保存中" : "保存"}
                  </Button>
                )}
              </div>
              {fileLoading ? (
                <div className="flex flex-1 items-center justify-center text-body-2-regular text-text-tertiary">正在读取文件…</div>
              ) : selectedFile ? (
                <div className="min-h-0 flex-1 overflow-y-auto p-3">
                  <Textarea
                    aria-label={`编辑 ${selectedFile.path}`}
                    value={draft}
                    onChange={setDraft}
                    rows={16}
                    resize="vertical"
                    className="h-full"
                    fieldClassName="min-h-[320px] h-full rounded-lg bg-background-secondary-default p-3 font-mono"
                  />
                </div>
              ) : (
                <div className="flex flex-1 items-center justify-center p-5 text-center text-body-2-regular text-text-tertiary">
                  {directoryLoading ? "" : "文件内容会显示在这里"}
                </div>
              )}
            </div>
          </div>
        </div>
      ) : (
        <RemoteTerminalPanel
          deviceId={selectedPeer.id}
          cwd={directoryPath}
          onError={setError}
        />
      )}
    </section>
  );
}
