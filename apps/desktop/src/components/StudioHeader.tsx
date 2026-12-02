import React, { useState } from "react";
import { useAppContext } from "../context/AppContext";
import { copyTextToClipboard } from "../context/helpers";
import { Icon } from "./Icon";

interface Props {
  sidebarOpen: boolean;
  panelOpen: boolean;
  inboxCount: number;
  onToggleSidebar: () => void;
  onTogglePanel: () => void;
  onOpenInbox: () => void;
}

export function StudioHeader({ sidebarOpen, panelOpen, inboxCount, onToggleSidebar, onTogglePanel, onOpenInbox }: Props) {
  const { snapshot, receiveSession, startReceive, stopReceive, appearance, setAppearance,
    pendingReceiveOffer, pendingPairingRequest, setMode, setToast, setError, busy } = useAppContext();
  const [codesOpen, setCodesOpen] = useState(false);
  const pending = Number(Boolean(pendingReceiveOffer)) + Number(Boolean(pendingPairingRequest));
  async function copy(code: string) {
    try { await copyTextToClipboard(code); setToast("连接码已复制"); }
    catch { setError("剪贴板不可用"); }
  }
  return (
    <header className="studio-topbar">
      <div className="studio-top-left">
        <button className="studio-icon-pill" aria-label="切换设备栏" aria-expanded={sidebarOpen} title="切换设备栏" onClick={onToggleSidebar} type="button"><Icon name="panel" /></button>
        <div className="studio-brand"><strong>NekoDrop</strong><span><i className={receiveSession ? "studio-dot is-online" : "studio-dot"} />{receiveSession ? (receiveSession.irohConnectionCode ? "收件开启 · LAN + iroh" : "收件开启 · 局域网") : "收件未开启"}</span></div>
      </div>
      <button className="studio-presence" onClick={() => { setMode("send"); if (!pending && inboxCount) onOpenInbox(); }} type="button" title="返回传输动态">
        <span className="studio-mascot"><Icon name="paw" /></span>
        <span className="studio-device-name">{snapshot?.device_name ?? "这台电脑"}</span>
        <span className={pending ? "studio-presence-badge" : "studio-presence-badge is-ok"}>{pending ? `待确认 · ${pending}` : inboxCount ? `收件箱 · ${inboxCount}` : "本机"}</span>
      </button>
      <div className="studio-top-right">
        <div className="studio-pill-group">
          <button className="studio-pill" aria-expanded={codesOpen} onClick={() => setCodesOpen(v => !v)} type="button"><Icon name="link" /> 连接码</button>
          <button className="studio-pill" onClick={() => setAppearance(appearance === "dark" ? "light" : "dark")} title="切换主题" type="button"><Icon name={appearance === "dark" ? "sun" : "moon"} /><span className="studio-theme-label">{appearance === "dark" ? "浅色" : "深色"}</span></button>
        </div>
        <button className="studio-icon-pill" aria-label="切换控制中心" aria-expanded={panelOpen} onClick={onTogglePanel} type="button"><Icon name="overview" /></button>
      </div>
      {codesOpen && <section className="studio-code-popover" aria-label="收件连接码">
        <div className="studio-pop-head"><strong>本机收件连接码</strong><button className="icon-btn" aria-label="关闭连接码" onClick={() => setCodesOpen(false)} type="button"><Icon name="x" /></button></div>
        {receiveSession ? <>
          <button className="studio-code-box" onClick={() => void copy(receiveSession.connection_code)} type="button"><span>局域网直连 <Icon name="copy" /></span><code>{receiveSession.connection_code}</code></button>
          {receiveSession.irohConnectionCode && <button className="studio-code-box" onClick={() => void copy(receiveSession.irohConnectionCode ?? "")} type="button"><span>跨网 iroh <Icon name="copy" /></span><code>{receiveSession.irohConnectionCode}</code></button>}
          <button className="btn-mini" disabled={busy !== null} onClick={() => void stopReceive()} type="button">关闭收件</button>
        </> : <><p className="inline-note">开启收件后生成本机连接码。</p><button className="btn-mini is-primary" disabled={busy !== null} onClick={() => void startReceive()} type="button">打开收件</button></>}
      </section>}
    </header>
  );
}
