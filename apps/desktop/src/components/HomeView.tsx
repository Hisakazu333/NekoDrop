import React, { useEffect, useState } from "react";
import {
  RiShieldCheckLine,
  RiPlugLine,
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
import type { DeviceDto } from "../types";

const BUNDLE_TYPES = ["skill", "session", "workspace", "agent_profile", "config_snapshot"] as const;
const AVATAR_COLORS = ["blue", "lime", "pink", "neutral"] as const;

function avatarColorFor(name: string) {
  let hash = 0;
  for (let i = 0; i < name.length; i++) hash = (hash * 31 + name.charCodeAt(i)) >>> 0;
  return AVATAR_COLORS[hash % AVATAR_COLORS.length];
}

/**
 * 中间主舞台（严格还原 Muse × Studio 交互原型）：
 * - 去掉冗余的收件大卡片（收件状态和连接码统一归口到顶栏「连接码」浮层）
 * - 去掉冗余的蓝色资料包/连接码大按钮（统一收进底部悬浮胶囊的「+」菜单）
 * - 聚焦：高信任审批卡片（配对/来件/Local Bridge）+ 实时收发进度卡（含三步协议确认）+ 简洁最近传输流
 * - 底部为 Muse 风格悬浮胶囊发送框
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
  const targetName = target ? aliasById.get(target.id) ?? target.name : null;
  const canSend =
    (text.trim().length > 0 || selectedPaths.length > 0 || manualPaths.trim().length > 0) &&
    (Boolean(target) || connectionCode.trim().length > 0);

  return (
    <div className="relative flex min-h-0 flex-1 flex-col">
      {/* Main scrollable Muse stream */}
      <div className="relative flex min-h-0 flex-1 flex-col">
        <div
          onScroll={streamFade.onScroll}
          className="mx-auto flex min-h-0 w-full max-w-[700px] flex-1 flex-col gap-4 overflow-y-auto overscroll-contain px-4 pb-28 pt-2"
        >
          {/* Context bar (matches prototype stage-context-bar) */}
          <div className="flex items-center justify-between gap-3 px-1">
            <div className="flex min-w-0 items-center gap-2">
              <h1 className="truncate text-body-medium text-text-secondary">
                {targetName ? `与 ${targetName} 的传输流` : "传输动态"}
              </h1>
              <Chip variant="caption" color="neutral" className="rounded-full px-2">
                {targetName ? "已认证加密 · XChaCha20" : "本地优先"}
              </Chip>
            </div>
            <span className="inline-flex shrink-0 items-center gap-1 text-caption-1-medium text-text-tertiary">
              <RiShieldCheckLine className="size-3.5 text-status-lime-text" aria-hidden />
              独立收发状态机
            </span>
          </div>

          {/* Live Approvals & Progress Cards (only shown when active, calm empty state otherwise) */}
          <TransferPanel section="activity" onClose={() => undefined} />

          {/* Local Bridge Pending Actions (Muse Approval Card) */}
          {localBridgePendingActions.map((action) => (
            <section
              key={`${action.client_id}:${action.request_id}:${action.action_kind}`}
              className="flex flex-col gap-3.5 rounded-3xl border border-border-button-hover bg-background-primary-default p-5 shadow-card"
            >
              <div className="flex items-center justify-between gap-2">
                <Chip variant="caption" color="blue" className="gap-1 rounded-full px-2.5">
                  <RiPlugLine className="size-3.5" aria-hidden />
                  待确认 · Local Bridge
                </Chip>
                <span className="font-mono text-caption-1-medium text-text-tertiary">
                  {action.client_id}
                </span>
              </div>
              <div className="text-headline-medium text-text-primary">
                {action.client_display_name} 请求执行「{action.action_kind}」
              </div>
              <div className="grid grid-cols-2 gap-2.5">
                <Button
                  variant="secondary"
                  size="medium"
                  disabled={busy !== null}
                  onClick={() => void respondLocalBridgePendingAction(action, false)}
                  className="rounded-full"
                >
                  拒绝
                </Button>
                <Button
                  variant="primary"
                  size="medium"
                  disabled={busy !== null}
                  onClick={() => void respondLocalBridgePendingAction(action, true)}
                  className="rounded-full"
                >
                  允许执行
                </Button>
              </div>
            </section>
          ))}

          {/* Nearby Devices (ONLY shown when left sidebar is collapsed) */}
          {showDevices && (
            <section className="flex flex-col gap-2">
              <div className="px-1 text-caption-1-semibold text-text-tertiary">
                {dragActive ? "拖到设备上松手即发" : "附近的设备"}
              </div>
              {rows.length === 0 ? (
                <div className="rounded-2xl border border-dashed border-border-button-default bg-background-primary-default p-4 text-body-2-regular text-text-secondary">
                  还没有发现设备。确认对方也打开了 NekoDrop，或点底部 + 通过连接码发送。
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
                            : "border-border-button-default bg-background-primary-default"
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
                        className="flex items-center gap-3 rounded-2xl border border-border-button-default bg-background-primary-default p-3 opacity-60"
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

          {/* On-demand inline panels opened from the + menu */}
          {bundleOpen && (
            <section className="flex flex-col gap-3 rounded-3xl border border-border-button-default bg-background-primary-default p-4 shadow-card">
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
            </section>
          )}

          {codeOpen && (
            <section className="flex flex-wrap items-center gap-2 rounded-2xl border border-border-button-default bg-background-primary-default p-3 shadow-card">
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
            </section>
          )}

          {/* Compact Recent Transfers */}
          {transfers.length > 0 && (
            <section className="flex flex-col gap-2">
              <div className="flex items-center justify-between px-1">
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

              <div className="flex flex-col divide-y divide-separator-border overflow-hidden rounded-2xl border border-border-button-default bg-background-primary-default">
                {transfers.slice(0, 5).map((item) => {
                  const statusColor =
                    item.status === "failed"
                      ? "rose"
                      : item.status === "completed" ||
                          item.status === "succeeded" ||
                          item.status === "done"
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
                      <span className="inline-flex size-7 shrink-0 items-center justify-center rounded-lg bg-background-secondary-default text-foreground-icon-secondary">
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
            </section>
          )}
        </div>
        <ScrollFade progress={streamFade.progress} />
      </div>

      {/* Floating Muse Bottom Composer Pill */}
      <div className="pointer-events-none absolute inset-x-0 bottom-3 z-20 flex flex-col items-center gap-2 px-4">
        {(selectedPaths.length > 0 || manualPaths.trim()) && (
          <div className="pointer-events-auto flex w-full max-w-[672px] flex-wrap items-center gap-1.5 rounded-2xl border border-border-button-default bg-background-primary-default px-3 py-2 shadow-card">
            {selectedPaths.map((path) => (
              <span
                key={path}
                className="inline-flex items-center gap-1 rounded-full border border-border-button-default bg-background-secondary-default ps-2.5 pe-1.5 py-0.5 text-caption-1-medium text-text-primary"
              >
                <RiFile3Line className="size-3.5 text-foreground-icon-tertiary" aria-hidden />
                <span className="max-w-[160px] truncate">{path.split(/[\\/]/).pop()}</span>
                <button
                  type="button"
                  aria-label="移除附件"
                  onClick={() => removePath(path)}
                  className="inline-flex size-4 items-center justify-center rounded-full text-foreground-icon-tertiary hover:bg-background-tertiary-default hover:text-foreground-icon-primary cursor-pointer"
                >
                  <RiCloseLine className="size-3" aria-hidden />
                </button>
              </span>
            ))}
            <Button variant="ghost" size="xs" onClick={clearQueue}>
              清空
            </Button>
            {scanStatus && (
              <span className="text-caption-1-medium text-text-tertiary">准备中…</span>
            )}
            {plan && <span className="text-caption-1-medium text-text-tertiary">清单就绪</span>}
          </div>
        )}

        <div className="pointer-events-auto relative flex w-full max-w-[672px] items-center gap-2 rounded-full border border-border-button-hover bg-background-primary-default py-1.5 ps-2 pe-1.5 shadow-dropdown">
          {/* + Action Popover */}
          <div className="relative">
            <IconButton
              aria-label="添加文件、资料包或连接码"
              aria-expanded={plusOpen}
              icon={RiAddLine}
              size="small"
              onClick={() => setPlusOpen((v) => !v)}
              className="rounded-full"
            />
            {plusOpen && (
              <div className="absolute bottom-12 start-0 z-40 flex w-56 flex-col gap-1 rounded-2xl border border-border-button-default bg-background-primary-default p-1.5 shadow-dropdown">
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
                  从目录打包资料包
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

          <TextareaBase
            aria-label="发送文本消息"
            rows={1}
            autoResize
            maxRows={3}
            fieldClassName="flex-1 bg-transparent ring-0 py-1 px-1"
            value={text}
            onChange={(event) => setText(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) {
                event.preventDefault();
                void submitText();
              }
            }}
            placeholder={
              targetName
                ? `输入文本 ⌘↩ 直发至 ${targetName}，或点 + 选文件…`
                : "输入文本，或点 + 选择文件 / 资料包 / 连接码…"
            }
          />

          <Chip
            variant="caption"
            color={targetName ? "blue" : "neutral"}
            className="shrink-0 gap-1 rounded-full px-2.5"
          >
            <RiMacbookLine className="size-3.5" aria-hidden />
            <span className="max-w-[110px] truncate">{targetName ?? "未选目标"}</span>
          </Chip>

          <Button
            variant="primary"
            size="small"
            iconOnly
            leadingIcon={RiArrowUpLine}
            aria-label="发送文本"
            disabled={!canSend}
            onClick={() => void submitText()}
            title={targetName ? `发送至 ${targetName}（⌘↩）` : "先选目标"}
            className="rounded-full"
          />
        </div>
      </div>
    </div>
  );
}
