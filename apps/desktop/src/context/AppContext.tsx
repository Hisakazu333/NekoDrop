/** Provider assembly (1,000-line tier). Domain hooks manage sending, preferences and bridge operations. */
import {
  EMPTY_TRANSFER_METRICS, TransferMetrics, BusyMode, ComposerMode, AppearanceMode,
  ReceivePolicyMode, errorMessage, normalizeReceivePolicy, readInitialAppearance,
  portFromBindAddr, buildPathPayload, uniquePaths, keepIfEqual, resetTransferMetrics, APPEARANCE_STORAGE_KEY,
  lastPathSegment, isCancelMessage, copyTextToClipboard,
  readTextSnippetAutoCopy, writeTextSnippetAutoCopy,
  deviceIdAtDropPosition
} from "./helpers";
import { useSettingsDomain } from "./settings";
import { useComposerDomain } from "./composer";
import { useSendDomain } from "./send";
import type { AppContextType } from "./appContextTypes";
import { useInboxDomain } from "./inbox";
import { useBridgeDomain } from "./bridge";
import React, { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { readInitialLocale, translate, writeLocale, type Locale } from "../i18n";
import { listen } from "@tauri-apps/api/event";
import { bindWindowDragDrop } from "../dragDrop";
import { checkForUpdate, type UpdateInfo } from "../updateCheck";
import { invokeCommand, isTauriRuntime } from "../tauri";
import {
  bundleImportStrategyLabel,
  markBundleDeleted,
  markBundleImportFailed
} from "../bundleState";
import { localBridgeStatusLabel } from "../localBridgeState";
import {
  shouldRunDiagnosticsRefresh,
  REALTIME_REFRESH_INTERVAL_MS,
  shouldRefreshDirectoryOnModeActivation,
  shouldRefreshDirectoryForMode,
  shouldRunDirectoryRefresh,
  STARTUP_SLOW_REFRESH_DELAY_MS
} from "../refreshSchedule";
import { shouldShowActiveTransferBar } from "../transferProgress";
import type {
  AppSnapshot,
  DesktopRealtimeSnapshotDto,
  DeviceDto,
  DiscoveryStatusDto,
  LocalBridgeAuthorizationDto,
  LocalBridgePendingActionDto,
  LocalBridgePendingActionResultDto,
  LocalBridgeRuntimeStatusDto,
  ManualBundleCreateDto,
  PendingPairingRequestDto,
  PendingReceiveOfferDto,
  ReceivePortDiagnosticsDto,
  ReceivedBundleDto,
  ReceiveReportDto,
  ReceiveSessionDto,
  SendReportDto,
  TrustedDeviceDto,
  TransferDto,
  TransferPlanDto,
  TransferScanProgressDto,
  TransferStatusDto,
  LocalBridgeAuthorizationListDto,
  LocalBridgePendingActionListDto,
  LocalBridgePendingActionResultListDto,
  LocalBridgeResponseDto
} from "../types";

// ---------------------------------------------------------
// 声明和工具函数 / Helper Declarations and Utility Functions
// ---------------------------------------------------------















function isTrustedDeviceState(state: string): boolean {
  return state === "Trusted";
}

function trustedDeviceToDeviceDto(device: TrustedDeviceDto): DeviceDto {
  return {
    id: device.device_id,
    name: device.device_name,
    platform: device.platform,
    trust_state: "Trusted",
    pairing_code: device.pairing_code,
    host: device.host,
    port: device.port,
    public_key_fingerprint: device.public_key_fingerprint
  };
}


// ---------------------------------------------------------
// Context 接口定义 / Context Interface Definition
// ---------------------------------------------------------



const AppContext = createContext<AppContextType | undefined>(undefined);

// ---------------------------------------------------------
// Context 提供者实现 / Context Provider Implementation
// ---------------------------------------------------------

export function AppProvider({ children }: { children: ReactNode }) {
  const [connectionCode, setConnectionCode] = useState("");
  const [sendReport, setSendReport] = useState<SendReportDto | null>(null);
  const [nearbyDevices, setNearbyDevices] = useState<DeviceDto[]>([]);
  const [discoveryStatus, setDiscoveryStatus] = useState<DiscoveryStatusDto | null>(null);
  const [receiveSession, setReceiveSession] = useState<ReceiveSessionDto | null>(null);
  const [receiveDiagnostics, setReceiveDiagnostics] = useState<ReceivePortDiagnosticsDto | null>(null);
  const [receiveStatus, setReceiveStatus] = useState<string | null>(null);
  const [receiveReport, setReceiveReport] = useState<ReceiveReportDto | null>(null);
  const [pendingReceiveOffer, setPendingReceiveOffer] = useState<PendingReceiveOfferDto | null>(null);
  const [pendingPairingRequest, setPendingPairingRequest] = useState<PendingPairingRequestDto | null>(null);
  const [transferStatus, setTransferStatus] = useState<TransferStatusDto | null>(null);
  const [sendTransferStatus, setSendTransferStatus] = useState<TransferStatusDto | null>(null);
  const [receiveTransferStatus, setReceiveTransferStatus] = useState<TransferStatusDto | null>(null);
  const [transfers, setTransfers] = useState<TransferDto[]>([]);
  const [trustedDevices, setTrustedDevices] = useState<TrustedDeviceDto[]>([]);
  const [selectedTransferId, setSelectedTransferId] = useState<string | null>(null);
  const [selectedDeviceId, setSelectedDeviceId] = useState<string | null>(null);
  const [selectedDeviceSnapshot, setSelectedDeviceSnapshot] = useState<DeviceDto | null>(null);
  const [connectionCodeOpen, setConnectionCodeOpen] = useState(false);
  const [mode, setMode] = useState<ComposerMode>("send");
  const [appearance, setAppearance] = useState<AppearanceMode>(() => readInitialAppearance());
  const [locale, setLocale] = useState<Locale>(() => readInitialLocale());
  const t = useCallback(
    (text: string, vars?: Record<string, string | number>) => translate(locale, text, vars),
    [locale]
  );
  const [autoCopyTextSnippets, setAutoCopyTextSnippetsState] = useState(() =>
    readTextSnippetAutoCopy()
  );
  const seenTextSnippetIds = useRef<Set<string> | null>(null);

  const [dragActive, setDragActive] = useState(false);
  const [dragDropReady, setDragDropReady] = useState(false);
  const [busy, setBusy] = useState<BusyMode | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [toast, setToast] = useState<string | null>(null);
  const [transferMetrics, setTransferMetrics] = useState<TransferMetrics>(EMPTY_TRANSFER_METRICS);
  const [updateInfo, setUpdateInfo] = useState<UpdateInfo | null>(null);
  const nearbyDevicesRef = useRef<DeviceDto[]>([]);
  nearbyDevicesRef.current = nearbyDevices;

  const desktopRuntime = useMemo(() => isTauriRuntime(), []);
  const previousTransferStatus = useRef<TransferStatusDto | null>(null);
  const autoReceiveStarted = useRef(false);
  const realtimeRefreshInFlight = useRef(false);
  const directoryRefreshInFlight = useRef(false);
  const transfersRefreshSeq = useRef(0);
  const diagnosticsRefreshInFlight = useRef(false);
  const lastDirectoryRefreshAt = useRef(0);
  const lastDiagnosticsRefreshAt = useRef(0);
  const previousMode = useRef<ComposerMode | null>(null);

const {
    snapshot, receiveDir, bindPort, receivePolicy, deviceNameInput,
    sendLimitInput, setSendLimitInput, saveSendLimit, updateOrganizeByDevice, updateIrohReceiveMode,
    setReceiveDir, setBindPort, setReceivePolicy, setDeviceNameInput,
    refreshSnapshot, chooseReceiveDir, saveReceiveDir, saveReceivePort,
    updateReceivePolicy, saveDeviceName, openPath,
  } = useSettingsDomain({ setBusy, setError, setToast, refreshReceiveState, receiveSession, parseReceivePortValue });

  const {
    selectedPaths, setSelectedPaths, manualPaths, setManualPaths,
    manualBundleType, setManualBundleType, manualBundleDisplayName, setManualBundleDisplayName,
    manualBundleSourceApp, setManualBundleSourceApp, manualBundleSourcePath, setManualBundleSourcePath,
    plan, setPlan, scanStatus, setScanStatus,
    createdManualBundle, setCreatedManualBundle,
    pickFiles, pickFolders, chooseManualBundleSourceDir, createManualBundleForSend,
    applyPickedPaths, removePath, clearQueue, scanPaths,
  } = useComposerDomain({ setBusy, setError, setToast, setMode, setSendReport });

  const {
    stagedBundles, setStagedBundles,
    importCurrentStagedBundle, rollbackCurrentBundle, deleteCurrentStagedBundle,
  } = useInboxDomain({ setBusy, setError, setToast, setReceiveReport, refreshDirectoryState, refreshReceiveState });

  const {
    localBridgeStatus, setLocalBridgeStatus,
    localBridgeAuthorizations, setLocalBridgeAuthorizations,
    localBridgePendingActions, setLocalBridgePendingActions,
    localBridgeActionResults, setLocalBridgeActionResults,
    localBridgeCheck, setLocalBridgeCheck,
    localBridgeAuthorizationCode, setLocalBridgeAuthorizationCode,
    refreshLocalBridgeStatus, refreshLocalBridgeAuthorizations,
    refreshLocalBridgePendingActions, refreshLocalBridgeActionResults,
    runLocalBridgeSelfCheck, confirmLocalBridgeAuthorization,
    removeLocalBridgePendingAction, respondLocalBridgePendingAction,
    revokeLocalBridgeAuthorization, pruneLocalBridgeAuthorizations,
  } = useBridgeDomain({ setBusy, setError, setToast, refreshDirectoryState });

  const transferPaths = useMemo(
    () => buildPathPayload(selectedPaths, manualPaths),
    [manualPaths, selectedPaths]
  );

  const trustedNearbyDevices = useMemo(
    () => nearbyDevices.filter((device) => device.trust_state === "Trusted"),
    [nearbyDevices]
  );

  const selectedDevice = useMemo(
    () =>
      trustedNearbyDevices.find((device) => device.id === selectedDeviceId) ??
      (selectedDeviceSnapshot?.id === selectedDeviceId ? selectedDeviceSnapshot : null) ??
      null,
    [selectedDeviceId, selectedDeviceSnapshot, trustedNearbyDevices]
  );

  const trimmedConnectionCode = connectionCode.trim();

  const {
    sendQueue, sendInFlightRef, sendCurrentTransfer, sendFilesToDevice, sendDroppedPathsTo,
    pauseCurrentTransfer, resumeQueuedSendById, cancelQueuedSend, clearSendQueue
  } = useSendDomain({
    busy, transferPaths, selectedDevice,
    connectionCode: connectionCodeOpen ? trimmedConnectionCode : "",
    setSelectedDeviceId, setConnectionCodeOpen, setConnectionCode,
    setBusy, setMode, setError, setToast, setSendReport, refreshTransfers,
    cancelSend: () => cancelCurrentTransfer("send")
  });

  // Native snapshots, events and polling.



  useEffect(() => {
    document.documentElement.dataset.theme = appearance;
    document.documentElement.classList.toggle("dark", appearance === "dark");
    window.localStorage.setItem(APPEARANCE_STORAGE_KEY, appearance);
  }, [appearance]);

  useEffect(() => {
    writeLocale(locale);
  }, [locale]);

  useEffect(() => {
    if (!desktopRuntime) return;
    refreshSnapshot().catch((nextError) => setError(errorMessage(nextError)));
    refreshLocalBridgeStatus().catch(() => undefined);
    refreshLocalBridgeAuthorizations().catch(() => undefined);
    refreshLocalBridgePendingActions().catch(() => undefined);
    refreshLocalBridgeActionResults().catch(() => undefined);
    const slowRefreshTimer = window.setTimeout(() => {
      refreshReceiveState({ includeDiagnostics: true, includeDirectoryState: true }).catch(() => undefined);
    }, STARTUP_SLOW_REFRESH_DELAY_MS);
    return () => window.clearTimeout(slowRefreshTimer);
  }, []);

  // 应用内更新检查：启动后读 GitHub Releases 最新 tag，有新版本才写 updateInfo
  // （设置页提示，不自动下载）；检查失败静默，保持「已是最新」显示。
  useEffect(() => {
    if (!desktopRuntime) return;
    let active = true;
    checkForUpdate()
      .then((info) => {
        if (active) setUpdateInfo(info);
      })
      .catch(() => undefined);
    return () => {
      active = false;
    };
  }, [desktopRuntime]);

  const hasActiveTransfer = Boolean(transferStatus && shouldShowActiveTransferBar(transferStatus));

  useEffect(() => {
    if (!snapshot || receiveSession || autoReceiveStarted.current) return;
    autoReceiveStarted.current = true;
    startReceive({
      receiveDirOverride: snapshot.receive_dir,
      receivePortOverride: snapshot.receive_port,
      silent: true
    }).catch((nextError) => setError(errorMessage(nextError)));
  }, [snapshot, receiveSession]);

  useEffect(() => {
    if (!desktopRuntime) return;
    const timer = window.setInterval(() => {
      const shouldRefreshDirectory =
        shouldRefreshDirectoryForMode(mode, hasActiveTransfer) &&
        shouldRunDirectoryRefresh(Date.now(), lastDirectoryRefreshAt.current);
      refreshReceiveState({
        includeDiagnostics: shouldRunDiagnosticsRefresh(Date.now(), lastDiagnosticsRefreshAt.current),
        includeDirectoryState: shouldRefreshDirectory
      }).catch(() => undefined);
      if (mode === "settings") {
        refreshLocalBridgeStatus().catch(() => undefined);
        refreshLocalBridgePendingActions().catch(() => undefined);
        refreshLocalBridgeActionResults().catch(() => undefined);
      }
    }, REALTIME_REFRESH_INTERVAL_MS);
    return () => window.clearInterval(timer);
  }, [desktopRuntime, hasActiveTransfer, mode]);

  useEffect(() => {
    const lastMode = previousMode.current;
    previousMode.current = mode;
    if (!shouldRefreshDirectoryOnModeActivation(mode, lastMode, hasActiveTransfer)) return;
    refreshDirectoryState().catch(() => undefined);
  }, [desktopRuntime, hasActiveTransfer, mode]);

  useEffect(() => {
    if (!desktopRuntime) return;
    let active = true;
    const unlistenPromise = listen<TransferScanProgressDto>("transfer_scan_progress", (event) => {
      if (!active) return;
      setScanStatus(event.payload);
    });

    return () => {
      active = false;
      unlistenPromise.then((unlisten) => unlisten()).catch(() => undefined);
    };
  }, []);

  useEffect(() => {
    if (!toast) return;
    const timer = window.setTimeout(() => setToast(null), 2200);
    return () => window.clearTimeout(timer);
  }, [toast]);

  useEffect(() => {
    if (!selectedDeviceId) return;
    const latestDevice = nearbyDevices.find((device) => device.id === selectedDeviceId);
    if (!latestDevice || latestDevice.trust_state !== "Trusted") {
      // The device went offline or lost trust: drop the stale snapshot so the
      // composer stops offering it as a valid send target.
      setSelectedDeviceSnapshot(null);
      return;
    }
    setSelectedDeviceSnapshot(latestDevice);
  }, [nearbyDevices, selectedDeviceId]);

  useEffect(() => {
    if (mode !== "send") return;
    if (selectedDeviceId || connectionCodeOpen || trimmedConnectionCode.length > 0) return;
    if (trustedNearbyDevices.length !== 1) return;
    setSelectedDeviceId(trustedNearbyDevices[0].id);
    setSelectedDeviceSnapshot(trustedNearbyDevices[0]);
  }, [connectionCodeOpen, mode, selectedDeviceId, trimmedConnectionCode.length, trustedNearbyDevices]);

  useEffect(() => {
    if (!transferStatus || transferStatus.phase !== "transferring") {
      previousTransferStatus.current = transferStatus;
      setTransferMetrics((current) => resetTransferMetrics(current));
      return;
    }

    const previous = previousTransferStatus.current;
    previousTransferStatus.current = transferStatus;

    if (
      !previous ||
      previous.direction !== transferStatus.direction ||
      previous.updated_at_ms >= transferStatus.updated_at_ms ||
      transferStatus.bytes_transferred < previous.bytes_transferred
    ) {
      return;
    }

    const elapsedSeconds = (transferStatus.updated_at_ms - previous.updated_at_ms) / 1000;
    if (elapsedSeconds <= 0) return;

    const speedBytesPerSecond =
      (transferStatus.bytes_transferred - previous.bytes_transferred) / elapsedSeconds;
    const remainingBytes = Math.max(0, transferStatus.total_bytes - transferStatus.bytes_transferred);
    setTransferMetrics((current) =>
      keepIfEqual(current, {
        speedBytesPerSecond,
        etaSeconds: speedBytesPerSecond > 0 ? Math.ceil(remainingBytes / speedBytesPerSecond) : null
      })
    );
  }, [transferStatus]);

  // 接收文本自动复制：新出现的"接收成功·单 txt"记录直接进剪贴板（可在设置关闭）。
  // 首次运行先把既有历史标记为已见，避免启动时复制旧文本。
  const autoCopyRef = useRef(autoCopyTextSnippets);
  autoCopyRef.current = autoCopyTextSnippets;
  useEffect(() => {
    const snippetRecords = transfers.filter(
      (transfer) =>
        transfer.direction === "receive" &&
        ["succeeded", "done", "completed"].includes(transfer.status) &&
        transfer.file_count === 1 &&
        (transfer.root_name ?? "").toLowerCase().endsWith(".txt")
    );
    if (seenTextSnippetIds.current == null) {
      seenTextSnippetIds.current = new Set(snippetRecords.map((transfer) => transfer.id));
      return;
    }
    const fresh = snippetRecords.filter((transfer) => !seenTextSnippetIds.current!.has(transfer.id));
    for (const transfer of fresh) seenTextSnippetIds.current!.add(transfer.id);
    if (fresh.length === 0 || !autoCopyRef.current) return;
    const target = fresh[fresh.length - 1];
    void (async () => {
      try {
        const text = await invokeCommand<string>("read_received_text", { transferId: target.id });
        await copyTextToClipboard(text);
        setToast(`文本已自动复制（${target.root_name}）`);
      } catch {
        // 读取或剪贴板失败时静默：手动复制按钮仍在历史页可用
      }
    })();
  }, [transfers]);

  function setTextSnippetAutoCopy(enabled: boolean) {
    setAutoCopyTextSnippetsState(enabled);
    writeTextSnippetAutoCopy(enabled);
  }

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let cancelled = false;

    if (!desktopRuntime) {
      setDragDropReady(false);
      return;
    }

    void bindWindowDragDrop({
      onActiveChange: setDragActive,
      onDrop: (paths, position) => {
        // 命中侧栏设备行 → 直接发往该设备；否则按普通拖放进队列
        const ratio = window.devicePixelRatio || 1;
        const deviceId = deviceIdAtDropPosition(position, ratio);
        const device = deviceId ? nearbyDevicesRef.current.find((d) => d.id === deviceId) : null;
        if (device) {
          void sendDroppedPathsTo(device, paths).catch((nextError) =>
            setError(errorMessage(nextError))
          );
          return;
        }
        void applyPickedPathsRef.current(paths).catch((nextError) => setError(errorMessage(nextError)));
      },
      onError: (message) => {
        setDragDropReady(false);
        setError(`拖放初始化失败：${message}`);
      }
    }).then((nextUnlisten) => {
      if (cancelled) {
        nextUnlisten();
        return;
      }
      unlisten = nextUnlisten;
      setDragDropReady(true);
    });

    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, [desktopRuntime]);

  // ---------------------------------------------------------
  // 核心 API 调用 / Core API Invocations
  // ---------------------------------------------------------


  async function refreshReceiveState(options: { includeDiagnostics?: boolean; includeDirectoryState?: boolean } = {}) {
    await Promise.all([
      refreshRealtimeState(),
      options.includeDiagnostics ? refreshDiagnosticsState() : Promise.resolve(),
      options.includeDirectoryState ? refreshDirectoryState() : Promise.resolve()
    ]);
  }

  async function refreshRealtimeState() {
    if (realtimeRefreshInFlight.current) return;
    realtimeRefreshInFlight.current = true;
    try {
      const nextSnapshot = await invokeCommand<DesktopRealtimeSnapshotDto>("get_desktop_realtime_snapshot");
      setReceiveStatus((current) => keepIfEqual(current, nextSnapshot.receive_status));
      setReceiveSession((current) => keepIfEqual(current, nextSnapshot.receive_session));
      setReceiveReport((current) => keepIfEqual(current, nextSnapshot.receive_report));
      setPendingReceiveOffer((current) => keepIfEqual(current, nextSnapshot.pending_receive_offer));
      setPendingPairingRequest((current) => keepIfEqual(current, nextSnapshot.pending_pairing_request));
      setTransferStatus((current) => keepIfEqual(current, nextSnapshot.transfer_status));
      setSendTransferStatus((current) => keepIfEqual(current, nextSnapshot.send_transfer_status ?? null));
      setReceiveTransferStatus((current) => keepIfEqual(current, nextSnapshot.receive_transfer_status ?? null));
      setDiscoveryStatus((current) => keepIfEqual(current, nextSnapshot.discovery_status));
    } finally {
      realtimeRefreshInFlight.current = false;
    }
  }

  async function refreshDiagnosticsState() {
    if (diagnosticsRefreshInFlight.current) return;
    diagnosticsRefreshInFlight.current = true;
    try {
      const diagnostics = await invokeCommand<ReceivePortDiagnosticsDto>("get_receive_port_diagnostics");
      setReceiveDiagnostics((current) => keepIfEqual(current, diagnostics));
      lastDiagnosticsRefreshAt.current = Date.now();
    } finally {
      diagnosticsRefreshInFlight.current = false;
    }
  }

  async function refreshDirectoryState() {
    if (directoryRefreshInFlight.current) return;
    directoryRefreshInFlight.current = true;
    const requestId = ++transfersRefreshSeq.current;
    try {
      await invokeCommand<string[]>("prune_staged_bundles");
      const [devices, trusted, nextTransfers, nextStagedBundles] = await Promise.all([
        invokeCommand<DeviceDto[]>("list_nearby_devices"),
        invokeCommand<TrustedDeviceDto[]>("list_trusted_devices"),
        invokeCommand<TransferDto[]>("list_transfers"),
        invokeCommand<ReceivedBundleDto[]>("list_staged_bundles")
      ]);
      setNearbyDevices((current) => keepIfEqual(current, devices));
      setTrustedDevices((current) => keepIfEqual(current, trusted));
      if (requestId === transfersRefreshSeq.current) {
        setTransfers((current) => keepIfEqual(current, nextTransfers));
      }
      setStagedBundles((current) => keepIfEqual(current, nextStagedBundles));
      lastDirectoryRefreshAt.current = Date.now();
    } finally {
      directoryRefreshInFlight.current = false;
    }
  }

  async function refreshTransfers() {
    // Monotonic id: a slow stale response (e.g. a poll racing a delete) must
    // never overwrite the result of a newer request.
    const requestId = ++transfersRefreshSeq.current;
    const nextTransfers = await invokeCommand<TransferDto[]>("list_transfers");
    if (requestId !== transfersRefreshSeq.current) return;
    setTransfers((current) => keepIfEqual(current, nextTransfers));
  }






  const applyPickedPathsRef = useRef(applyPickedPaths);
  applyPickedPathsRef.current = applyPickedPaths;






  function parseReceivePortValue(val: string): number | null {
    const parsed = parseInt(val.trim(), 10);
    return isNaN(parsed) || parsed < 1 || parsed > 65535 ? null : parsed;
  }





  async function startReceive(options: { receiveDirOverride?: string; receivePortOverride?: number; silent?: boolean } = {}) {
    const silent = options.silent ?? false;
    const requestedPort = options.receivePortOverride ?? parseReceivePortValue(bindPort);
    if (requestedPort === null) {
      setError("端口必须是 1-65535");
      return;
    }

    if (!silent) setBusy("receive");
    setError(null);
    setReceiveReport(null);
    try {
      const session = await invokeCommand<ReceiveSessionDto>("start_receive_once", {
        bindHost: "0.0.0.0",
        port: requestedPort,
        receiveDir: options.receiveDirOverride ?? receiveDir
      });
      setReceiveSession(session);
      setBindPort(String(portFromBindAddr(session.bind_addr) ?? requestedPort));
      setReceiveStatus("等待接收中");
      setToast(silent ? "已自动打开收件" : "收件已打开");
      await refreshDiagnosticsState();
    } catch (nextError) {
      setError(errorMessage(nextError));
    } finally {
      if (!silent) setBusy(null);
    }
  }

  async function stopReceive() {
    setBusy("stop-receive");
    setError(null);
    try {
      await invokeCommand<void>("stop_receive_once");
      setReceiveSession(null);
      setPendingReceiveOffer(null);
      setReceiveStatus("收件已关闭");
      setToast("收件已关闭");
      await refreshReceiveState({ includeDiagnostics: true, includeDirectoryState: true });
    } catch (nextError) {
      setError(errorMessage(nextError));
    } finally {
      setBusy(null);
    }
  }

  async function cancelCurrentTransfer(direction: "send" | "receive") {
    setBusy("cancel-transfer");
    setError(null);
    try {
      if (direction === "receive") {
        await invokeCommand<void>("stop_receive_once");
        setReceiveSession(null);
        setPendingReceiveOffer(null);
        setReceiveStatus("正在取消接收");
        setToast("正在取消接收");
      } else {
        await invokeCommand<void>("cancel_current_transfer");
        setToast("正在取消发送");
      }
      await refreshReceiveState({ includeDiagnostics: true, includeDirectoryState: true }).catch(() => undefined);
      return true;
    } catch (nextError) {
      setError(errorMessage(nextError));
      return false;
    } finally {
      // 若底层发送仍在收尾，保持忙碌态，避免队列下一项过早抢跑
      setBusy(sendInFlightRef.current ? "send" : null);
    }
  }

  async function resendTransfer(transfer: TransferDto) {
    setBusy("resend");
    setError(null);
    setSendReport(null);
    try {
      const report = await invokeCommand<SendReportDto>("resend_transfer", { transferId: transfer.id });
      setSendReport(report);
      setMode("send");
      setToast(`重发完成：${report.file_count} 个文件`);
      await refreshTransfers();
    } catch (nextError) {
      const message = errorMessage(nextError);
      if (isCancelMessage(message)) {
        setToast("传输已取消");
      } else {
        setError(message);
      }
      await refreshTransfers().catch(() => undefined);
    } finally {
      setBusy(null);
    }
  }

  async function openTransferLocation(transfer: TransferDto) {
    setBusy("open");
    setError(null);
    try {
      await invokeCommand<void>("open_transfer_location", { transferId: transfer.id });
    } catch (nextError) {
      setError(errorMessage(nextError));
    } finally {
      setBusy(null);
    }
  }

  async function deleteTransfer(transfer: TransferDto) {
    setBusy("history");
    setError(null);
    try {
      await invokeCommand<void>("delete_transfer", { transferId: transfer.id });
      setSelectedTransferId((current) => (current === transfer.id ? null : current));
      await refreshTransfers();
    } catch (nextError) {
      setError(errorMessage(nextError));
    } finally {
      setBusy(null);
    }
  }

  async function clearTransferHistory() {
    if (transfers.length === 0) return;
    setBusy("history");
    setError(null);
    try {
      await invokeCommand<void>("clear_transfer_history");
      setSelectedTransferId(null);
      await refreshTransfers();
    } catch (nextError) {
      setError(errorMessage(nextError));
    } finally {
      setBusy(null);
    }
  }

  async function requestPairing(device: DeviceDto) {
    setBusy("pair");
    setError(null);
    try {
      const trusted = await invokeCommand<TrustedDeviceDto>("request_device_pairing", { deviceId: device.id });
      setSelectedDeviceId(trusted.device_id);
      setSelectedDeviceSnapshot({
        ...device,
        trust_state: "Trusted",
        pairing_code: trusted.pairing_code
      });
      setConnectionCodeOpen(false);
      setConnectionCode("");
      setToast(`配对完成：${trusted.device_name} · ${trusted.pairing_code}`);
      await refreshReceiveState({ includeDirectoryState: true });
    } catch (nextError) {
      setError(errorMessage(nextError));
    } finally {
      setBusy(null);
    }
  }

  async function respondPairingRequest(accept: boolean) {
    setBusy("pair");
    setError(null);
    try {
      await invokeCommand<void>("respond_pairing_request", { accept });
      setPendingPairingRequest(null);
      setToast(accept ? "已接受配对" : "已拒绝配对");
      await refreshReceiveState({ includeDirectoryState: true });
    } catch (nextError) {
      setError(errorMessage(nextError));
    } finally {
      setBusy(null);
    }
  }

  async function forgetTrustedDevice(device: TrustedDeviceDto) {
    setBusy("forget");
    setError(null);
    try {
      await invokeCommand<void>("forget_trusted_device", { deviceId: device.device_id });
      if (selectedDeviceId === device.device_id) {
        setSelectedDeviceId(null);
        setSelectedDeviceSnapshot(null);
      }
      setToast(`已移除：${device.device_name}`);
      await refreshReceiveState({ includeDirectoryState: true });
    } catch (nextError) {
      setError(errorMessage(nextError));
    } finally {
      setBusy(null);
    }
  }

  async function setTrustedDeviceAlias(deviceId: string, alias: string) {
    setBusy("forget");
    setError(null);
    try {
      await invokeCommand<TrustedDeviceDto>("set_trusted_device_alias", { deviceId, alias });
      setToast(alias.trim() ? `备注已更新：${alias.trim()}` : "备注已清除");
      await refreshReceiveState({ includeDirectoryState: true });
    } catch (nextError) {
      setError(errorMessage(nextError));
    } finally {
      setBusy(null);
    }
  }

  async function respondReceiveOffer(accept: boolean) {
    setBusy("receive");
    setError(null);
    try {
      await invokeCommand<void>("respond_receive_offer", {
        accept,
        transferId: pendingReceiveOffer?.transfer_id ?? null
      });
      setPendingReceiveOffer(null);
      setToast(accept ? "已接受传输" : "已拒绝传输");
      await refreshReceiveState();
    } catch (nextError) {
      setError(errorMessage(nextError));
    } finally {
      setBusy(null);
    }
  }

  async function copyConnectionCode() {
    if (!receiveSession?.connection_code) return;
    setError(null);
    try {
      await copyTextToClipboard(receiveSession.connection_code);
      setToast("连接码已复制");
    } catch (nextError) {
      setError(errorMessage(nextError));
    }
  }

  // ---------------------------------------------------------
  // 本地桥与资料包功能 / Local Bridge & Bundle Functions
  // ---------------------------------------------------------














  // ---------------------------------------------------------
  // 暴露的值 / Exposed Values
  // ---------------------------------------------------------

  const value: AppContextType = {
    snapshot,
    updateInfo,
    selectedPaths,
    manualPaths,
    manualBundleType,
    manualBundleSourcePath,
    manualBundleDisplayName,
    manualBundleSourceApp,
    createdManualBundle,
    connectionCode,
    receiveDir,
    receivePolicy,
    bindPort,
    deviceNameInput,
    plan,
    scanStatus,
    sendReport,
    nearbyDevices,
    discoveryStatus,
    receiveSession,
    receiveDiagnostics,
    receiveStatus,
    receiveReport,
    pendingReceiveOffer,
    pendingPairingRequest,
    transferStatus,
    sendTransferStatus,
    receiveTransferStatus,
    transfers,
    trustedDevices,
    stagedBundles,
    selectedTransferId,
    selectedDeviceId,
    selectedDeviceSnapshot,
    selectedDevice,
    connectionCodeOpen,
    localBridgeStatus,
    localBridgeAuthorizations,
    localBridgePendingActions,
    localBridgeActionResults,
    localBridgeCheck,
    localBridgeAuthorizationCode,
    mode,
    appearance,
    locale,
    dragActive,
    dragDropReady,
    busy,
    error,
    toast,
    transferMetrics,

    setManualPaths,
    setManualBundleType,
    setManualBundleDisplayName,
    setManualBundleSourceApp,
    setConnectionCode,
    setBindPort,
    setDeviceNameInput,
    setSelectedTransferId,
    setSelectedDeviceId,
    setConnectionCodeOpen,
    setLocalBridgeAuthorizationCode,
    setMode,
    setAppearance,
    setLocale,
    t,
    setError,
    setToast,

    refreshSnapshot,
    refreshReceiveState,
    pickFiles,
    pickFolders,
    chooseManualBundleSourceDir,
    createManualBundleForSend,
    removePath,
    clearQueue,
    chooseReceiveDir,
    saveReceiveDir,
    saveReceivePort,
    sendLimitInput,
    setSendLimitInput,
    saveSendLimit,
    updateOrganizeByDevice, updateIrohReceiveMode,
    updateReceivePolicy,
    saveDeviceName,
    openPath,
    scanPaths,
    startReceive,
    stopReceive,
    sendFilesToDevice,
    sendCurrentTransfer,
    sendDroppedPathsTo,
    sendQueue,
    pauseCurrentTransfer,
    resumeQueuedSendById,
    cancelQueuedSend,
    clearSendQueue,
    cancelCurrentTransfer,
    resendTransfer,
    openTransferLocation,
    deleteTransfer,
    clearTransferHistory,
    requestPairing,
    respondPairingRequest,
    forgetTrustedDevice,
    setTrustedDeviceAlias,
    autoCopyTextSnippets,
    setTextSnippetAutoCopy,
    respondReceiveOffer,
    copyConnectionCode,

    runLocalBridgeSelfCheck,
    confirmLocalBridgeAuthorization,
    removeLocalBridgePendingAction,
    respondLocalBridgePendingAction,
    revokeLocalBridgeAuthorization,
    pruneLocalBridgeAuthorizations,
    importCurrentStagedBundle,
    rollbackCurrentBundle,
    deleteCurrentStagedBundle
  };

  return <AppContext.Provider value={value}>{children}</AppContext.Provider>;
}

export function useAppContext() {
  const context = useContext(AppContext);
  if (context === undefined) {
    throw new Error("useAppContext 必须在 AppProvider 中使用");
  }
  return context;
}
