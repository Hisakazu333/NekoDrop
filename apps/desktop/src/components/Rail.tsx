import React from "react";
import { useAppContext } from "../context/AppContext";
import { Icon } from "./Icon";

interface RailProps {
  inboxCount: number;
  onToggleInbox: () => void;
}

/**
 * 窄导航栏：主页（发送/接收）/ 设备 / 历史 / 设置 + 收件箱 + 主题。
 * macOS 交通灯浮在栏顶部（唯一保留 chrome 的地方）。
 */
export function Rail({ inboxCount, onToggleInbox }: RailProps) {
  const { mode, setMode, appearance, setAppearance, nearbyDevices, trustedDevices, selectedDeviceId, setSelectedDeviceId, setConnectionCode, setConnectionCodeOpen, dragActive } = useAppContext();
  const aliases = new Map(trustedDevices.map(device => [device.device_id, device.alias ?? device.device_name]));
  const rows = [...nearbyDevices.map(device => ({ id: device.id, name: aliases.get(device.id) ?? device.name, sub: `${device.platform} · ${device.trust_state === "Trusted" ? "已配对" : "未配对"}`, online: true, trusted: device.trust_state === "Trusted" })), ...trustedDevices.filter(device => !nearbyDevices.some(nearby => nearby.id === device.device_id)).map(device => ({ id: device.device_id, name: device.alias ?? device.device_name, sub: "已配对 · 当前离线", online: false, trusted: true }))];

  const items: Array<{ id: string; icon: Parameters<typeof Icon>[0]["name"]; label: string; activeMode: "send" | "devices" | "transfers" | "settings" }> = [
    { id: "home", icon: "send", label: "主页", activeMode: "send" },
    { id: "devices", icon: "devices", label: "设备", activeMode: "devices" },
    { id: "transfers", icon: "clock", label: "历史", activeMode: "transfers" },
    { id: "settings", icon: "settings", label: "设置", activeMode: "settings" }
  ];

  return (
    <nav className="rail">
      <div className="studio-sidebar-head"><span>设备与通道</span><span className="studio-online-count">{nearbyDevices.length} 在线</span></div>
      <div className="studio-devices">
        {rows.length === 0 && <p className="studio-device-empty">尚未发现设备。打开对方的 NekoDrop，或使用连接码。</p>}
        {rows.map(row => <button key={row.id} className={`studio-device ${selectedDeviceId === row.id ? "is-selected" : ""} ${!row.online ? "is-offline" : ""} ${dragActive && row.online && row.trusted ? "is-drop-hint" : ""}`} data-device-drop-id={row.online && row.trusted ? row.id : undefined} onClick={() => { if (row.online && row.trusted) { setSelectedDeviceId(row.id); setConnectionCode(""); setConnectionCodeOpen(false); setMode("send"); } else { setMode("devices"); } }} type="button">
          <span className="studio-device-icon"><Icon name="laptop" /><i className={row.online ? "studio-dot is-online" : "studio-dot"} /></span>
          <span className="studio-device-meta"><strong>{row.name}</strong><small>{row.sub}</small></span>
          {row.trusted && <Icon name="shield" className="studio-device-shield" />}
        </button>)}
      </div>
      <div className="studio-drop-hint"><Icon name="upload" /> 拖文件到已配对设备行松手即发</div>
      <div className="rail-nav">
        {items.map((item) => (
          <button
            key={item.id}
            aria-label={item.label}
            className={`rail-btn ${mode === item.activeMode ? "is-active" : ""}`}
            onClick={() => setMode(item.activeMode)}
            title={item.label}
            type="button"
          >
            <Icon name={item.icon} />
            <span className="rail-label">{item.label}</span>
          </button>
        ))}
      </div>
      <div className="rail-bottom">
        <button
          aria-label="收件箱"
          className={`rail-btn ${inboxCount > 0 ? "has-badge" : ""}`}
          onClick={onToggleInbox}
          title="收件箱"
          type="button"
        >
          <Icon name="inbox" />
          {inboxCount > 0 && <span className="rail-dot" />}
        </button>
        <button
          aria-label="切换主题"
          className="rail-btn"
          onClick={() => setAppearance(appearance === "dark" ? "light" : "dark")}
          title={appearance === "dark" ? "切换至浅色" : "切换至深色"}
          type="button"
        >
          <Icon name={appearance === "dark" ? "sun" : "moon"} />
        </button>
      </div>
    </nav>
  );
}
