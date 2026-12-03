import React, { useEffect, useState } from "react";
import {
  RiShieldCheckLine,
  RiPlugLine,
  RiFileCopyLine,
  RiPlayCircleLine,
  RiShutDownLine,
  RiArrowRightSLine,
  RiInboxArchiveLine,
  RiArrowUpLine,
  RiFolderZipLine,
  RiLink,
  RiAddLine,
  RiFile3Line,
  RiFolder3Line,
  RiCloseLine,
  RiMacbookLine
} from "@remixicon/react";
import { Button } from "@/components/base/buttons/button";
import { IconButton } from "@/components/base/buttons/icon-button";
import { Avatar } from "@/components/base/avatar/avatar";
import { Chip } from "@/components/base/badges/chip";
import { Input } from "@/components/base/input/input";
import { Select, SelectItem } from "@/components/base/select/select";
import { TextareaBase } from "@/components/base/textarea/textarea";
import { ScrollFade, useScrollFade } from "@/components/foundations/scroll-fade/scroll-fade";
import { cx } from "@/utils/cx";
import { useAppContext } from "../context/AppContext";
import { TransferPanel } from "./TransferPanel";
import { formatBytes } from "../transferProgress";
import { invokeCommand, isTauriRuntime } from "../tauri";
import { copyTextToClipboard } from "../context/helpers";
import type { DeviceDto } from "../types";

const BUNDLE_TYPES = ["skill", "session", "workspace", "agent_profile", "config_snapshot"] as const;
const AVATAR_COLORS = ["blue", "lime", "pink", "neutral"] as const;

function avatarColorFor(name: string) {
  let hash = 0;
  for (let i = 0; i < name.length; i++) hash = (hash * 31 + name.charCodeAt(i)) >>> 0;
  return AVATAR_COLORS[hash % AVATAR_COLORS.length];
}

/**
 * 主页舞台（Muse 风格高信任审批流 + BoardUI 语义化卡片 + 底部统一发送组合框）。
 */
export function HomeView({ showDevices = true }: { showDevices?: boolean }) {
  const {
    nearbyDevices,
    selectedDevice,
    selectedPaths,
    manualPaths,
    pickFiles,
    pickFolders,
    removePath,
    clearQueue,
    plan,
    scanStatus,
    transfers,
    localBridgePendingActions,
    respondLocalBridgePendingAction,
    trustedDevices,
    receiveSession,
    startReceive,
    stopReceive,
    receiveStatus,
    setSelectedDeviceId,
    sendDroppedPathsTo,
    sendCurrentTransfer,
    setConnectionCode,
    connectionCode,
    createManualBundleForSend,
    chooseManualBundleSourceDir,
    manualBundleType,
    setManualBundleType,
    manualBundleDisplayName,
    setManualBundleDisplayName,
    manualBundleSourceApp,
    setManualBundleSourceApp,
    manualBundleSourcePath,
    setMode,
    dragActive,
    setToast,
    setError,
    busy
  } = useAppContext();

  const [text, setText] = useState("");
  const [codeOpen, setCodeOpen] = useState(false);
  const [bundleOpen, setBundleOpen] = useState(false);
  const [plusOpen, setPlusOpen] = useState(false);
  const streamFade = useScrollFade();

  // ⌘V 粘贴进文本框
  useEffect(() => {
    const onPaste = (event: ClipboardEvent) => {
      const pasted = event.clipboardData?.getData("text/plain");
      if (pasted && pasted.trim().length > 0) {
        setText((current) => (current.length === 0 ? pasted : current));
      }
    };
    window.addEventListener("paste", onPaste);
    return () => window.removeEventListener("paste", onPaste);
  }, []);

  const trustedIds = new Set(trustedDevices.map((device) => device.device_id));
  const aliasById = new Map(
    trustedDevices.filter((d) => d.alias).map((d) => [d.device_id, d.alias as string])
  );
  const rows = [
    ...nearbyDevices.map((device) => ({
      id: device.id,
      name: aliasById.get(device.id) ?? device.name,
      raw: device,
      online: true,
      sub: `${device.host} · ${device.platform}${trustedIds.has(device.id) ? " · 已配对" : ""}`
    })),
    ...trustedDevices
      .filter((device) => !nearbyDevices.some((nearby) => nearby.id === device.device_id))
      .map((device) => ({
        id: device.device_id,
        name: device.alias ?? device.device_name,
        raw: null,
        online: false,
        sub: "已配对 · 当前离线"
      }))
  ];

  const pickAndSend = async (device: DeviceDto) => {
    if (!isTauriRuntime()) {
      setToast("文件选择器仅在桌面端可用");
      return;
    }
    try {
      const paths = await invokeCommand<string[]>("select_send_files");
      if (paths.length === 0) return;
      await sendDroppedPathsTo(device, paths);
    } catch (error) {
      setError(String(error));
    }
  };

  const submitText = async () => {
    if (!text.trim() && selectedPaths.length === 0 && !manualPaths.trim()) return;
    await sendCurrentTransfer(text.trim() ? text : undefined);
    setText("");
  };

  const target = selectedDevice;
  const canSend =
    (text.trim().length > 0 || selectedPaths.length > 0 || manualPaths.trim().length > 0) &&
    (Boolean(target) || connectionCode.trim().length > 0);

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      {/* Main scrollable stage with BoardUI ScrollFade */}
      <div className="relative flex min-h-0 flex-1 flex-col">
        <div
          onScroll={streamFade.onScroll}
          className="flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto overscroll-contain px-6 py-5"
        >
          {/* Context Header */}
          <div className="flex items-center justify-between gap-3">
            <div className="min-w-0">
              <h1 className="truncate text-title-3-semibold text-text-primary">
                {target ? `与 ${aliasById.get(target.id) ?? target.name} 的传输流` : "传输动态"}
              </h1>
              <p className="text-body-2-regular text-text-secondary">
                {target
                  ? "已配对可信设备 · 端到端加密会话"
                  : "在左侧选择在线设备，或使用下方连接码发送"}
              </p>
            </div>
            <Chip variant="subtle" color="lime" className="gap-1">
              <RiShieldCheckLine className="size-3.5" aria-hidden />
              本地优先
            </Chip>
          </div>

          {/* Live Approvals & Progress Cards */}
          <TransferPanel section="activity" onClose={() => undefined} />

          {/* Local Bridge Pending Actions */}
          {localBridgePendingActions.map((action) => (
            <section
              key={`${action.client_id}:${action.request_id}:${action.action_kind}`}
              className="flex flex-col gap-3 rounded-3xl border border-accent-500/40 bg-background-secondary-default p-4"
            >
              <div className="flex items-center justify-between gap-2">
                <Chip variant="caption" color="purple" className="gap-1">
                  <RiPlugLine className="size-3.5" aria-hidden />
                  Local Bridge · 待处理
                </Chip>
                <span className="font-mono text-caption-1-medium text-text-tertiary">
                  {action.client_id}
                </span>
              </div>
              <div className="text-body-medium text-text-primary">
                {action.client_display_name} · {action.action_kind}
              </div>
              <div className="grid grid-cols-2 gap-2">
                <Button
                  variant="secondary"
                  size="small"
                  disabled={busy !== null}
                  onClick={() => void respondLocalBridgePendingAction(action, false)}
                >
                  拒绝
                </Button>
                <Button
                  variant="primary"
                  size="small"
                  disabled={busy !== null}
                  onClick={() => void respondLocalBridgePendingAction(action, true)}
                >
                  允许
                </Button>
              </div>
            </section>
          ))}

          {/* Receive Status & Connection Codes Card */}
          <section className="flex flex-col gap-3 rounded-2xl border border-border-button-default bg-background-secondary-default p-4">
            {receiveSession ? (
              <>
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-2">
                    <Chip variant="caption" color="lime">
                      收件开启
                    </Chip>
                    <span className="text-body-2-regular text-text-secondary">{receiveStatus}</span>
                  </div>
                  <Button
                    variant="secondary"
                    size="xs"
                    leadingIcon={RiShutDownLine}
                    onClick={() => void stopReceive()}
                  >
                    关闭收件
                  </Button>
                </div>

                <div className="grid gap-2 sm:grid-cols-2">
                  <button
                    type="button"
                    onClick={() =>
                      void copyTextToClipboard(receiveSession.connection_code)
                        .then(() => setToast("连接码已复制"))
                        .catch(() => setError("剪贴板不可用"))
                    }
                    title="点击复制局域网连接码"
                    className="flex flex-col gap-1 rounded-xl border border-border-button-default bg-background-primary-default p-3 text-start transition-colors hover:bg-background-primary-hover cursor-pointer"
                  >
                    <span className="flex items-center justify-between text-caption-1-medium text-text-tertiary">
                      <span>局域网直连码</span>
                      <RiFileCopyLine className="size-3.5" aria-hidden />
                    </span>
                    <code
                      dir="ltr"
                      className="truncate font-mono text-body-2-medium text-text-primary select-text"
                    >
                      {receiveSession.connection_code}
                    </code>
                  </button>

                  {receiveSession.irohConnectionCode && (
                    <button
                      type="button"
                      onClick={() =>
                        void copyTextToClipboard(receiveSession.irohConnectionCode ?? "")
                          .then(() => setToast("跨网连接码已复制"))
                          .catch(() => setError("剪贴板不可用"))
                      }
                      title="点击复制跨网连接码"
                      className="flex flex-col gap-1 rounded-xl border border-border-button-default bg-background-primary-default p-3 text-start transition-colors hover:bg-background-primary-hover cursor-pointer"
                    >
                      <span className="flex items-center justify-between text-caption-1-medium text-text-tertiary">
                        <span>跨网 iroh 连接码</span>
                        <RiFileCopyLine className="size-3.5" aria-hidden />
                      </span>
                      <code
                        dir="ltr"
                        className="truncate font-mono text-body-2-medium text-text-primary select-text"
                      >
                        {receiveSession.irohConnectionCode}
                      </code>
                    </button>
                  )}
                </div>
              </>
            ) : (
              <div className="flex items-center justify-between gap-4">
                <div className="min-w-0">
                  <div className="text-body-medium text-text-primary">接收文件</div>
                  <p className="mt-0.5 text-body-2-regular text-text-secondary">
                    打开后，同网设备可自动发现这台电脑，或把连接码发给对方直接传文件。
                  </p>
                </div>
                <Button
                  variant="primary"
                  size="small"
                  leadingIcon={RiPlayCircleLine}
                  disabled={busy === "receive"}
                  onClick={() => void startReceive({ silent: true })}
                >
                  打开收件
                </Button>
              </div>
            )}
          </section>

          {/* Nearby Devices (shown when sidebar is collapsed) */}
          {showDevices && (
            <section className="flex flex-col gap-2.5">
              <div className="text-caption-1-semibold text-text-tertiary">
                {dragActive ? "拖到设备上松手即发" : "附近的设备"}
              </div>
              {rows.length === 0 ? (
                <div className="flex flex-col gap-3 rounded-2xl border border-dashed border-border-button-default bg-background-secondary-default p-4">
                  <div className="text-body-medium text-text-primary">还没有发现设备</div>
                  <p className="text-body-2-regular text-text-secondary">
                    确认对方也打开了 NekoDrop 且在同一网络；或打开收件等对方主动发来，手里有对方连接码时也可以直接按码发送。
                  </p>
                  <div className="flex flex-wrap gap-2">
                    {!receiveSession && (
                      <Button
                        variant="primary"
                        size="small"
                        disabled={busy === "receive"}
                        onClick={() => void startReceive({ silent: true })}
                      >
                        打开收件
                      </Button>
                    )}
                    <Button variant="secondary" size="small" onClick={() => setCodeOpen(true)}>
                      通过连接码发送
                    </Button>
                  </div>
                </div>
              ) : (
                <div className="flex flex-col gap-2">
                  {rows.map((row) =>
                    row.raw ? (
                      <div
                        key={row.id}
                        data-device-drop-id={row.id}
                        className={cx(
                          "flex items-center gap-3 rounded-2xl border p-3 transition-colors",
                          dragActive
                            ? "border-accent-500 bg-accent-500/10"
                            : "border-border-button-default bg-background-secondary-default"
                        )}
                      >
                        <Avatar
                          size="md"
                          color={avatarColorFor(row.name)}
                          initials={row.name.slice(0, 1).toUpperCase()}
                        />
                        <div className="min-w-0 flex-1">
                          <div className="truncate text-body-medium text-text-primary">
                            {row.name}
                          </div>
                          <div className="truncate text-caption-1-medium text-text-secondary">
                            {row.sub}
                          </div>
                        </div>
                        <div className="flex items-center gap-2">
                          <Button
                            variant="secondary"
                            size="xs"
                            onClick={() => {
                              setSelectedDeviceId(row.id);
                              setMode("send");
                            }}
                          >
                            选为目标
                          </Button>
                          <Button
                            variant="primary"
                            size="xs"
                            onClick={() => void pickAndSend(row.raw as DeviceDto)}
                          >
                            发送文件…
                          </Button>
                        </div>
                      </div>
                    ) : (
                      <div
                        key={row.id}
                        className="flex items-center gap-3 rounded-2xl border border-border-button-default bg-background-secondary-default p-3 opacity-60"
                      >
                        <Avatar
                          size="md"
                          color="neutral"
                          initials={row.name.slice(0, 1).toUpperCase()}
                        />
                        <div className="min-w-0 flex-1">
                          <div className="truncate text-body-medium text-text-primary">
                            {row.name}
                          </div>
                          <div className="truncate text-caption-1-medium text-text-secondary">
                            {row.sub}
                          </div>
                        </div>
                      </div>
                    )
                  )}
                </div>
              )}
            </section>
          )}

          {/* Recent Transfers */}
          <section className="flex flex-col gap-2.5">
            <div className="flex items-center justify-between gap-2">
              <span className="text-caption-1-semibold text-text-tertiary">最近传输</span>
              <Button
                variant="ghost"
                size="xs"
                trailingIcon={RiArrowRightSLine}
                onClick={() => setMode("transfers")}
              >
                查看全部
              </Button>
            </div>

            {transfers.length === 0 ? (
              <div className="flex items-center gap-2 rounded-2xl border border-border-button-default bg-background-secondary-default px-4 py-3 text-body-2-regular text-text-tertiary">
                <RiInboxArchiveLine className="size-4" aria-hidden />
                <span>没有历史传输记录</span>
              </div>
            ) : (
              <div className="flex flex-col divide-y divide-separator-border overflow-hidden rounded-2xl border border-border-button-default bg-background-secondary-default">
                {transfers.slice(0, 5).map((item) => {
                  const statusColor =
                    item.status === "failed"
                      ? "rose"
                      : item.status === "completed" || item.status === "succeeded" || item.status === "done"
                        ? "lime"
                        : "neutral";
                  const statusText =
                    item.status === "completed" && item.direction === "send"
                      ? "已发送"
                      : item.status === "completed" ||
                          item.status === "succeeded" ||
                          item.status === "done"
                        ? "已完成"
                        : item.status === "failed"
                          ? "失败"
                          : item.status === "cancelled"
                            ? "已取消"
                            : item.status;
                  return (
                    <div key={item.id} className="flex items-center gap-3 px-3.5 py-2.5">
                      <span className="inline-flex size-7 shrink-0 items-center justify-center rounded-lg bg-background-tertiary-default text-foreground-icon-secondary">
                        {item.direction === "send" ? (
                          <RiArrowUpLine className="size-4" aria-hidden />
                        ) : (
                          <RiInboxArchiveLine className="size-4" aria-hidden />
                        )}
                      </span>
                      <div className="min-w-0 flex-1">
                        <div className="truncate text-body-2-medium text-text-primary">
                          {item.root_name}
                        </div>
                        <div className="truncate text-caption-1-medium text-text-tertiary">
                          {item.peer_name ?? "未知设备"} · {formatBytes(item.total_bytes)}
                        </div>
                      </div>
                      <Chip variant="caption" color={statusColor}>
                        {statusText}
                      </Chip>
                    </div>
                  );
                })}
              </div>
            )}
          </section>

          {/* Collapsible Bundle Builder & Connection Code Send */}
          <section className="flex flex-col gap-2">
            {bundleOpen ? (
              <div className="flex flex-col gap-3 rounded-2xl border border-border-button-default bg-background-secondary-default p-4">
                <div className="flex items-center justify-between">
                  <span className="text-body-medium text-text-primary">从目录打包发送（资料包）</span>
                  <Button variant="ghost" size="xs" onClick={() => setBundleOpen(false)}>
                    收起
                  </Button>
                </div>
                <div className="grid gap-2.5 sm:grid-cols-2">
                  <Input
                    label="资料包名称"
                    size="small"
                    placeholder="例如：项目技能包"
                    value={manualBundleDisplayName}
                    onChange={setManualBundleDisplayName}
                  />
                  <Select
                    label="资料包类型"
                    size="sm"
                    selectedKey={manualBundleType}
                    onSelectionChange={(key) => setManualBundleType(String(key))}
                  >
                    {BUNDLE_TYPES.map((type) => (
                      <SelectItem key={type} id={type}>
                        {type}
                      </SelectItem>
                    ))}
                  </Select>
                </div>
                <div className="flex flex-wrap items-end gap-2">
                  <Input
                    label="来源应用"
                    size="small"
                    placeholder="例如：Claude Code"
                    value={manualBundleSourceApp}
                    onChange={setManualBundleSourceApp}
                    className="min-w-[160px] flex-1"
                  />
                  <Button variant="secondary" size="small" onClick={() => void chooseManualBundleSourceDir()}>
                    {manualBundleSourcePath ? "已选择目录" : "选择目录"}
                  </Button>
                  <Button
                    variant="primary"
                    size="small"
                    disabled={!manualBundleSourcePath}
                    onClick={() => void createManualBundleForSend()}
                  >
                    创建并发送
                  </Button>
                </div>
              </div>
            ) : (
              <div className="flex flex-wrap gap-2">
                <Button
                  variant="ghost"
                  size="small"
                  leadingIcon={RiFolderZipLine}
                  onClick={() => setBundleOpen(true)}
                >
                  从目录打包发送（资料包）
                </Button>
                {!codeOpen && (
                  <Button
                    variant="ghost"
                    size="small"
                    leadingIcon={RiLink}
                    onClick={() => setCodeOpen(true)}
                  >
                    通过连接码发送
                  </Button>
                )}
              </div>
            )}

            {codeOpen && (
              <div className="flex flex-wrap items-center gap-2 rounded-2xl border border-border-button-default bg-background-secondary-default p-3">
                <Input
                  aria-label="对方连接码"
                  size="small"
                  placeholder="粘贴对方连接码（支持局域网与跨网码）"
                  value={connectionCode}
                  onChange={setConnectionCode}
                  className="min-w-[220px] flex-1"
                />
                <Button
                  variant="primary"
                  size="small"
                  disabled={connectionCode.trim().length === 0 || busy === "send"}
                  onClick={() => void sendCurrentTransfer()}
                >
                  按码发送…
                </Button>
                <Button variant="secondary" size="small" onClick={() => setCodeOpen(false)}>
                  收起
                </Button>
              </div>
            )}
          </section>
        </div>
        <ScrollFade progress={streamFade.progress} />
      </div>

      {/* Unified Bottom Muse-style Composer */}
      <div className="shrink-0 border-t border-separator-border bg-background-primary-default px-4 py-3">
        {(selectedPaths.length > 0 || manualPaths.trim()) && (
          <div className="mb-2.5 flex flex-wrap items-center gap-1.5">
            {selectedPaths.map((path) => (
              <span
                key={path}
                className="inline-flex items-center gap-1 rounded-lg border border-border-button-default bg-background-secondary-default ps-2 pe-1 py-1 text-caption-1-medium text-text-primary"
              >
                <RiFile3Line className="size-3.5 text-foreground-icon-tertiary" aria-hidden />
                <span className="max-w-[160px] truncate">{path.split(/[\\/]/).pop()}</span>
                <button
                  type="button"
                  aria-label="移除附件"
                  onClick={() => removePath(path)}
                  className="inline-flex size-4 items-center justify-center rounded text-foreground-icon-tertiary hover:bg-background-tertiary-default hover:text-foreground-icon-primary cursor-pointer"
                >
                  <RiCloseLine className="size-3" aria-hidden />
                </button>
              </span>
            ))}
            <Button variant="ghost" size="xs" onClick={clearQueue}>
              清空附件
            </Button>
            {scanStatus && (
              <span className="text-caption-1-medium text-text-tertiary">正在准备文件…</span>
            )}
            {plan && <span className="text-caption-1-medium text-text-tertiary">清单已准备</span>}
          </div>
        )}

        <div className="relative flex items-end gap-2 rounded-2xl border border-border-button-default bg-background-secondary-default p-2">
          {/* + Attachment menu */}
          <div className="relative">
            <IconButton
              aria-label="添加文件或选项"
              aria-expanded={plusOpen}
              icon={RiAddLine}
              size="small"
              onClick={() => setPlusOpen((v) => !v)}
            />
            {plusOpen && (
              <div className="absolute bottom-11 start-0 z-30 flex w-48 flex-col gap-1 rounded-2xl border border-border-button-default bg-background-primary-default p-1.5 shadow-dropdown">
                <Button
                  variant="ghost"
                  size="small"
                  leadingIcon={RiFile3Line}
                  onClick={() => {
                    setPlusOpen(false);
                    void pickFiles();
                  }}
                  className="w-full justify-start"
                >
                  选择文件
                </Button>
                <Button
                  variant="ghost"
                  size="small"
                  leadingIcon={RiFolder3Line}
                  onClick={() => {
                    setPlusOpen(false);
                    void pickFolders();
                  }}
                  className="w-full justify-start"
                >
                  选择文件夹
                </Button>
                <Button
                  variant="ghost"
                  size="small"
                  leadingIcon={RiFolderZipLine}
                  onClick={() => {
                    setPlusOpen(false);
                    setBundleOpen(true);
                  }}
                  className="w-full justify-start"
                >
                  创建资料包
                </Button>
                <Button
                  variant="ghost"
                  size="small"
                  leadingIcon={RiLink}
                  onClick={() => {
                    setPlusOpen(false);
                    setCodeOpen(true);
                  }}
                  className="w-full justify-start"
                >
                  通过连接码发送
                </Button>
              </div>
            )}
          </div>

          <Chip variant="caption" color={target ? "blue" : "neutral"} className="mb-1 shrink-0 gap-1">
            <RiMacbookLine className="size-3.5" aria-hidden />
            <span className="max-w-[110px] truncate">
              {target ? aliasById.get(target.id) ?? target.name : "未选目标"}
            </span>
          </Chip>

          <TextareaBase
            aria-label="发送文本消息"
            rows={1}
            autoResize
            maxRows={4}
            fieldClassName="flex-1 bg-transparent ring-0 p-1"
            value={text}
            onChange={(event) => setText(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) {
                event.preventDefault();
                void submitText();
              }
            }}
            placeholder={
              target
                ? "输入文本，⌘↩ 发送（也可拖文件到左侧设备行）"
                : "先选择目标设备，或点 + 通过连接码发送"
            }
          />

          <Button
            variant="primary"
            size="small"
            iconOnly
            leadingIcon={RiArrowUpLine}
            aria-label="发送文本"
            disabled={!canSend}
            onClick={() => void submitText()}
            title={target ? `发送至 ${target.name}（⌘↩）` : "先选目标"}
            className="mb-0.5 rounded-full"
          />
        </div>
      </div>
    </div>
  );
}
