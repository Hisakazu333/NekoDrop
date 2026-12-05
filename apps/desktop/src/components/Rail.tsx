import {
  RiArrowLeftRightLine, RiComputerLine, RiFolderOpenLine, RiHistoryLine, RiInbox2Line, RiSettings3Line
} from "@remixicon/react";
import { useAppContext } from "../context/AppContext";

const destinations = [
  { mode: "send", label: "传输", icon: RiArrowLeftRightLine },
  { mode: "devices", label: "设备", icon: RiComputerLine },
  { mode: "transfers", label: "历史", icon: RiHistoryLine },
  { mode: "remote", label: "工作区", icon: RiFolderOpenLine },
  { mode: "settings", label: "设置", icon: RiSettings3Line }
] as const;

export function Rail({ inboxCount, onToggleInbox }: { inboxCount: number; onToggleInbox: () => void }) {
  const { mode, setMode, nearbyDevices, trustedDevices, dragActive, setSelectedDeviceId, setConnectionCode, setConnectionCodeOpen } = useAppContext();
  const trusted = new Map(trustedDevices.map((device) => [device.device_id, device]));
  const devices = nearbyDevices.filter((device) => device.trust_state === "Trusted");
  return (
    <nav className="nd-nav" aria-label="主导航">
      {destinations.map(({ mode: destination, label, icon: Icon }) => (
        <button type="button" key={destination} aria-label={label} title={label} aria-current={mode === destination ? "page" : undefined}
          onClick={() => setMode(destination)}>
          <Icon aria-hidden /><span>{label}</span>
        </button>
      ))}
      <div className="nd-nav-devices" aria-label="可直发设备">
        {devices.map((device) => {
          const name = trusted.get(device.id)?.alias || device.name;
          return <button type="button" key={device.id} aria-label={`选择设备 ${name}`} title={`拖到这里，松手即发给 ${name}`}
            data-device-drop-id={device.id} className={dragActive ? "is-drop-hint" : undefined}
            onClick={() => {
              setSelectedDeviceId(device.id);
              setConnectionCode("");
              setConnectionCodeOpen(false);
              setMode("send");
            }}><span aria-hidden>{name.slice(0, 1).toUpperCase()}</span></button>;
        })}
      </div>
      <button type="button" className="nd-inbox-button" title="收件箱" aria-label={inboxCount ? `收件箱 · ${inboxCount} 项` : "收件箱"} onClick={onToggleInbox}>
        <RiInbox2Line aria-hidden /><span>收件箱</span>
        {inboxCount > 0 && <span className="nd-notification-dot" aria-hidden />}
      </button>
    </nav>
  );
}
