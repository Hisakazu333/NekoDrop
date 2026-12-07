import { useEffect, useRef, useState } from "react";
import {
  RiApps2Line, RiArrowDownSLine, RiInbox2Line, RiLayoutRightLine,
  RiMoonClearLine, RiSettings3Line, RiSunLine
} from "@remixicon/react";
import { useAppContext } from "../context/AppContext";
import { LOCALE_OPTIONS } from "../i18n";
import { getModulesByGroup, STUDIO_MODULES } from "../studioModules";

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
    appearance, setAppearance, locale, setLocale, t,
    pendingReceiveOffer, pendingPairingRequest, mode, setMode, updateInfo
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

  const extensionModules = getModulesByGroup("extension");
  const hasPending = Boolean(pendingReceiveOffer || pendingPairingRequest);

  return (
    <header className="nd-toolbar tauri-drag-region">
      <div className="nd-brand">
        <strong>NekoLattice</strong>
      </div>

      <div ref={extMenuRef} className="nd-ext-anchor tauri-no-drag">
        <nav className="nd-top-tabs" aria-label={t("主导航")}>
          {STUDIO_MODULES.map((item) => (
            <button
              type="button"
              key={item.mode}
              className="nd-top-tab"
              aria-current={mode === item.mode ? "page" : undefined}
              title={`${t(item.label)} (${item.shortcut})`}
              onClick={() => {
                setMode(item.mode);
                setExtOpen(false);
              }}
            >
              <span>{t(item.shortLabel)}</span>
              {item.experimental && <span className="nd-pill-tag">β</span>}
              {item.mode === "settings" && updateInfo && (
                <span className="nd-notification-dot" data-tone="good" aria-hidden />
              )}
            </button>
          ))}
          <button
            type="button"
            className="nd-top-tab"
            aria-expanded={extOpen}
            aria-haspopup="menu"
            aria-label={t("扩展功能区")}
            onClick={() => setExtOpen((open) => !open)}
          >
            <RiApps2Line aria-hidden />
            <span>{t("扩展")}</span>
            <RiArrowDownSLine aria-hidden />
          </button>
        </nav>

        {extOpen && (
          <div className="nd-ext-popover" role="menu" aria-label={t("扩展功能区")}>
            <div className="nd-ext-popover-head">{t("功能区")}</div>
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
                    <strong>{t(item.label)}</strong>
                    <small>{t(item.description)}</small>
                  </span>
                  {item.experimental && <span className="nd-pill-tag">{t("实验")}</span>}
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
                <strong>{t("收件箱")}</strong>
                <small>{t("资料包暂存与本机桥请求")}</small>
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
                <strong>{t("偏好与本机桥")}</strong>
                <small>{t("收件策略、跨网通道与 Local Bridge")}</small>
              </span>
            </button>
            <div className="nd-ext-popover-foot">{t("后续 NekoLattice Core 模块在此槽位注册接入")}</div>
          </div>
        )}
      </div>

      <div className="nd-toolbar-tools tauri-no-drag">
        <div className="nd-lang-switch" role="group" aria-label={t("切换语言")}>
          {LOCALE_OPTIONS.map((option) => (
            <button
              type="button"
              key={option.id}
              className="nd-lang-btn"
              aria-pressed={locale === option.id}
              title={option.label}
              onClick={() => setLocale(option.id)}
            >
              {option.shortLabel}
            </button>
          ))}
        </div>

        <button
          type="button"
          className="nd-tool-btn"
          title={t("收件箱")}
          aria-label={inboxCount ? `${t("收件箱")} · ${inboxCount}` : t("收件箱")}
          onClick={onToggleInbox}
        >
          <RiInbox2Line aria-hidden />
          {inboxCount > 0 && <span className="nd-notification-dot" aria-hidden />}
        </button>

        <button
          type="button"
          className="nd-tool-btn"
          title={t(appearance === "dark" ? "切换浅色" : "切换深色")}
          aria-label={t(appearance === "dark" ? "切换浅色" : "切换深色")}
          onClick={() => setAppearance(appearance === "dark" ? "light" : "dark")}
        >
          {appearance === "dark" ? <RiSunLine aria-hidden /> : <RiMoonClearLine aria-hidden />}
        </button>

        <button
          type="button"
          className="nd-tool-btn"
          aria-pressed={inspectorOpen}
          aria-label={t(inspectorOpen ? "折叠右侧接收面板" : "展开右侧接收面板")}
          title={`${t(inspectorOpen ? "折叠右侧接收面板" : "展开右侧接收面板")} (⌘\\)`}
          onClick={onToggleInspector}
        >
          <RiLayoutRightLine aria-hidden />
          {!inspectorOpen && hasPending && (
            <span className="nd-notification-dot" data-tone="warn" aria-hidden />
          )}
        </button>
      </div>
    </header>
  );
}
