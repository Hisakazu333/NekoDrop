import { useEffect, useState } from "react";
import { RiCheckboxCircleLine, RiErrorWarningLine } from "@remixicon/react";
import { AppProvider, useAppContext } from "./context/AppContext";
import { Rail } from "./components/Rail";
import { StudioHeader } from "./components/StudioHeader";
import { HomeView } from "./components/HomeView";
import { DevicesView } from "./components/DevicesView";
import { HistoryView } from "./components/HistoryView";
import { SettingsView } from "./components/SettingsView";
import { RemoteWorkspaceView } from "./components/RemoteWorkspaceView";
import { TransferPanel } from "./components/TransferPanel";
import { TransferTimeline } from "./components/TransferTimeline";
import { InboxDrawer } from "./components/InboxDrawer";
import { isPendingInboxBundle } from "./bundleState";

function AppContent() {
  const { error, toast, mode, setMode, localBridgePendingActions, stagedBundles } = useAppContext();
  const [inboxOpen, setInboxOpen] = useState(false);
  const inboxCount = localBridgePendingActions.length + stagedBundles.filter(isPendingInboxBundle).length;

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (!(event.metaKey || event.ctrlKey)) return;
      const modes = ["send", "devices", "transfers", "settings"] as const;
      const destination = event.key.toLowerCase() === "n" ? "send" : modes[Number(event.key) - 1];
      if (destination) {
        event.preventDefault();
        setMode(destination);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [setMode]);

  let view = null;
  if (mode === "devices") view = <DevicesView />;
  if (mode === "transfers") view = <HistoryView />;
  if (mode === "settings") view = <SettingsView />;
  if (mode === "remote") view = <RemoteWorkspaceView />;
  const isHome = mode !== "devices" && mode !== "transfers" && mode !== "settings" && mode !== "remote";

  return (
    <div className="nd-app">
      <StudioHeader />
      <div className="nd-workspace">
        <Rail inboxCount={inboxCount} onToggleInbox={() => setInboxOpen((open) => !open)} />
        <div className="nd-main-column">
          <main className={`nd-main tauri-no-drag${isHome ? " nd-main-home" : ""}`}>
            <div className="nd-home-shell" hidden={!isHome}><HomeView /></div>
            {view}
          </main>
          {isHome && <TransferTimeline />}
        </div>
        <TransferPanel />
      </div>
      <InboxDrawer isOpen={inboxOpen} onClose={() => setInboxOpen(false)} />
      {(error || toast) && (
        <div className="nd-notifications">
          {error && <div role="alert"><RiErrorWarningLine aria-hidden />{error}</div>}
          {toast && <div role="status"><RiCheckboxCircleLine aria-hidden />{toast}</div>}
        </div>
      )}
    </div>
  );
}

export function App() {
  return <AppProvider><AppContent /></AppProvider>;
}
