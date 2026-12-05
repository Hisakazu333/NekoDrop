import { useEffect, useRef, useState } from "react";
import {
  RiApps2Line, RiArrowDownSLine, RiFileCopyLine, RiInbox2Line, RiLayoutRightLine,
  RiMoonClearLine, RiSendPlaneLine, RiSettings3Line, RiSunLine
} from "@remixicon/react";
import { useAppContext } from "../context/AppContext";
import { copyTextToClipboard, portFromBindAddr } from "../context/helpers";
import { getModulesByGroup } from "../studioModules";

interface StudioHeaderProps {
  inspectorOpen: boolean;
  onToggleInspector: () => void;
  inboxCount: number;
  onToggleInbox: () => void;
}

export function StudioHeader({
  inspectorOpen,
  onToggleInspector,
  inboxCount,
  onToggleInbox
}: StudioHeaderProps) {
  const {
    snapshot, appearance, setAppearance, receiveSession, pendingReceiveOffer,
    pendingPairingRequest, nearbyDevices, copyConnectionCode, startReceive,
    mode, setMode, setToast, setError, updateInfo, busy
  } = useAppContext();

  const [extOpen, setExtOpen] = useState(false);
  const extMenuRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!extOpen) return;
    const onPointerDown = (event: PointerEvent) => {
      if (!extMenuRef.current?.contains(event.target as Node)) setExtOpen(false);
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") setExtOpen(false);
    };
    window.addEventListener("pointerdown", onPointerDown);
    window.addEventListener("keydown", onKeyDown);
    return () => {
      window.removeEventListener("pointerdown", onPointerDown);
      window.removeEventListener("keydown", onKeyDown);
    };
  }, [extOpen]);

  const coreModules = getModulesByGroup("core");
  const extensionModules = getModulesByGroup("extension");
  const navModules = [...coreModules, ...extensionModules];

  const hasPending = Boolean(pendingReceiveOffer || pendingPairingRequest);
  const receiveState = hasPending ? "pending" : receiveSession ? "active" : "idle";
  const receiveLabel = pendingReceiveOffer
    ? "待确认来件"
    : pendingPairingRequest
      ? "待配对"
      : receiveSession
        ? "收件中"
        : "未开启";
  const listeningPort = receiveSession ? portFromBindAddr(receiveSession.bind_addr) : null;

  async function copyIrohCode() {
    if (!receiveSession?.irohConnectionCode) return;
    try {
      await copyTextToClipboard(receiveSession.irohConnectionCode);
      setToast("已复制跨网收件码");
    } catch (nextError) {
      setError(nextError instanceof Error ? nextError.message : String(nextError));
    }
  }

  return (
    <header className="nd-toolbar tauri-drag-region">
      <div className="nd-brand">
        <span className="nd-brand-icon"><RiSendPlaneLine aria-hidden /></span>
        <div className="nd-brand-text">
          <strong>NekoDrop</strong>
          <div className="nd-brand-status">
            <span className="nd-status-dot" data-state={receiveState} aria-hidden />
            <span>{snapshot?.device_name ?? "本机"} · {receiveLabel}</span>
          </div>
        </div>
      </div>

      <div className="nd-toolbar-actions tauri-no-drag">
        <div ref={extMenuRef} className="nd-ext-anchor">
          <nav className="nd-pill-group" aria-label="主导航">
            {navModules.map((item) => (
              <button
                type="button"
                key={item.mode}
                className="nd-pill-btn"
                aria-current={mode === item.mode ? "page" : undefined}
                title={`${item.label} (${item.shortcut})`}
                onClick={() => {
                  setMode(item.mode);
                  setExtOpen(false);
                }}
              >
                <span>{item.shortLabel}</span>
                {item.experimental && <span className="nd-pill-tag">β</span>}
              </button>
            ))}
            <span className="nd-pill-sep" aria-hidden />
            <button
              type="button"
              className="nd-pill-btn"
              aria-expanded={extOpen}
              aria-haspopup="menu"
              aria-label="扩展功能区"
              title="扩展功能与入口"
              onClick={() => setExtOpen((open) => !open)}
            >
              <RiApps2Line aria-hidden />
              <RiArrowDownSLine aria-hidden />
            </button>
          </nav>

          {extOpen && (
            <div className="nd-ext-popover" role="menu" aria-label="扩展功能菜单">
              <div className="nd-ext-popover-head">功能区</div>
              {extensionModules.map((item) => {
                const Icon = item.icon;
                return (
                  <button
                    type="button"
                    role="menuitem"
                    key={item.mode}
                    className="nd-ext-item"
                    onClick={() => {
                      setMode(item.mode);
                      setExtOpen(false);
                    }}
                  >
                    <Icon aria-hidden />
                    <span className="nd-ext-item-copy">
                      <strong>{item.label}</strong>
                      <small>{item.description}</small>
                    </span>
                    {item.experimental && <span className="nd-pill-tag">实验</span>}
                  </button>
                );
              })}
              <button
                type="button"
                role="menuitem"
                className="nd-ext-item"
                onClick={() => {
                  setExtOpen(false);
                  onToggleInbox();
                }}
              >
                <RiInbox2Line aria-hidden />
                <span className="nd-ext-item-copy">
                  <strong>收件箱</strong>
                  <small>资料包暂存与本机桥请求</small>
                </span>
                {inboxCount > 0 && <span className="nd-pill-tag nd-mono-num">{inboxCount}</span>}
              </button>
              <button
                type="button"
                role="menuitem"
                className="nd-ext-item"
                onClick={() => {
                  setMode("settings");
                  setExtOpen(false);
                }}
              >
                <RiSettings3Line aria-hidden />
                <span className="nd-ext-item-copy">
                  <strong>偏好与本机桥</strong>
                  <small>收件策略、跨网通道与 Local Bridge</small>
                </span>
              </button>
              <div className="nd-ext-popover-foot">后续 NekoLink 模块在此槽位注册接入</div>
            </div>
          )}
        </div>

        <div className="nd-pill-group" aria-label="连接与收件码">
          <button
            type="button"
            className="nd-pill-btn"
            title="查看附近设备"
            onClick={() => setMode("devices")}
          >
            <span className="nd-mono-num">在线 {nearbyDevices.length}</span>
          </button>
          <span className="nd-pill-sep" aria-hidden />
          {receiveSession ? (
            <>
              <button
                type="button"
                className="nd-pill-btn"
                title="复制局域网收件码"
                onClick={() => void copyConnectionCode()}
              >
                <RiFileCopyLine aria-hidden />
                <span className="nd-mono-num">{listeningPort ? `:${listeningPort}` : "收件码"}</span>
              </button>
              {receiveSession.irohConnectionCode && (
                <button
                  type="button"
                  className="nd-pill-btn"
                  title="复制跨网收件码"
                  onClick={() => void copyIrohCode()}
                >
                  <span>跨网码</span>
                </button>
              )}
            </>
          ) : (
            <button
              type="button"
              className="nd-pill-btn"
              disabled={busy === "receive"}
              onClick={() => void startReceive()}
            >
              <span>开启收件</span>
            </button>
          )}
        </div>

        <div className="nd-pill-group" aria-label="工作区工具">
          <button
            type="button"
            className="nd-pill-btn"
            data-icon="true"
            title="收件箱"
            aria-label={inboxCount ? `收件箱 · ${inboxCount} 项` : "收件箱"}
            onClick={onToggleInbox}
          >
            <RiInbox2Line aria-hidden />
            {inboxCount > 0 && <span className="nd-notification-dot" aria-hidden />}
          </button>
          <button
            type="button"
            className="nd-pill-btn"
            data-icon="true"
            title="设置"
            aria-label="设置"
            aria-current={mode === "settings" ? "page" : undefined}
            onClick={() => setMode("settings")}
          >
            <RiSettings3Line aria-hidden />
            {updateInfo && <span className="nd-notification-dot" data-tone="good" aria-hidden />}
          </button>
          <button
            type="button"
            className="nd-pill-btn"
            data-icon="true"
            title={appearance === "dark" ? "切换浅色" : "切换深色"}
            aria-label={appearance === "dark" ? "切换浅色" : "切换深色"}
            onClick={() => setAppearance(appearance === "dark" ? "light" : "dark")}
          >
            {appearance === "dark" ? <RiSunLine aria-hidden /> : <RiMoonClearLine aria-hidden />}
          </button>
          <span className="nd-pill-sep" aria-hidden />
          <button
            type="button"
            className="nd-pill-btn"
            data-icon="true"
            aria-pressed={inspectorOpen}
            aria-label={inspectorOpen ? "折叠右侧接收面板" : "展开右侧接收面板"}
            title={inspectorOpen ? "折叠右侧面板 (⌘\\)" : "展开右侧面板 (⌘\\)"}
            onClick={onToggleInspector}
          >
            <RiLayoutRightLine aria-hidden />
            {!inspectorOpen && hasPending && (
              <span className="nd-notification-dot" data-tone="warn" aria-hidden />
            )}
          </button>
        </div>
      </div>
    </header>
  );
}
