import React from "react";
import {
  RiSendPlane2Line,
  RiMacbookLine,
  RiHistoryLine,
  RiTerminalBoxLine,
  RiSettings3Line,
  RiInboxArchiveLine,
  RiShieldCheckLine,
  RiUploadCloud2Line
} from "@remixicon/react";
import { Avatar } from "@/components/base/avatar/avatar";
import { Counter } from "@/components/base/badges/counter";
import { ScrollFade, useScrollFade } from "@/components/foundations/scroll-fade/scroll-fade";
import { cx } from "@/utils/cx";
import { useAppContext } from "../context/AppContext";

interface RailProps {
  inboxCount: number;
  onToggleInbox: () => void;
}

const AVATAR_COLORS = ["blue", "lime", "pink", "neutral"] as const;

function avatarColorFor(name: string) {
  let hash = 0;
  for (let i = 0; i < name.length; i++) hash = (hash * 31 + name.charCodeAt(i)) >>> 0;
  return AVATAR_COLORS[hash % AVATAR_COLORS.length];
}

/**
 * 左侧悬浮设备栏（严格还原 Muse × Studio 原型结构）：
 * ① 顶部直接展示「设备与通道」（文件传输核心目标置顶，支持拖文件松手即发）
 * ② 虚线拖放提示条 + 收件箱入口（有待处理时带角标）
 * ③ 底部为 4 键 Muse Dock 导航（动态 / 设备 / 历史 / 设置），不重复放主题开关
 */
export function Rail({ inboxCount, onToggleInbox }: RailProps) {
  const {
    mode,
    setMode,
    nearbyDevices,
    trustedDevices,
    selectedDeviceId,
    setSelectedDeviceId,
    setConnectionCode,
    setConnectionCodeOpen,
    dragActive
  } = useAppContext();
  const deviceFade = useScrollFade();

  const aliases = new Map(
    trustedDevices.map((device) => [device.device_id, device.alias ?? device.device_name])
  );
  const rows = [
    ...nearbyDevices.map((device) => ({
      id: device.id,
      name: aliases.get(device.id) ?? device.name,
      sub: `${device.platform} · ${device.trust_state === "Trusted" ? "已配对" : "未配对"}`,
      online: true,
      trusted: device.trust_state === "Trusted"
    })),
    ...trustedDevices
      .filter((device) => !nearbyDevices.some((nearby) => nearby.id === device.device_id))
      .map((device) => ({
        id: device.device_id,
        name: device.alias ?? device.device_name,
        sub: "已配对 · 当前离线",
        online: false,
        trusted: true
      }))
  ];

  const items = [
    { id: "home", icon: RiSendPlane2Line, label: "传输动态", activeMode: "send" as const },
    { id: "devices", icon: RiMacbookLine, label: "设备", activeMode: "devices" as const },
    { id: "remote", icon: RiTerminalBoxLine, label: "工作区", activeMode: "remote" as const },
    { id: "transfers", icon: RiHistoryLine, label: "历史", activeMode: "transfers" as const },
    { id: "settings", icon: RiSettings3Line, label: "设置", activeMode: "settings" as const }
  ];

  return (
    <nav
      aria-label="设备与主导航"
      className="flex min-h-0 w-[248px] shrink-0 flex-col gap-2.5 rounded-3xl border border-border-button-default bg-background-primary-default p-3 shadow-sidebar"
    >
      {/* Top: Devices & Channels header */}
      <div className="flex items-center justify-between px-1.5 pt-0.5">
        <span className="text-caption-1-semibold tracking-wide text-text-tertiary">设备与通道</span>
        <Counter color={nearbyDevices.length > 0 ? "primary" : "neutral"}>
          {nearbyDevices.length} 在线
        </Counter>
      </div>

      {/* Main area: Device list (front & center for drop-to-send) */}
      <div className="relative flex min-h-0 flex-1 flex-col">
        <div
          onScroll={deviceFade.onScroll}
          className="flex min-h-0 flex-1 flex-col gap-1 overflow-y-auto overscroll-contain pe-0.5"
        >
          {rows.length === 0 ? (
            <div className="rounded-2xl border border-dashed border-border-button-default bg-background-secondary-default p-3 text-body-2-regular text-text-tertiary">
              尚未发现设备。打开对方的 NekoDrop，或点底部 + 通过连接码发送。
            </div>
          ) : (
            rows.map((row) => {
              const selected = selectedDeviceId === row.id;
              const droppable = row.online && row.trusted;
              return (
                <button
                  key={row.id}
                  type="button"
                  data-device-drop-id={droppable ? row.id : undefined}
                  onClick={() => {
                    if (droppable) {
                      setSelectedDeviceId(row.id);
                      setConnectionCode("");
                      setConnectionCodeOpen(false);
                      setMode("send");
                    } else {
                      setMode("devices");
                    }
                  }}
                  className={cx(
                    "group flex w-full items-center gap-2.5 rounded-2xl border p-2 text-start transition-colors duration-150 cursor-pointer",
                    "outline-none focus-visible:ring-2 focus-visible:ring-border-focus-ring",
                    selected
                      ? "border-accent-500/40 bg-background-tertiary-default"
                      : "border-transparent hover:bg-background-secondary-hover",
                    !row.online && "opacity-60",
                    dragActive && droppable && "border-accent-500 bg-accent-500/10"
                  )}
                >
                  <div className="relative shrink-0">
                    <Avatar
                      size="md"
                      color={row.online ? avatarColorFor(row.name) : "neutral"}
                      initials={row.name.slice(0, 1).toUpperCase()}
                    />
                    <span
                      aria-hidden="true"
                      className={cx(
                        "absolute -bottom-0.5 -end-0.5 size-2.5 rounded-full ring-2 ring-background-primary-default",
                        row.online ? "bg-status-lime-text" : "bg-foreground-icon-quaternary"
                      )}
                    />
                  </div>
                  <div className="min-w-0 flex-1">
                    <div className="truncate text-body-2-medium text-text-primary">{row.name}</div>
                    <div className="truncate text-caption-1-medium text-text-tertiary">
                      {row.sub}
                    </div>
                  </div>
                  {row.trusted && (
                    <RiShieldCheckLine
                      className="size-4 shrink-0 text-status-lime-text"
                      aria-label="已配对可信设备"
                    />
                  )}
                </button>
              );
            })
          )}
        </div>
        <ScrollFade progress={deviceFade.progress} />
      </div>

      {/* Dashed drop hint */}
      <div className="flex items-center justify-center gap-1.5 rounded-xl border border-dashed border-border-button-default bg-background-secondary-default px-2.5 py-2 text-caption-1-medium text-text-tertiary">
        <RiUploadCloud2Line className="size-3.5 shrink-0" aria-hidden />
        <span className="truncate">拖文件到设备行松手即发</span>
      </div>

      {/* Inbox quick button (only prominent when needed, clean row) */}
      <button
        type="button"
        onClick={onToggleInbox}
        className={cx(
          "flex w-full items-center justify-between gap-2 rounded-xl border border-border-button-default bg-background-secondary-default px-3 py-2 text-body-2-medium text-text-secondary transition-colors hover:bg-background-secondary-hover hover:text-text-primary cursor-pointer",
          "outline-none focus-visible:ring-2 focus-visible:ring-border-focus-ring"
        )}
      >
        <span className="flex items-center gap-2">
          <RiInboxArchiveLine className="size-4 text-foreground-icon-tertiary" aria-hidden />
          <span>收件箱</span>
        </span>
        {inboxCount > 0 ? (
          <Counter color="primary">{inboxCount}</Counter>
        ) : (
          <span className="text-caption-1-medium text-text-tertiary">空</span>
        )}
      </button>

      {/* Bottom: Muse 4-icon Dock */}
      <div className="grid grid-cols-5 gap-1 rounded-2xl bg-background-secondary-default p-1">
        {items.map((item) => {
          const IconComp = item.icon;
          const active =
            item.activeMode === "send"
              ? mode !== "devices" && mode !== "remote" && mode !== "transfers" && mode !== "settings"
              : mode === item.activeMode;
          return (
            <button
              key={item.id}
              type="button"
              aria-label={item.label}
              title={item.label}
              onClick={() => setMode(item.activeMode)}
              className={cx(
                "flex flex-col items-center justify-center gap-0.5 rounded-xl py-1.5 transition-all duration-150 cursor-pointer",
                "outline-none focus-visible:ring-2 focus-visible:ring-border-focus-ring",
                active
                  ? "bg-background-primary-default text-text-primary shadow-2xs"
                  : "text-text-tertiary hover:text-text-primary"
              )}
            >
              <IconComp className="size-4" aria-hidden />
              <span className="text-[10px] font-medium leading-3">{item.label}</span>
            </button>
          );
        })}
      </div>
    </nav>
  );
}
