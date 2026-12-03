import React from "react";
import {
  RiSendPlane2Line,
  RiMacbookLine,
  RiHistoryLine,
  RiSettings3Line,
  RiInboxArchiveLine,
  RiShieldCheckLine,
  RiUploadCloud2Line,
  RiSunLine,
  RiMoonLine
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
 * 左侧悬浮导航栏（BoardUI Sidebar 规范：260px 宽、rounded-3xl、语义化边框与阴影）。
 * 整合附近/已配对设备（支持直接拖放文件松手即发）与主导航。
 */
export function Rail({ inboxCount, onToggleInbox }: RailProps) {
  const {
    mode,
    setMode,
    appearance,
    setAppearance,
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
    { id: "transfers", icon: RiHistoryLine, label: "历史", activeMode: "transfers" as const },
    { id: "settings", icon: RiSettings3Line, label: "设置", activeMode: "settings" as const }
  ];

  return (
    <nav
      aria-label="主导航与设备"
      className="flex min-h-0 w-[260px] shrink-0 flex-col rounded-3xl border border-border-button-default bg-background-primary-default p-3 shadow-sidebar"
    >
      {/* Primary navigation */}
      <div className="flex flex-col gap-1">
        {items.map((item) => {
          const IconComp = item.icon;
          const active =
            item.activeMode === "send"
              ? mode !== "devices" && mode !== "transfers" && mode !== "settings"
              : mode === item.activeMode;
          return (
            <button
              key={item.id}
              type="button"
              onClick={() => setMode(item.activeMode)}
              className={cx(
                "flex w-full items-center gap-2.5 rounded-xl px-2.5 py-2 text-start transition-colors duration-150 cursor-pointer",
                "outline-none focus-visible:ring-2 focus-visible:ring-border-focus-ring",
                active
                  ? "bg-background-tertiary-default text-body-medium text-text-primary"
                  : "text-body-regular text-text-secondary hover:bg-background-secondary-hover hover:text-text-primary"
              )}
            >
              <IconComp
                className={cx(
                  "size-[18px] shrink-0",
                  active ? "text-foreground-icon-primary" : "text-foreground-icon-tertiary"
                )}
                aria-hidden
              />
              <span className="flex-1 truncate">{item.label}</span>
            </button>
          );
        })}
      </div>

      <div className="my-3 h-px bg-separator-border" />

      {/* Devices & channels */}
      <div className="mb-2 flex items-center justify-between px-2">
        <span className="text-caption-1-semibold text-text-tertiary">设备与通道</span>
        <Counter color={nearbyDevices.length > 0 ? "primary" : "neutral"}>
          {nearbyDevices.length} 在线
        </Counter>
      </div>

      <div className="relative flex min-h-0 flex-1 flex-col">
        <div
          onScroll={deviceFade.onScroll}
          className="flex min-h-0 flex-1 flex-col gap-1 overflow-y-auto overscroll-contain pe-0.5"
        >
          {rows.length === 0 ? (
            <div className="rounded-2xl border border-dashed border-border-button-default bg-background-secondary-default p-3 text-body-2-regular text-text-tertiary">
              尚未发现设备。打开对方的 NekoDrop，或通过连接码发送。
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
                    <div className="truncate text-body-medium text-text-primary">{row.name}</div>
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

      <div className="mt-2 flex items-center gap-1.5 rounded-xl bg-background-secondary-default px-2.5 py-2 text-caption-1-medium text-text-tertiary">
        <RiUploadCloud2Line className="size-3.5 shrink-0 text-foreground-icon-tertiary" aria-hidden />
        <span className="truncate">拖文件到已配对设备松手即发</span>
      </div>

      {/* Bottom utilities: inbox & theme */}
      <div className="mt-2 flex items-center gap-1.5 border-t border-separator-border pt-2">
        <button
          type="button"
          onClick={onToggleInbox}
          className={cx(
            "flex flex-1 items-center justify-between gap-2 rounded-xl px-2.5 py-2 text-body-2-medium text-text-secondary transition-colors hover:bg-background-secondary-hover hover:text-text-primary cursor-pointer",
            "outline-none focus-visible:ring-2 focus-visible:ring-border-focus-ring"
          )}
        >
          <span className="flex items-center gap-2">
            <RiInboxArchiveLine className="size-4 text-foreground-icon-tertiary" aria-hidden />
            <span>收件箱</span>
          </span>
          {inboxCount > 0 && <Counter color="primary">{inboxCount}</Counter>}
        </button>

        <button
          type="button"
          aria-label="切换主题"
          title={appearance === "dark" ? "切换至浅色" : "切换至深色"}
          onClick={() => setAppearance(appearance === "dark" ? "light" : "dark")}
          className="inline-flex size-8 shrink-0 items-center justify-center rounded-xl text-foreground-icon-secondary transition-colors hover:bg-background-secondary-hover hover:text-foreground-icon-primary cursor-pointer outline-none focus-visible:ring-2 focus-visible:ring-border-focus-ring"
        >
          {appearance === "dark" ? (
            <RiSunLine className="size-4" aria-hidden />
          ) : (
            <RiMoonLine className="size-4" aria-hidden />
          )}
        </button>
      </div>
    </nav>
  );
}
