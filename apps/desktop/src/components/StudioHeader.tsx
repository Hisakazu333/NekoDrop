import { RiMoonClearLine, RiSendPlaneLine, RiSunLine } from "@remixicon/react";
import { useAppContext } from "../context/AppContext";
import { IconButton } from "@/ui/controls";

export function StudioHeader() {
  const { snapshot, appearance, setAppearance, receiveSession, pendingReceiveOffer } = useAppContext();
  const receiveLabel = pendingReceiveOffer ? "有来件待确认" : receiveSession ? "收件已开启" : "收件未开启";
  return (
    <header className="nd-toolbar tauri-drag-region">
      <div className="nd-brand">
        <span className="nd-brand-icon"><RiSendPlaneLine aria-hidden /></span>
        <div><strong>NekoDrop</strong><small>{snapshot?.device_name ?? "本机"}</small></div>
      </div>
      <div className="nd-toolbar-actions tauri-no-drag">
        <span className="nd-listener" data-active={Boolean(receiveSession)} data-pending={Boolean(pendingReceiveOffer)}>
          <i aria-hidden />{receiveLabel}
        </span>
        <IconButton variant="ghost" size="small" icon={appearance === "dark" ? RiSunLine : RiMoonClearLine}
          aria-label={appearance === "dark" ? "切换浅色" : "切换深色"}
          onClick={() => setAppearance(appearance === "dark" ? "light" : "dark")} />
      </div>
    </header>
  );
}
