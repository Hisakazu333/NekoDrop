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
  RiRadioButtonLine,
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
  inboxCount: number;
  onToggleSidebar: () => void;
  onTogglePanel: () => void;
  onOpenInbox: () => void;
}

export function StudioHeader({
  sidebarOpen,
  panelOpen,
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
    } catch {
      setError("剪贴板不可用");
    }
  }

  return (
    <header className="tauri-drag-region relative z-20 flex h-14 shrink-0 items-center justify-between gap-3 px-3">
      {/* Left: sidebar toggle + brand & live receive status */}
      <div className="tauri-no-drag flex min-w-0 items-center gap-2.5">
        <IconButton
          aria-label="切换设备栏"
          aria-expanded={sidebarOpen}
          icon={sidebarOpen ? RiSidebarFoldLine : RiSidebarUnfoldLine}
          onClick={onToggleSidebar}
          size="small"
          title="切换设备栏"
        />
        <div className="flex min-w-0 flex-col">
          <div className="flex items-center gap-1.5">
            <span className="text-body-medium text-text-primary">NekoDrop</span>
            <Chip variant="caption" color={receiveSession ? "lime" : "neutral"}>
              {receiveSession
                ? receiveSession.irohConnectionCode
                  ? "LAN + iroh"
                  : "局域网收件"
                : "收件关闭"}
            </Chip>
          </div>
          <span className="truncate text-caption-1-medium text-text-tertiary">
            {receiveSession ? "加密收件通道已就绪" : "打开收件后可自动发现或扫码接收"}
          </span>
        </div>
      </div>

      {/* Center: Muse-style calm presence pill */}
      <button
        type="button"
        onClick={() => {
          setMode("send");
          if (!pending && inboxCount) onOpenInbox();
        }}
        title="返回传输动态"
        className={cx(
          "tauri-no-drag group inline-flex items-center gap-2 rounded-full border border-border-button-default bg-background-primary-default ps-2 pe-2.5 py-1 shadow-xs",
          "transition-colors duration-150 hover:bg-background-primary-hover hover:border-border-button-hover",
          "outline-none focus-visible:ring-2 focus-visible:ring-border-focus-ring cursor-pointer"
        )}
      >
        <span className="inline-flex size-6 items-center justify-center rounded-full bg-accent-500/15 text-accent-500">
          <RiSparkling2Fill className="size-3.5" aria-hidden />
        </span>
        <span className="max-w-[160px] truncate text-body-medium text-text-primary">
          {snapshot?.device_name ?? "这台电脑"}
        </span>
        <Chip
          variant="caption"
          color={pending > 0 ? "orange" : inboxCount > 0 ? "blue" : "soft"}
          className="rounded-full px-2 py-0.5"
        >
          {pending > 0 ? `待确认 · ${pending}` : inboxCount > 0 ? `收件箱 · ${inboxCount}` : "本机就绪"}
        </Chip>
      </button>

      {/* Right: connection code popover, theme toggle, inspector toggle */}
      <div className="tauri-no-drag flex items-center gap-2">
        <Button
          variant="secondary"
          size="small"
          leadingIcon={RiLink}
          aria-expanded={codesOpen}
          onClick={() => setCodesOpen((v) => !v)}
        >
          连接码
        </Button>

        <Button
          variant="secondary"
          size="small"
          leadingIcon={appearance === "dark" ? RiSunLine : RiMoonLine}
          onClick={() => setAppearance(appearance === "dark" ? "light" : "dark")}
          title={appearance === "dark" ? "切换至浅色模式" : "切换至深色模式"}
        >
          {appearance === "dark" ? "浅色" : "深色"}
        </Button>

        <IconButton
          aria-label="切换控制中心"
          aria-expanded={panelOpen}
          icon={RiLayoutRight2Line}
          onClick={onTogglePanel}
          size="small"
          title="切换控制中心"
        />
      </div>

      {/* Connection code popover */}
      {codesOpen && (
        <section
          aria-label="收件连接码"
          className="tauri-no-drag absolute end-3 top-13 z-40 flex w-[320px] flex-col gap-3 rounded-2xl border border-border-button-default bg-background-primary-default p-4 shadow-dropdown"
        >
          <div className="flex items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <RiRadioButtonLine
                className={cx(
                  "size-4",
                  receiveSession ? "text-status-lime-text" : "text-foreground-icon-tertiary"
                )}
                aria-hidden
              />
              <strong className="text-body-medium text-text-primary">本机收件连接码</strong>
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
                  <span>局域网直连</span>
                  <RiFileCopyLine className="size-3.5 text-foreground-icon-tertiary" aria-hidden />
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
                  onClick={() => void copy(receiveSession.irohConnectionCode ?? "")}
                  className="flex flex-col gap-1 rounded-xl border border-border-button-default bg-background-secondary-default p-2.5 text-start transition-colors hover:bg-background-secondary-hover cursor-pointer"
                >
                  <span className="flex items-center justify-between text-caption-1-medium text-text-secondary">
                    <span>跨网 iroh</span>
                    <RiFileCopyLine className="size-3.5 text-foreground-icon-tertiary" aria-hidden />
                  </span>
                  <code
                    dir="ltr"
                    className="truncate font-mono text-body-2-medium text-text-primary select-text"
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
                开启收件后会自动生成本机连接码，其他设备可通过局域网或跨网码发送文件。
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
