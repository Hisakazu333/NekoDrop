import { useEffect, useRef, useState } from "react";
import { RiCheckboxCircleLine, RiErrorWarningLine } from "@remixicon/react";
import { cx } from "@/ui/controls";
import { isTauriRuntime } from "./tauri";
import { AppProvider, useAppContext } from "./context/AppContext";
import { StudioHeader } from "./components/StudioHeader";
import { HomeView } from "./components/HomeView";
import { DevicesView } from "./components/DevicesView";
import { HistoryView } from "./components/HistoryView";
import { SettingsView } from "./components/SettingsView";
import { RemoteWorkspaceView } from "./components/RemoteWorkspaceView";
import { TransferPanel } from "./components/TransferPanel";
import { InboxDrawer } from "./components/InboxDrawer";
import { isPendingInboxBundle } from "./bundleState";

const INSPECTOR_STORAGE_KEY = "nekodrop.inspectorOpen";

function readStoredFlag(key: string, fallback: boolean): boolean {
  try {
    const raw = window.localStorage.getItem(key);
    if (raw === null) return fallback;
    return raw === "1";
  } catch {
    return fallback;
  }
}

function writeStoredFlag(key: string, value: boolean) {
  try {
    window.localStorage.setItem(key, value ? "1" : "0");
  } catch {
    /* ignore */
  }
}

function AppContent() {
  const {
    error, toast, mode, setMode, localBridgePendingActions, stagedBundles,
    pendingReceiveOffer, pendingPairingRequest
  } = useAppContext();
  const [inboxOpen, setInboxOpen] = useState(false);
  const [inspectorOpen, setInspectorOpen] = useState(() => readStoredFlag(INSPECTOR_STORAGE_KEY, true));
  const lastOfferId = useRef<string | null>(null);
  const lastPairingId = useRef<string | null>(null);
  const inboxCount = localBridgePendingActions.length + stagedBundles.filter(isPendingInboxBundle).length;

  useEffect(() => {
    document.documentElement.dataset.runtime = isTauriRuntime() ? "tauri" : "web";
  }, []);

  useEffect(() => {
    writeStoredFlag(INSPECTOR_STORAGE_KEY, inspectorOpen);
  }, [inspectorOpen]);

  useEffect(() => {
    const nextOfferId = pendingReceiveOffer?.transfer_id ?? null;
    if (nextOfferId && nextOfferId !== lastOfferId.current) {
      setInspectorOpen(true);
    }
    lastOfferId.current = nextOfferId;
  }, [pendingReceiveOffer?.transfer_id]);

  useEffect(() => {
    const nextPairingId = pendingPairingRequest?.request_id ?? null;
    if (nextPairingId && nextPairingId !== lastPairingId.current) {
      setInspectorOpen(true);
    }
    lastPairingId.current = nextPairingId;
  }, [pendingPairingRequest?.request_id]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (!(event.metaKey || event.ctrlKey)) return;
      if (event.key === "\\") {
        event.preventDefault();
        setInspectorOpen((open) => !open);
        return;
      }
      const modes = ["send", "devices", "transfers", "remote", "settings"] as const;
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
      <StudioHeader
        inspectorOpen={inspectorOpen}
        onToggleInspector={() => setInspectorOpen((open) => !open)}
        inboxCount={inboxCount}
        onToggleInbox={() => setInboxOpen((open) => !open)}
      />
      <div className={cx("nd-workspace", !inspectorOpen && "is-inspector-collapsed")}>
        <div className="nd-main-column">
          <main className={cx("nd-main tauri-no-drag", isHome && "nd-main-home")}>
            <div className="nd-home-shell" hidden={!isHome}><HomeView /></div>
            {view}
          </main>
        </div>
        {inspectorOpen && <TransferPanel />}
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
