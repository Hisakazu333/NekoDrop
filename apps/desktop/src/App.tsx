import React, { useEffect, useState } from "react";
import { RiErrorWarningLine, RiCheckboxCircleLine, RiSideBarLine } from "@remixicon/react";
import { DirectionProvider } from "@/components/foundations/direction/direction";
import { IconButton } from "@/components/base/buttons/icon-button";
import { cx } from "@/utils/cx";
import { AppProvider, useAppContext } from "./context/AppContext";
import { Rail } from "./components/Rail";
import { StudioHeader } from "./components/StudioHeader";
import { HomeView } from "./components/HomeView";
import { DevicesView } from "./components/DevicesView";
import { HistoryView } from "./components/HistoryView";
import { SettingsView } from "./components/SettingsView";
import { RemoteWorkspaceView } from "./components/RemoteWorkspaceView";
import { TransferPanel } from "./components/TransferPanel";
import { InboxDrawer } from "./components/InboxDrawer";
import { isPendingInboxBundle } from "./bundleState";
import { shouldShowActiveTransferBar } from "./transferProgress";

/**
 * 应用外壳：Studio 三栏悬浮工作区 + BoardUI 语义化组件体系。
 * 左侧设备栏与右侧控制中心为悬浮圆角面板，中间主舞台保持通透低噪。
 */
function AppContent() {
  const {
    error,
    toast,
    mode,
    setMode,
    localBridgePendingActions,
    stagedBundles,
    pendingReceiveOffer,
    pendingPairingRequest,
    transferStatus,
    sendTransferStatus,
    receiveTransferStatus
  } = useAppContext();
  const [inboxOpen, setInboxOpen] = useState(false);
  const [panelOpen, setPanelOpen] = useState(true);
  const [sidebarOpen, setSidebarOpen] = useState(true);
  const remoteWorkspace = mode === "remote";
  const home = mode !== "devices" && mode !== "transfers" && mode !== "remote" && mode !== "settings";

  const inboxCount =
    localBridgePendingActions.length + stagedBundles.filter(isPendingInboxBundle).length;

  const hasPendingDecision = Boolean(pendingReceiveOffer || pendingPairingRequest);
  const hasLiveTransfer = Boolean(
    (transferStatus && shouldShowActiveTransferBar(transferStatus)) ||
      (sendTransferStatus && shouldShowActiveTransferBar(sendTransferStatus)) ||
      (receiveTransferStatus && shouldShowActiveTransferBar(receiveTransferStatus))
  );
  const fabLabel = hasPendingDecision
    ? "展开控制中心（有待处理的传输请求）"
    : hasLiveTransfer
      ? "展开控制中心（传输进行中）"
      : "展开控制中心";

  // ⌘1..4 切页 / ⌘N 新传输
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (!(event.metaKey || event.ctrlKey)) return;
      const key = event.key.toLowerCase();
      const modes = ["send", "devices", "transfers", "settings"] as const;
      if (key === "n") {
        event.preventDefault();
        setMode("send");
      } else if (["1", "2", "3", "4"].includes(key)) {
        event.preventDefault();
        setMode(modes[Number(key) - 1]);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [setMode]);

  const renderMain = () => {
    switch (mode) {
      case "devices":
        return <DevicesView />;
      case "transfers":
        return <HistoryView />;
      case "settings":
        return <SettingsView />;
      case "remote":
        return <RemoteWorkspaceView />;
      default:
        return <HomeView showDevices={!sidebarOpen} />;
    }
  };

  return (
    <div className="flex h-screen w-screen flex-col overflow-hidden bg-background-full text-text-primary select-none">
      <StudioHeader
        sidebarOpen={sidebarOpen}
        panelOpen={panelOpen}
        showPanelToggle={!remoteWorkspace}
        inboxCount={inboxCount}
        onToggleSidebar={() => setSidebarOpen((v) => !v)}
        onTogglePanel={() => setPanelOpen((v) => !v)}
        onOpenInbox={() => setInboxOpen(true)}
      />

      <div className="flex min-h-0 flex-1 gap-3 px-3.5 pb-3.5 pt-0.5">
        {sidebarOpen && (
          <Rail inboxCount={inboxCount} onToggleInbox={() => setInboxOpen((v) => !v)} />
        )}

        <main
          className={cx(
            "relative flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden rounded-3xl",
            home
              ? "bg-transparent"
              : "border border-border-button-default bg-background-primary-default shadow-card"
          )}
        >
          {renderMain()}
        </main>

        {panelOpen && !remoteWorkspace && (
          <aside className="flex min-h-0 w-[306px] shrink-0 flex-col overflow-hidden rounded-3xl border border-border-button-default bg-background-primary-default shadow-sidebar">
            <TransferPanel section={home ? "control" : "all"} onClose={() => setPanelOpen(false)} />
          </aside>
        )}
      </div>

      {!panelOpen && !remoteWorkspace && (
        <div className="fixed bottom-5 end-5 z-30">
          <div className="relative">
            <IconButton
              aria-label={fabLabel}
              icon={RiSideBarLine}
              onClick={() => setPanelOpen(true)}
              title={fabLabel}
              className="size-10 rounded-full shadow-lg"
            />
            {hasPendingDecision && (
              <span
                aria-hidden="true"
                className="pointer-events-none absolute -end-0.5 -top-0.5 size-2.5 rounded-full bg-status-orange-text ring-2 ring-background-full"
              />
            )}
            {!hasPendingDecision && hasLiveTransfer && (
              <span
                aria-hidden="true"
                className="pointer-events-none absolute -end-0.5 -top-0.5 size-2.5 rounded-full bg-accent-500 ring-2 ring-background-full"
              />
            )}
          </div>
        </div>
      )}

      <InboxDrawer isOpen={inboxOpen} onClose={() => setInboxOpen(false)} />

      {(error || toast) && (
        <div className="pointer-events-none fixed top-16 start-1/2 z-50 flex -translate-x-1/2 flex-col items-center gap-2">
          {error && (
            <div
              role="alert"
              className={cx(
                "pointer-events-auto flex items-center gap-2 rounded-full border border-border-error-default bg-background-primary-default px-4 py-2 shadow-dropdown",
                "text-body-2-medium text-text-error-primary"
              )}
            >
              <RiErrorWarningLine className="size-4 shrink-0 text-text-error-primary" aria-hidden />
              <span>{error}</span>
            </div>
          )}
          {toast && (
            <div
              className={cx(
                "pointer-events-auto flex items-center gap-2 rounded-full border border-border-button-default bg-background-primary-default px-4 py-2 shadow-dropdown",
                "text-body-2-medium text-text-primary"
              )}
            >
              <RiCheckboxCircleLine className="size-4 shrink-0 text-status-lime-text" aria-hidden />
              <span>{toast}</span>
            </div>
          )}
        </div>
      )}
    </div>
  );
}

/**
 * 客户端主入口组件 / Main desktop client entry component
 */
export function App() {
  return (
    <DirectionProvider locale="zh-CN">
      <AppProvider>
        <AppContent />
      </AppProvider>
    </DirectionProvider>
  );
}
