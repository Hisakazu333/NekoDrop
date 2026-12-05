import React, { useState } from "react";
import {
  RiSidebarFoldLine,
  RiSidebarUnfoldLine,
  RiLayoutRight2Line,
  RiLink,
  RiSunLine,
  RiMoonLine,
  RiFileCopyLine,
  RiSparkling2Fill,
  RiShutDownLine,
  RiPlayCircleLine
} from "@remixicon/react";
import { Button } from "@/components/base/buttons/button";
import { IconButton } from "@/components/base/buttons/icon-button";
import { CloseButton } from "@/components/base/buttons/close-button";
import { Chip } from "@/components/base/badges/chip";
import { cx } from "@/utils/cx";
import { useAppContext } from "../context/AppContext";
import { copyTextToClipboard } from "../context/helpers";

interface Props {
  sidebarOpen: boolean;
  panelOpen: boolean;
  showPanelToggle: boolean;
  inboxCount: number;
  onToggleSidebar: () => void;
  onTogglePanel: () => void;
  onOpenInbox: () => void;
}

/**
 * 顶部悬浮工具栏：
 * - 左侧预留 macOS 红黄绿交通灯安全区（ps-[84px]），绝不遮挡按钮与标题
 * - 居中为 Muse 风格本机状态胶囊（待确认 / 收件箱 / 就绪）
 * - 右侧聚合「连接码浮层 + 主题切换 + 右侧控制中心开关」
 */
export function StudioHeader({
  sidebarOpen,
  panelOpen,
  showPanelToggle,
  inboxCount,
  onToggleSidebar,
  onTogglePanel,
  onOpenInbox
}: Props) {
  const {
    snapshot,
    receiveSession,
    startReceive,
    stopReceive,
    appearance,
    setAppearance,
    pendingReceiveOffer,
    pendingPairingRequest,
    setMode,
    setToast,
    setError,
    busy
  } = useAppContext();
  const [codesOpen, setCodesOpen] = useState(false);
  const pending = Number(Boolean(pendingReceiveOffer)) + Number(Boolean(pendingPairingRequest));

  async function copy(code: string) {
    try {
      await copyTextToClipboard(code);
      setToast("连接码已复制");
      setCodesOpen(false);
    } catch {
      setError("剪贴板不可用");
    }
  }

  return (
    <header className="tauri-drag-region relative z-20 grid h-[56px] shrink-0 grid-cols-[1fr_auto_1fr] items-center gap-3 ps-[84px] pe-3.5">
      {/* Left: sidebar toggle + brand & compact live status (safe from macOS traffic lights) */}
      <div className="tauri-no-drag flex min-w-0 items-center gap-2.5">
        <IconButton
          aria-label="切换设备栏"
          aria-expanded={sidebarOpen}
          icon={sidebarOpen ? RiSidebarFoldLine : RiSidebarUnfoldLine}
          onClick={onToggleSidebar}
          size="small"
          title="切换设备栏"
          className="rounded-full"
        />
        <div className="flex min-w-0 flex-col leading-tight">
          <span className="truncate text-body-medium text-text-primary">NekoDrop</span>
          <span className="flex items-center gap-1.5 truncate text-caption-1-medium text-text-secondary">
            <span
              aria-hidden="true"
              className={cx(
                "size-1.5 shrink-0 rounded-full",
                receiveSession ? "bg-status-lime-text" : "bg-foreground-icon-quaternary"
              )}
            />
            <span className="truncate">
              {receiveSession
                ? receiveSession.irohConnectionCode
                  ? "收件已开启 · LAN + iroh"
                  : "收件已开启 · 局域网"
                : "收件未开启"}
            </span>
          </span>
        </div>
      </div>

      {/* Center: Muse Presence Pill */}
      <button
        type="button"
        onClick={() => {
          setMode("send");
          if (!pending && inboxCount) onOpenInbox();
        }}
        title="点击返回传输动态"
        className={cx(
          "tauri-no-drag inline-flex items-center gap-2 rounded-full border border-border-button-default bg-background-primary-default ps-1.5 pe-2.5 py-1 shadow-xs",
          "transition-colors duration-150 hover:bg-background-primary-hover hover:border-border-button-hover",
          "outline-none focus-visible:ring-2 focus-visible:ring-border-focus-ring cursor-pointer"
        )}
      >
        <span className="inline-flex size-6 items-center justify-center rounded-full bg-accent-500/15 text-accent-500">
          <RiSparkling2Fill className="size-3.5" aria-hidden />
        </span>
        <span className="max-w-[160px] truncate text-body-2-medium text-text-primary">
          {snapshot?.device_name ?? "这台电脑"}
        </span>
        <Chip
          variant="caption"
          color={pending > 0 ? "orange" : inboxCount > 0 ? "blue" : "lime"}
          className="rounded-full px-2 py-0.5"
        >
          {pending > 0 ? `待确认 · ${pending}` : inboxCount > 0 ? `收件箱 · ${inboxCount}` : "就绪"}
        </Chip>
      </button>

      {/* Right: grouped connection code & theme pill + inspector toggle */}
      <div className="tauri-no-drag flex items-center justify-end gap-2">
        <div className="inline-flex items-center gap-1 rounded-full border border-border-button-default bg-background-primary-default p-0.5 shadow-xs">
          <Button
            variant={codesOpen ? "secondary" : "ghost"}
            size="xs"
            leadingIcon={RiLink}
            aria-expanded={codesOpen}
            onClick={() => setCodesOpen((v) => !v)}
            className="h-7 rounded-full px-2.5"
          >
            连接码
          </Button>
          <Button
            variant="ghost"
            size="xs"
            leadingIcon={appearance === "dark" ? RiSunLine : RiMoonLine}
            onClick={() => setAppearance(appearance === "dark" ? "light" : "dark")}
            title={appearance === "dark" ? "切换至浅色模式" : "切换至深色模式"}
            className="h-7 rounded-full px-2.5"
          >
            {appearance === "dark" ? "浅色" : "深色"}
          </Button>
        </div>

        {showPanelToggle && (
          <IconButton
            aria-label="切换控制中心"
            aria-expanded={panelOpen}
            icon={RiLayoutRight2Line}
            onClick={onTogglePanel}
            size="small"
            title="切换控制中心"
            className="rounded-full"
          />
        )}
      </div>

      {/* Connection Code Popover (sole home for receive codes & toggle) */}
      {codesOpen && (
        <section
          aria-label="收件连接码"
          className="tauri-no-drag absolute end-3.5 top-14 z-40 flex w-[340px] flex-col gap-3 rounded-2xl border border-border-button-default bg-background-primary-default p-4 shadow-dropdown"
        >
          <div className="flex items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <strong className="text-body-medium text-text-primary">本机收件连接码</strong>
              <Chip variant="caption" color={receiveSession ? "lime" : "neutral"}>
                {receiveSession ? "监听中" : "已关闭"}
              </Chip>
            </div>
            <CloseButton aria-label="关闭连接码" onClick={() => setCodesOpen(false)} />
          </div>

          {receiveSession ? (
            <div className="flex flex-col gap-2">
              <button
                type="button"
                onClick={() => void copy(receiveSession.connection_code)}
                className="flex flex-col gap-1 rounded-xl border border-border-button-default bg-background-secondary-default p-2.5 text-start transition-colors hover:bg-background-secondary-hover cursor-pointer"
              >
                <span className="flex items-center justify-between text-caption-1-medium text-text-secondary">
                  <span>局域网直连 (TCP)</span>
                  <span className="inline-flex items-center gap-1 text-accent-500">
                    <RiFileCopyLine className="size-3.5" aria-hidden /> 复制
                  </span>
                </span>
                <code
                  dir="ltr"
                  className="truncate font-mono text-caption-1-medium text-text-primary select-text"
                >
                  {receiveSession.connection_code}
                </code>
              </button>

              {receiveSession.irohConnectionCode && (
                <button
                  type="button"
                  onClick={() => void copy(receiveSession.irohConnectionCode ?? "")}
                  className="flex flex-col gap-1 rounded-xl border border-border-button-default bg-background-secondary-default p-2.5 text-start transition-colors hover:bg-background-secondary-hover cursor-pointer"
                >
                  <span className="flex items-center justify-between text-caption-1-medium text-text-secondary">
                    <span>跨网穿透 (iroh QUIC)</span>
                    <span className="inline-flex items-center gap-1 text-accent-500">
                      <RiFileCopyLine className="size-3.5" aria-hidden /> 复制
                    </span>
                  </span>
                  <code
                    dir="ltr"
                    className="truncate font-mono text-caption-1-medium text-text-primary select-text"
                  >
                    {receiveSession.irohConnectionCode}
                  </code>
                </button>
              )}

              <Button
                variant="secondary"
                size="small"
                leadingIcon={RiShutDownLine}
                disabled={busy !== null}
                onClick={() => void stopReceive()}
                className="w-full"
              >
                关闭收件
              </Button>
            </div>
          ) : (
            <div className="flex flex-col gap-3">
              <p className="text-body-2-regular text-text-secondary">
                开启收件后会自动生成局域网与跨网连接码，供其他设备直连发送。
              </p>
              <Button
                variant="primary"
                size="small"
                leadingIcon={RiPlayCircleLine}
                disabled={busy !== null}
                onClick={() => void startReceive()}
                className="w-full"
              >
                打开收件
              </Button>
            </div>
          )}
        </section>
      )}
    </header>
  );
}
